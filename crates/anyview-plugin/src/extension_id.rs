//! The Extension ids of the plugins this repository ships, the folders Extensions are found in,
//! and the names both had in installs made before the project left the Bardo desktop.

use crate::manifest::PluginId;
use crate::missing::Package;

/// The folders under a data directory that hold one folder for each Extension: the viewer's own,
/// then the one installs made under the earlier name used.
pub const EXTENSION_FOLDERS: [&str; 2] = ["anyview/extensions", "bardo/extensions"];

/// The ids the shipped plugins had under the earlier name, and what each is now.
const RENAMED: [(&str, &str); 4] = [
    (
        "org.bardo.anyview.Ffmpeg",
        "io.github.PoHsuanLai.anyview.Ffmpeg",
    ),
    (
        "org.bardo.anyview.Heif",
        "io.github.PoHsuanLai.anyview.Heif",
    ),
    ("org.bardo.anyview.Raw", "io.github.PoHsuanLai.anyview.Raw"),
    ("org.bardo.anyview.Mpv", "io.github.PoHsuanLai.anyview.Mpv"),
];

/// `id` as it is now: the new one for a shipped plugin's earlier id, and `id` itself otherwise.
#[must_use]
pub fn current_id(id: PluginId) -> PluginId {
    RENAMED
        .iter()
        .find(|(old, _)| *old == id.as_str())
        // Every id of the table parses (tested below), so nothing is lost here.
        .and_then(|(_, new)| PluginId::parse_dotted(new).ok())
        .unwrap_or(id)
}

/// The short name of each shipped plugin, as its package has it, and its Extension id.
const SHIPPED: [(&str, &str); 4] = [
    ("ffmpeg", "io.github.PoHsuanLai.anyview.Ffmpeg"),
    ("heif", "io.github.PoHsuanLai.anyview.Heif"),
    ("raw", "io.github.PoHsuanLai.anyview.Raw"),
    ("mpv", "io.github.PoHsuanLai.anyview.Mpv"),
];

/// The Extension id of the shipped plugin called `short`, or `None` for any other name.
#[must_use]
pub fn shipped_extension_id(short: &str) -> Option<&'static str> {
    SHIPPED
        .iter()
        .find(|(name, _)| *name == short)
        .map(|(_, id)| *id)
}

/// The Extension id of the plugin `package` names (`anyview-heif`).
#[must_use]
pub fn package_extension_id(package: Package) -> Option<&'static str> {
    shipped_extension_id(package.name.strip_prefix("anyview-")?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handles::Subject;
    use crate::missing::{Package, suggested_package};
    use anyview_core::{FormatKind, Mime};
    use anyview_plugin_protocol::Capability;

    #[test]
    fn every_package_the_viewer_suggests_has_an_extension_id_that_is_a_valid_folder_name() {
        let heic = Mime::parse("image/heic").unwrap();
        let raw = Mime::parse("image/x-dcraw").unwrap();
        // what is asked, and the Extension that would serve it
        let cases: [(Capability, FormatKind, Option<&Mime>, &str); 4] = [
            (
                Capability::Probe,
                FormatKind::Video,
                None,
                "io.github.PoHsuanLai.anyview.Ffmpeg",
            ),
            (
                Capability::Play,
                FormatKind::Audio,
                None,
                "io.github.PoHsuanLai.anyview.Mpv",
            ),
            (
                Capability::Decode,
                FormatKind::Raster,
                Some(&heic),
                "io.github.PoHsuanLai.anyview.Heif",
            ),
            (
                Capability::Decode,
                FormatKind::Raster,
                Some(&raw),
                "io.github.PoHsuanLai.anyview.Raw",
            ),
        ];
        for (capability, kind, mime, want) in cases {
            let package: Package = suggested_package(capability, &Subject { kind, mime }).unwrap();
            let id = package_extension_id(package).unwrap();
            assert_eq!(id, want);
            assert!(PluginId::parse_dotted(id).is_ok(), "{id}");
        }
    }

    #[test]
    fn an_earlier_id_is_taken_as_the_new_one_and_any_other_stays() {
        // the id a manifest says, and the one the viewer knows it by
        let cases = [
            (
                "org.bardo.anyview.Ffmpeg",
                "io.github.PoHsuanLai.anyview.Ffmpeg",
            ),
            (
                "org.bardo.anyview.Heif",
                "io.github.PoHsuanLai.anyview.Heif",
            ),
            ("org.bardo.anyview.Raw", "io.github.PoHsuanLai.anyview.Raw"),
            ("org.bardo.anyview.Mpv", "io.github.PoHsuanLai.anyview.Mpv"),
            ("org.example.Paper", "org.example.Paper"),
            ("org.bardo.anyview.Other", "org.bardo.anyview.Other"),
        ];
        for (said, known) in cases {
            let id = current_id(PluginId::parse_dotted(said).unwrap());
            assert_eq!(id.as_str(), known, "{said}");
        }
    }
}
