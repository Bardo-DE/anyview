//! What the program knows of its plugins: the registry built once from the person's data
//! directories, and the questions the media code asks it. Playing, probing and exporting a
//! recording are all done by programs the person installed; this is where the viewer finds out
//! which, and what to say when there are none.

use crate::host::{HelperHost, PluginRegistry};
use anyview_core::{
    ByteLen, Fact, FactLabel, FactValue, Facts, FilePath, FormatKind, Helper, Input, MediaTags,
    PeekBudget, PixelArea, PixelLen, Sniffed, Source,
};
use anyview_fs::OnDisk;
use anyview_image::{Rgba8, encode_png};
use anyview_media::{MpvHost, offered_kinds, target_of};
use anyview_media_host::{ExportTool, PlayRoute, PlayerPlugins, Playing, Reading, WriteRoute};
use anyview_peek::audio_cover;
use anyview_plugin::{MissingPlugin, Plugins, Provision, Route, Subject};
use anyview_plugin_protocol::Capability;
use anyview_system::{PluginFacts, PluginRunner};
use anyview_ui::{MediaOffer, Need};
use std::sync::Arc;
use std::time::Duration;

/// What the pure-Rust reader of a recording's header may spend when no plugin reads it.
const HEADER_BUDGET: PeekBudget = PeekBudget::DEFAULT
    .with_bytes(ByteLen(16 << 20))
    .with_pixels(PixelArea(1_000_000))
    .with_time(Duration::from_secs(2));

/// The longest side of the poster frame of a video nothing plays: a card is a few hundred points
/// wide, and the picture is sharp on a screen at twice that.
const POSTER_EDGE: PixelLen = PixelLen(960);

/// The plugins of this run and the runner that talks to them.
#[derive(Debug, Clone, Default)]
pub struct MediaPlugins {
    registry: PluginRegistry,
    runner: PluginRunner,
    helpers: Option<Arc<HelperHost>>,
}

impl MediaPlugins {
    /// The plugins `plugins` holds, run by `runner`.
    #[must_use]
    pub fn new(plugins: Plugins, runner: PluginRunner) -> MediaPlugins {
        MediaPlugins::following(PluginRegistry::fixed(plugins), runner)
    }

    /// The plugins `registry` holds now (it may read them again), run by `runner`.
    #[must_use]
    pub fn following(registry: PluginRegistry, runner: PluginRunner) -> MediaPlugins {
        MediaPlugins {
            registry,
            runner,
            helpers: None,
        }
    }

    /// The same plugins, offering to install the tools `helpers` knows when one is missing.
    #[must_use]
    pub fn offering(self, helpers: Arc<HelperHost>) -> MediaPlugins {
        MediaPlugins {
            helpers: Some(helpers),
            ..self
        }
    }

    /// The registry as it is now.
    #[must_use]
    pub fn plugins(&self) -> Arc<Plugins> {
        self.registry.current()
    }

    /// The row that says what would play, or read, a recording `missing` names, with the tool to
    /// offer to install when the plugin is installed and the system's tool is what is absent (a
    /// plugin that is itself absent is not something to install a tool for).
    #[must_use]
    pub fn need_of(&self, missing: &MissingPlugin) -> Need {
        let plugins = self.plugins();
        // The plugin is installed and turned off: nothing to install, and Turn On… to offer.
        if let Some(off) = plugins.off_package(missing.package) {
            return Need::turned_off(off.fact(), off.id());
        }
        let fact = missing.fact();
        match &self.helpers {
            Some(helpers) if plugins.tool_absent(missing.package) => {
                helpers.need(fact, missing.package.helper)
            }
            Some(_) | None => Need::passive(fact),
        }
    }

    /// The runner.
    #[must_use]
    pub fn runner(&self) -> &PluginRunner {
        &self.runner
    }

    /// The programs that play a file of `subject`'s kind.
    #[must_use]
    pub fn player(&self, subject: &Subject<'_>) -> PlayRoute {
        let plugins = self.plugins();
        match plugins.route(Capability::Play, subject) {
            Route::Served(plugin) => match plugin.manifest.provision(Capability::Play) {
                Some(Provision::Play(play)) => PlayRoute::Ready(MpvHost {
                    mpv: play.player.mpv.clone(),
                    cplugin: play.player.cplugin.clone(),
                }),
                Some(
                    Provision::Probe(_)
                    | Provision::Peek(_)
                    | Provision::Thumbnail(_)
                    | Provision::Decode(_)
                    | Provision::Export(_),
                )
                | None => PlayRoute::Unserved,
            },
            // Turned off reads as missing to the player's choice, which only needs to know that
            // nothing plays it; `need_of` then says "turned off" instead of what to install.
            Route::Off(_) => plugins
                .missing_for(Capability::Play, subject)
                .map_or(PlayRoute::Unserved, PlayRoute::Missing),
            Route::Missing(missing) => PlayRoute::Missing(missing),
            Route::Unserved => PlayRoute::Unserved,
        }
    }
}

impl MediaPlugins {
    /// What the recording `source` says of itself: the FFmpeg plugin's facts when it is installed
    /// and answers, else what the header says to a pure-Rust reader. A plugin that fails is said
    /// and set aside; the recording still opens.
    pub fn reading(&self, source: &Source, sniffed: &Sniffed) -> Reading {
        let subject = Subject {
            kind: sniffed.kind(),
            mime: Some(sniffed.mime()),
        };
        let facts = match self
            .runner
            .peek_facts(&self.plugins(), &subject, source.path())
        {
            Ok(PluginFacts::Facts(facts)) => facts,
            Ok(PluginFacts::Off(_) | PluginFacts::Missing(_) | PluginFacts::Unserved) => {
                header_facts(source, sniffed)
            }
            Err(error) => {
                log::warn!("the plugin could not read the recording: {error}");
                header_facts(source, sniffed)
            }
        };
        let text = |label: FactLabel| facts.value(label).map(|value| value.as_str().to_owned());
        let tags = MediaTags {
            title: text(FactLabel::Title),
            artist: text(FactLabel::Author),
            album: text(FactLabel::Album),
        };
        let cover = (sniffed.kind() == FormatKind::Audio)
            .then(|| audio_cover(source.on_disk(), sniffed, &HEADER_BUDGET))
            .flatten()
            .map(|cover| cover.png);
        Reading { facts, tags, cover }
    }

    /// A frame of the video `source` as PNG bytes, when an installed plugin can decode one (the
    /// FFmpeg plugin takes it a tenth of the way in). `None` when none can: a card keeps its plate
    /// and says nothing of it. A plugin that fails is said and set aside.
    #[must_use]
    pub fn poster(&self, source: &Source, sniffed: &Sniffed) -> Option<Vec<u8>> {
        encode_png(&self.frame(source.path(), sniffed)?).ok()
    }

    /// The same frame of the video `source` as pixels, for a pane's card: `None` when `source` is
    /// not a file or no installed plugin can decode one.
    #[must_use]
    pub fn poster_pixels(&self, source: &Input, sniffed: &Sniffed) -> Option<Rgba8> {
        self.frame(source.path()?, sniffed)
    }

    fn frame(&self, path: &FilePath, sniffed: &Sniffed) -> Option<Rgba8> {
        let subject = Subject {
            kind: sniffed.kind(),
            mime: Some(sniffed.mime()),
        };
        let pixels = match self
            .runner
            .poster(&self.plugins(), &subject, path, POSTER_EDGE)
        {
            Ok(found) => found?,
            Err(error) => {
                log::warn!("the plugin could not make a picture of the recording: {error}");
                return None;
            }
        };
        Rgba8::new(pixels.size(), pixels.rgba().to_vec()).ok()
    }

    /// The writer of `subject`'s exports.
    #[must_use]
    pub fn writer(&self, subject: &Subject<'_>) -> WriteRoute {
        let plugins = self.plugins();
        match plugins.route(Capability::Export, subject) {
            Route::Served(plugin) => WriteRoute::Ready(Arc::new(ExportTool {
                runner: self.runner.clone(),
                plugin: plugin.clone(),
            })),
            Route::Off(_) => plugins
                .missing_for(Capability::Export, subject)
                .map_or(WriteRoute::Unserved, WriteRoute::Missing),
            Route::Missing(missing) => WriteRoute::Missing(missing),
            Route::Unserved => WriteRoute::Unserved,
        }
    }

    /// The exports on offer for a recording of `sniffed`'s kind: the formats the installed writer
    /// says this machine can write (its greeting, since an FFmpeg may lack an encoder the plugin
    /// knows), and the frame of a video when a player shows it. What is missing is named by the
    /// package that adds it.
    #[must_use]
    pub fn offer(&self, sniffed: &Sniffed, playing: Playing) -> MediaOffer {
        let subject = Subject {
            kind: sniffed.kind(),
            mime: Some(sniffed.mime()),
        };
        let writable = match self.writer(&subject) {
            WriteRoute::Ready(tool) => self.greeted(&tool),
            WriteRoute::Missing(_) | WriteRoute::Unserved => None,
        };
        let kinds: Vec<_> = offered_kinds(sniffed.kind())
            .into_iter()
            .filter(|kind| match target_of(*kind) {
                Some(target) => writable
                    .as_ref()
                    .is_some_and(|targets| targets.iter().any(|name| name == target)),
                None => playing == Playing::Yes,
            })
            .collect();
        let plugins = self.plugins();
        let route = plugins.route(Capability::Export, &subject);
        let needs = match (&writable, &route) {
            (Some(_), _) => None,
            (None, Route::Off(off)) => Some(off.fact()),
            (None, Route::Missing(missing)) => Some(missing.fact()),
            (None, Route::Served(_) | Route::Unserved) => Some(Fact::new(
                FactLabel::Needs,
                FactValue::text("FFmpeg (to convert it)"),
            )),
        };
        let offer = MediaOffer::new(kinds, needs);
        // The FFmpeg plugin is installed and its FFmpeg is what is missing: that is a tool to
        // install. A plugin that is itself absent is not.
        match (&self.helpers, &writable, &route) {
            (Some(helpers), None, Route::Served(_)) if helpers.offers(Helper::MediaProbe) => {
                offer.installable(Helper::MediaProbe)
            }
            (Some(_) | None, _, _) => offer,
        }
    }

    /// The targets the writer can write now, from its greeting; `None` when it could not be
    /// asked or says it writes nothing.
    fn greeted(&self, tool: &ExportTool) -> Option<Vec<String>> {
        let hello = match self.runner.hello(&tool.plugin) {
            Ok(hello) => hello,
            Err(error) => {
                log::warn!("the plugin that writes exports did not answer: {error}");
                return None;
            }
        };
        if !hello.provides.contains(&Capability::Export) {
            return None;
        }
        let manifest = match tool.plugin.manifest.provision(Capability::Export) {
            Some(Provision::Export(export)) => export,
            Some(
                Provision::Probe(_)
                | Provision::Peek(_)
                | Provision::Thumbnail(_)
                | Provision::Decode(_)
                | Provision::Play(_),
            )
            | None => return None,
        };
        let listed = manifest.targets.iter().map(|name| name.as_str());
        let writable: Vec<String> = if hello.targets.is_empty() {
            listed.map(str::to_owned).collect()
        } else {
            listed
                .filter(|name| hello.targets.iter().any(|said| said == name))
                .map(str::to_owned)
                .collect()
        };
        (!writable.is_empty()).then_some(writable)
    }
}

/// What a pure-Rust reader of the header says, without the rows the window adds itself.
fn header_facts(source: &Source, sniffed: &Sniffed) -> Facts {
    let peeked = anyview_peek::peek(source.on_disk(), sniffed, &HEADER_BUDGET);
    peeked
        .facts
        .rows()
        .iter()
        .filter(|fact| {
            !matches!(
                fact.label,
                FactLabel::Kind | FactLabel::Size | FactLabel::Modified | FactLabel::Needs
            )
        })
        .fold(Facts::empty(), |facts, fact| {
            facts.with(fact.label, fact.value.clone())
        })
}

impl PlayerPlugins for MediaPlugins {
    fn reading(&self, source: &Source, sniffed: &Sniffed) -> Reading {
        MediaPlugins::reading(self, source, sniffed)
    }

    fn poster(&self, source: &Source, sniffed: &Sniffed) -> Option<Vec<u8>> {
        MediaPlugins::poster(self, source, sniffed)
    }

    fn player(&self, subject: &Subject<'_>) -> PlayRoute {
        MediaPlugins::player(self, subject)
    }

    fn writer(&self, subject: &Subject<'_>) -> WriteRoute {
        MediaPlugins::writer(self, subject)
    }

    fn need_of(&self, missing: &MissingPlugin) -> Need {
        MediaPlugins::need_of(self, missing)
    }

    fn offer(&self, sniffed: &Sniffed, playing: Playing) -> MediaOffer {
        MediaPlugins::offer(self, sniffed, playing)
    }
}
