# anyview

anyview is a file viewer for Linux desktops (it also compiles for macOS and Windows): images, PDF, text and code, Markdown, tables, JSON, audio and
video, fonts, archives and books (EPUB and CBZ) in one window, and the same format library as the launcher's
preview pane. It is a Rust workspace written in layers, from the pure vocabulary (`anyview-core`) up to the
app, and builds on the [`ui`](https://github.com/Bardo-DE/ui) design system. `ARCHITECTURE.md` is the map, `CONVENTIONS.md` the rules,
`FINDINGS.md` the open items, `CHANGELOG.md` what changed. This is a beta: version 0.1.0-beta.1.

anyview links no codec library. Video, HEIC and camera raw files are handled by your own tools through
small plugins (see Plugins), so the formats you get are the ones your distribution gives you; the common
audio formats are decoded in pure Rust and play with nothing installed.

## The library

Two crates here are for other programs. `crates/anyview` opens a file and gives its pages as values (a picture,
text, a table, a tree or a list) with no window and no toolkit; each format is a feature. `crates/anyview-card`
draws such a page in a Dioxus window with the `ui` components. The viewer below is built on crates of its
own.

What the library opens, by feature (those marked * are not on by default):

| Feature | Formats | Shown as |
|---|---|---|
| `image` | PNG, JPEG, GIF, WebP, BMP, TIFF, ICO, TGA, QOI, Radiance HDR (tone mapped), ICNS (largest icon), Photoshop PSD (flattened picture; not PSB) | a picture |
| `exr`* | OpenEXR (tone mapped) | a picture |
| `jxl`* | JPEG XL (first frame) | a picture |
| `svg` | SVG | a picture |
| `pdf` | PDF | pictures, a page each |
| `text` | text in any likely encoding | lines |
| `markdown` | Markdown, formatted; nothing it names is fetched | styled lines |
| `code`* | source code, syntax marked | styled lines |
| `table` | CSV, TSV, XLSX, XLSB, XLS, ODS | a table |
| `tree` | JSON, JSON Lines | a tree |
| `archive` | zip, 7z, tar and compressed tar | a list |
| `font` | TrueType, OpenType, WOFF, WOFF2 | a picture |
| `media` | audio and video, facts and cover | a picture or facts |
| `office`, `book` | office documents, EPUB, CBZ | facts and pictures |

## Build from source

You need `rustup` (the toolchain in `rust-toolchain.toml` is installed on first use), `git`, `pkg-config`
and the development packages of the system libraries the build links: fontconfig, FreeType, HarfBuzz,
libxml2, libpng, zlib, bzip2, xz, GLib and ALSA (`libasound2-dev`, `alsa-lib-devel`: the sound card).

```sh
git clone https://github.com/Bardo-DE/anyview.git
cd anyview
cargo build --release --locked
target/release/anyview --version
```

The `ui` components and the Blitz, Dioxus, vello and anyrender forks are git dependencies pinned by tag or
revision in `Cargo.toml` and `Cargo.lock`: cargo fetches them, and nothing needs to sit next to this
checkout. The `ui` pins are the `[workspace.dependencies]` lines that name its tag; the `[patch.crates-io]`
table is the one `ui` builds with at that tag.

To work on `ui` or the forks at the same time, check them out beside this repository and add a
`[patch."https://github.com/Bardo-DE/ui"]` (or a fork's) table pointing at the local path to your own copy
of `Cargo.toml`; do not commit it.

Checks: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
`cargo test --workspace`, `scripts/check-boundary.sh`, `dev/no-linked-codecs.sh`, `scripts/check-deny.sh`
(needs `cargo-deny`) and `dev/install-test.sh`.

### Without the Linux desktop's services

The Linux desktop's services (D-Bus single instance with bus activation, the now-playing entry and media
keys, the print and file-chooser portals, mail sharing, and Show in Folder through the file
manager) are the cargo feature `desktop` of the `anyview-app` crate, on by default. Everything else is
portable. To build the portable viewer:

```sh
cargo build --release --locked -p anyview-app --no-default-features --features audio
```

(`--no-default-features` drops `audio` too; add it back as above for the built-in audio player.) Such a build
uses a per-user socket for single instance, opens links and shows files in their folder through the platform's
opener (`xdg-open`, `open`, `explorer`), and has no Share, Print, desktop file chooser or
now-playing entry: those actions are not offered (the palette, the menus, the buttons and their keys leave them out). Until the toolkit's own portable build lands
the dependency tree still holds the toolkit's `zbus` and Wayland crates; this is about the viewer's own code.
Check the portable build with `scripts/check-portable.sh` (the toolkit's two rules: the workspace builds without the feature and no core module names `crate::desktop` or zbus, plus the platform crate's own zbus check).

## Install and uninstall

```sh
dist/install.sh                      # builds, then installs the viewer and its plugins under ~/.local (or /usr/local as root)
dist/install.sh --prefix /usr        # elsewhere; uses sudo when the prefix is not yours
dist/install.sh --dry-run            # print what it would do
dist/install.sh --without-plugin mpv # leave a plugin out (--no-plugins leaves them all out)
dist/install.sh --set-default        # also make it the default for images, text, Markdown and PDF
dist/uninstall.sh                    # removes what install.sh wrote, the plugins included
```

One command installs everything: the viewer and the four plugins (see Plugins), with nothing to remember. It
installs the binary, the desktop entry, the AppStream metainfo, the D-Bus service file, the icons
(`assets/icons`) and the licences, with the notices for the crates built in
(`share/doc/anyview/THIRD-PARTY-NOTICES.md`). `DESTDIR` stages a tree for packaging. Nothing takes a file
type from another program unless you pass `--set-default`. `scripts/third-party-notices.py` regenerates the
notices from `cargo metadata`; run it when `Cargo.lock` changes.

## Plugins

Each plugin is a small separate program that runs your own distribution's tool; `dist/install.sh` installs all
four with the viewer. A plugin whose tool is not on the machine yet is installed anyway: it tells the viewer
it has nothing to offer, the file opens as its facts with a line naming what to install, and the plugin
starts working as soon as you install the package, with no second install.

Viewer offers to install the missing tool, the way Totem offers a codec. On that line an Install… button
asks "Viewer needs libheif tools to open HEIC photos."; if you agree, your system's package service
(PackageKit) installs it and asks for your password itself, and the file opens again in the same window when
it is done. Not Now asks nothing more until you press Install… again. A tool you install in a terminal
instead is noticed too, and the file opens with it. Viewer never runs a package manager or `sudo` itself,
and where PackageKit is not available (a Flatpak sandbox, an image-based system) the sheet says which
package to install. `dist/helpers/anyview.toml` lists the packages for each distribution; it installs to
`share/anyview/helpers/anyview.toml`.

| Plugin | Gives you | Fedora | Debian and Ubuntu | Arch |
|---|---|---|---|---|
| `mpv` | playing video and Opus audio, and everything else with mpv's own controls (the common audio formats play without it) | `mpv` | `mpv` | `mpv` |
| `ffmpeg` | facts, pictures and conversion of recordings (`ffprobe` comes with it) | `ffmpeg-free`, or RPM Fusion's `ffmpeg` for more codecs | `ffmpeg` | `ffmpeg` |
| `heif` | HEIC, HEIF and AVIF pictures | `libheif-tools` | `libheif-examples` | `libheif` (check) |
| `raw` | camera raw files developed in full | `LibRaw-samples` | `libraw-bin` | `libraw` (check) |

The package names the Install… button uses are in `dist/helpers/anyview.toml`, with a note on each name that
has not been checked against the distribution's package list.

The `mpv` plugin loads [mpv-wgpu](https://github.com/Bardo-DE/mpv-wgpu)'s C plugin into your mpv, so the
installer builds that too: from `--with-mpv-from DIR`, `MPV_WGPU_DIR` or a checkout at `../mpv` if there is
one, and otherwise from the revision pinned at the top of `dist/install.sh`, fetched with `git` into
`~/.cache/anyview/build` (it needs git, the network and a Rust toolchain, like the viewer's own build). If
there is no `mpv` on the search path the plugin still installs, naming `/usr/bin/mpv`, and works once mpv
is there. If the fetch or the build fails, the installer says so in one line, skips only the mpv plugin and
finishes the rest; run it again once the cause is fixed. `--mpv PATH` names
another mpv, and `--without-plugin NAME` (`ffmpeg`, `heif`, `mpv` or `raw`) leaves one out.
`--with-plugin NAME`, from earlier releases, is accepted and ignored.

A camera raw file shows its embedded preview with no plugin at all. `dist/install.sh --help` lists every option.

## Embedding

`anyview-pane` draws the viewer in a region of another app's window, with no D-Bus, player or file chooser: the app owns the keyboard chords, its own palette and its own sheets. The pane asks the app for what it cannot do itself (close, open elsewhere, rename, move to the trash) through `PaneRequest`, and lends the app's palette its commands and its find.

```rust
use anyview_pane::{PaneEdge, ViewerPane, use_pane_handle};

#[component]
fn Preview(file: FilePath, workers: Arc<dyn Workers>, store_root: PathBuf, focused: ReadSignal<bool>) -> Element {
    let handle = use_pane_handle();
    // `with_store` gives the pane the viewer's memory: it records the views and keeps the place itself.
    let edge = use_hook(|| PaneEdge::portable(workers).with_store(store_root));
    // In the app's palette: `handle.commands()` is a `PaletteGroup<PaneCommand>`, and a picked
    // row is `handle.run(command)`.
    // Find belongs to the app too: its ⌘F opens its palette in a "find in pane" mode, which feeds
    // each query to `handle.find(query)` (an empty one ends the find), lists `handle.hits(list)`
    // (`HitList::Brief`, or `Whole` once the row for `PaneCommand::ShowAllHits` is picked) and
    // runs a picked hit with `handle.run(command)`. Closing the mode is `handle.end_find()`.
    rsx! {
        ViewerPane {
            file,
            edge,
            focused,
            handle,
            on_request: move |request| match request {
                PaneRequest::Unfocus => { /* give the keyboard back to the terminal */ }
                PaneRequest::ClosePane => { /* close the split */ }
                _ => { /* SizeHint, OpenElsewhere, File(..): carry out, or decline */ }
            },
        }
    }
}
```

All panes of a window share the one `Workers` pool. With `with_store(root)` the pane reads where each file was left and writes the recently viewed and the place on that pool, merging only its own file's entry under a lock across processes, so the viewer and the app can use one `root`: the person's data directory joined with `anyview_pane::STORE_FOLDER`, which is where the viewer's own windows keep theirs; without it the app hears `PaneRequest::Remember` and keeps the place itself, or drops it. The pane gives the keyboard back (`PaneRequest::Unfocus`) on Esc and when the focus moves from it to another part of the app. With a `look` the pane draws its selection and caret at rest while `focused` is false. A recording opens in a viewer window of its own (`PaneRequest::OpenElsewhere`) unless the app gives the pane a player (the `player` feature and `PaneEdge::with_player`); then it plays in the pane.

## Known limitations

- Audio (MP3, AAC, M4A, FLAC, WAV, AIFF and Ogg Vorbis) plays with nothing installed. Video and Opus audio need your own `mpv` and the `mpv` plugin, and the viewer says so; HEIC, HEIF and AVIF need the `heif` plugin.
- Audio played without mpv has no speed control, cover picture or chapters; with the `mpv` plugin installed, mpv plays everything.
- HTML opens as source, not rendered. Office documents show their facts and can be opened in another
  program; spreadsheets (XLSX, ODS) open as tables. RAR archives are not supported.
- Tables show the first 200,000 rows; JSON over 64 MB does not open; Markdown over 2 MB shows as source.
  A very large text file is usable at once and finishes indexing a moment later.
- Left and Right walk the files in the folder even inside a PDF, book or comic; PageUp and PageDown turn pages.
- Edits are saved in place and the original is kept under `$XDG_STATE_HOME/anyview` for a while.
- There are no settings yet. Light, dark, contrast, reduced motion and the accent colour follow what the system prefers (the
  defaults where it says nothing), and `~/.config/anyview/style.css`, when there is one, is applied over the look.
- After the last window closes the program keeps running for ten minutes so the next open is quick.
- Shortcuts follow your system's keyboard settings: Command on a Mac-style desktop, Ctrl on Windows and most Linux desktops, drawn as that platform draws them.
- Built and run on Linux (Wayland, the freedesktop portals and D-Bus). The portable build (`--no-default-features`, above) compiles the whole viewer without its D-Bus parts, and CI builds it for macOS and Windows on every change, but it has not run on either. There the video player (it needs Linux's shared-memory frames) and, on Windows, plugins are absent, and so is Open.... Single-instance, Open With, Share, Print and Trash have been exercised against fakes, not yet on a real desktop.
- It makes no network connection and sends nothing anywhere.

## Reporting a problem

If anyview panics it prints a short report and keeps the last ten under
`$XDG_STATE_HOME/anyview/crash/` (by default `~/.local/state/anyview/crash/`). Attach the newest one, the
output of `anyview --version` and the file type involved to an issue at
<https://github.com/Bardo-DE/anyview/issues>.

## Licence

MIT OR Apache-2.0, at your option: `LICENSE-MIT` and `LICENSE-APACHE`. Third-party licences are in
`THIRD-PARTY-NOTICES.md`. The viewer links your system's libasound (ALSA) dynamically, to reach the sound
card: it is LGPL-2.1, loaded from your distribution and not bundled, and it is not a codec library.
