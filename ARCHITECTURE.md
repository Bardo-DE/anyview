# Architecture

anyview is the viewer: one program that opens every common file type (images, PDF, text and
code, Markdown, tables, audio and video, fonts, archives, books, office documents) and the format
library the launcher shares, so a file looks the same in the launcher's pane and in a window. This
file is the map: which crate owns what, what may depend on what, where each concept lives, the
exact shape of each trait, and the commands that gate a change. `CONVENTIONS.md` points to the
style guides every repo shares.

anyview takes the desktop's crates (the design system, the settings, the plugin host and the viewer's own
libraries) from the bardo repository at one tag, as every app of the desktop does (its `CONSUMING.md`
section 1). The pinned block of `[workspace.dependencies]` in `Cargo.toml` is copied verbatim from bardo's
workspace dependencies; a new dependency is a change to that file first.

The plugin machinery that does not depend on what a capability is (frames, the manifest envelope, discovery,
ranking, starting and containing a process) is `plugin-host`, a crate of
bardo's, taken through one line of `[workspace.dependencies]` (section 2l).

Ten of the viewer's own libraries now live in bardo's monorepo (`crates/anyview` there) and are taken the same way:
`anyview-core`, `anyview-store`, `anyview-image`, `anyview-text`, `anyview-archive`, `anyview-book`, `anyview-font`,
`anyview-fs`, `anyview-peek` and `anyview-platform`. Their rows below say "in bardo"; this repository holds the rest.

## 1. Crates and allowed edges

Layers go lowest first. A crate names only crates in a lower layer, and
`scripts/check-boundary.sh` enforces the edges and the external boundaries below. A crate marked
planned has no directory yet; its row is the rule it will carry.

| Layer | Crate | Status | Purpose |
| --- | --- | --- | --- |
| L0 | `anyview` | exists | the library: looks into any file and gives something to draw for it, inside limits; plain types, a feature for each family of formats, no crate of this workspace and no toolkit |
| L0 | `anyview-core` | exists | in bardo: pure vocabulary: kinds, sniffing, units, sequence, actions, edits, exports, view memory, the `Peek` trait |
| L0 | `anyview-plugin-protocol` | exists | the plugin protocol, version 1: its messages, over `plugin-host`'s length-prefixed JSON frames, which it re-exports; the one crate a plugin author depends on |
| L1 | `anyview-store` | exists | in bardo: the read half of the viewer's memory, the recently-viewed history the launcher reads (`History`, `HistoryEntry`, `read_history`, `ResumeLabel`) |
| L1 | `anyview-store-writer` | exists | the write half, in this repository: the history writer and its cap, per-file view memory, the save pipeline (`Pending` to `BackedUp` to `Written`) with the versions store of kept originals under `<state>/anyview/versions`, the no-replace name claim and the file details; the shared types are `anyview-store`'s |
| L1 | `anyview-image` | exists | in bardo: raster and vector images: decode to upright RGBA8, a downscaled peek with EXIF facts, encode for export, lossless JPEG rotation |
| L1 | `anyview-pdf` | exists | pdfrum: open and share a document, lay out pages, plan and draw tiles, search across the document, outline, links, page edits, exports |
| L1 | `anyview-media` | exists | video and audio: the typestate player session over the person's own mpv, run as a child process, and the driver an actor runs (feature `player`); the built-in audio player for a machine with no mpv (feature `audio`: symphonia decodes, cpal plays); and the plan, the names and the asks of the exports a plugin writes; links no libmpv and no libav |
| L1 | `anyview-runtime` | exists | the program's threads: the bounded worker pool and its lanes, the runner that puts a back end's results in a window's mailbox, and the actors that own what cannot be shared (the media player); `anyview-core` and `thiserror` only |
| L1 | `anyview-text` | exists | in bardo: text: encodings and windowed lines, code highlighting into token classes, Markdown to HTML, CSV tables, spreadsheets (calamine), JSON trees, and the five text peeks |
| L1 | `anyview-archive` | exists | in bardo: archives: zip, tar, 7z and compressed-stream listings read inside a byte budget, extracting one entry, the archive peek, and an office package's title, author, count and embedded picture |
| L1 | `anyview-book` | exists | in bardo: books: an EPUB's package (metadata, reading order, contents), a chapter as sealed HTML (allowlisted markup, sealed styles, images inlined as `data:` URLs), a comic zip's pages in natural order, and the covers of both; reads the zip through `anyview-archive` |
| L1 | `anyview-font` | exists | in bardo: fonts: names and glyph count read with skrifa, the specimen as vector outlines, and the font peek |
| L1 | `anyview-plugin` | exists | plugins as values: the viewer's capabilities and what each handles (the `[[provides]]` entries of `plugin-host`'s manifest), the registry of which plugin serves a kind and capability, the package to suggest when none does |
| L1 | `anyview-fs` | exists | in bardo: the one place a path is opened: `OnDisk` makes the `Input` of a `FilePath` or a `Source`, `OpenFile` and `open_regular` open a regular file (a FIFO, a device or a socket is refused); it depends on `anyview-core` alone and builds on every platform the headless peek does |
| L2 | `anyview-export` | exists | the exports and printouts of images, PDFs and text documents: runs the jobs each format plans, writes each file beside the original through a temporary file renamed into place, and makes the PDF a printer takes |
| L2 | `anyview-platform` | exists | in bardo: the edge the desktop shares with the viewer: single instance and its request hand-off, the agent intents and the thumbnail cache, with their Linux implementations and fakes; `Env` and `PlatformError` |
| L2 | `anyview-system` | exists | the viewer's own services at the edge, in this repository: the media session (MPRIS), print, share, reveal, the file chooser, links, Settings, window stacking, starting a program, and finding and asking plugins, each a trait with a Linux implementation and a fake; `SystemEnv` holds the platform's `Env` and the seams the viewer adds |
| L3 | `anyview-peek` | exists | in bardo: the light tier: the registry that maps every kind to its `Peek`, the PDF, folder, video and audio (pure-Rust header parsers) and facts-only peeks, the type-erased `AnyPeeked`, `look` (its one front door: probe a file and peek at it as `Peeking` says), and the pane view (what the launcher links) |
| L3 | `anyview-machines` | exists | the viewer's pure state machines as `ui-core` machines (chrome, panel, palette, context menu, sheet, navigation, presentation, loading, the stages, key routing and the root that composes them), and the vocabulary they speak (`Command`, `EditRequest`, `PlatformAbilities`); depends on `anyview-core`, `ui-core` and `keymap` alone, with no Dioxus, no `ds` and no window, so a host that is not the viewer's window (temor, a terminal) drives the same machines |
| L4 | `anyview-ui` | exists | the viewer's window: it re-exports the machines, and adds the blocking work a worker does for them (`io`), one Dioxus view per family of formats (`families`: images, text, PDF pages (which also show books, bound as PDFs) and the facts view) and the window that draws every region (`views`) |
| L2 | `anyview-media-host` | exists | the host side of the player, for the viewer's windows and for a pane in another app's window: `PlayerHost` (the `MediaHost` the views start players with), `MediaHub` (the sessions, the desktop's one now-playing entry, a saved frame, and one source of sound at a time across panes: `AudioFocus`), the `PlayerPlugins` seam it asks (`FixedMpv` for a host with one mpv and no plugin registry) and the thread each player runs on; over `anyview-media`'s player, so child mpv and a memfd ring, no libmpv and no libav |
| L4 | `anyview-pane` | exists | the viewer as a pane another Bardo app hosts in its own window (temor, a terminal): `ViewerPane` over a `PaneEdge`, the `PaneRequest`s it makes of its host (`HostRequest` narrowed to what a region of a window can mean), and `PaneHandle`, which lends the host the pane's commands as a palette group; a thin crate over `anyview-ui`, so no new dependency, and only a host links it; with its `player` feature (off by default) a recording plays in the pane through `anyview-media-host` (`PaneEdge::with_player`), and without it a recording is handed to the host as `OpenElsewhere` |
| plugin | `anyview-ffmpeg` (in `plugins/`) | exists | the FFmpeg plugin: a program that speaks protocol v1 and runs the person's `ffprobe` and `ffmpeg` for facts, pictures and exports of video and audio; links no libav (section 2l) |
| plugin | `anyview-heif`, `anyview-raw` (in `plugins/`) | exists | the picture plugins: programs that speak protocol v1 and run the person's libheif tools (HEIC, HEIF, AVIF) or LibRaw's `dcraw_emu`/`dcraw` (a raw file in full, its preview as a thumbnail); they link no libheif and no LibRaw (section 2l, "The picture plugins") |
| plugin common | `anyview-plugin-common` (in `plugins/`) | exists | what every plugin that runs the person's programs shares, with no dependency: the size a picture is fitted to (`Fit`, `Picture`, `fitted`) and finding a program (manifest argument, environment variable, search path) |
| plugin kit | `anyview-tool-kit` (in `plugins/`) | exists | what the two picture plugins share: finding a tool (over `anyview-plugin-common`'s lookup), running it with a deadline and a cancel, reading the PNG, TIFF or PPM it wrote, and the protocol's request loop |
| dev | `anyview-plugin-fake` | exists | a test plugin that speaks protocol v1 for one invented kind, and the integration tests of discovery and the host's calls; never shipped |
| L5 | `anyview-app` | exists | the binary: the command line, single instance, the windows, the plugins that play, read and write recordings, the exports and the desktop's now-playing entry (`media`; the player host and the hub are `anyview-media-host`), and the host that carries out what the windows ask through the platform |

### Allowed edges (workspace crates and bardo; everything else is forbidden)

| Crate | May depend on |
| --- | --- |
| `anyview-core` | `ui-core` (its `#[derive(Word)]` is re-exported by `ui-core`, so its derive crate is not an edge) |
| `anyview-plugin-protocol` | nothing in the workspace: `plugin-host` without its host half (the wire), `serde`, `thiserror` |
| `anyview-plugin` | `anyview-core`, `anyview-plugin-protocol`, `plugin-host` (`host`) |
| `anyview-plugin-fake` | `anyview-plugin-protocol` (its tests also take `anyview-core`, `anyview-platform`, `anyview-plugin` as dev-dependencies) |
| `anyview-plugin-common` | nothing: std only |
| `anyview-tool-kit` | `anyview-plugin-common`, `anyview-plugin-protocol` |
| `anyview-heif`, `anyview-raw` | `anyview-plugin-protocol`, `anyview-tool-kit` (their tests also take the host's crates as dev-dependencies) |
| `anyview-ffmpeg` | `anyview-plugin-common`, `anyview-plugin-protocol` (its tests also take `anyview-core`, `anyview-platform`, `anyview-plugin` as dev-dependencies) |
| `anyview-fs` | `anyview-core`, `ui-helpers` (no features: `read_capped` behind `read_whole`, the capped whole-file read every reader of the person's files uses; owner-approved 2026-10-16) |
| `anyview-machines` | `anyview-core`, `ui-core` (the `Machine` trait, `Stamp` and `Word`, and `palette`, the toolkit's palette machine and `TypedText`), `keymap` (the keymap's nouns, for `Act`) |
| `anyview-ui` | `anyview-archive` (an office document's facts and picture), `anyview-book`, `anyview-core`, `anyview-font` (`Specimen`, the outlines a font's stage draws), `anyview-fs` (`OnDisk`), `anyview-image`, `anyview-machines` (every machine, re-exported from the root), `anyview-pdf`, `anyview-peek` (without `pane` and `media`: `probe`, so the window and the launcher's pane tell a zip document from an archive by one rule, `peek` for the card of a file no stage shows, and `StillSource`, the host's small picture of a file), `anyview-store-writer` (`file_details`, the General section of the Info tab), `anyview-text`, `ds` (the components and hooks), `ui-blitz` (the window, `TextureLayer`, and its `pdf` feature, which lays a book's chapters out on pages), `ui-core` (the `Machine` trait and `Stamp`), `ui-shell` (the missing-tool sheet, `HelperSheet`) |
| `anyview-pane` | `anyview-core` (`FilePath`, `Sequence`), with `player`: `anyview-media` (`AudioDriver`, `MpvHost`, re-exported) and `anyview-media-host` (`PlayerHost` and the hub), `anyview-peek` (`StillSource`, re-exported so a host names this crate alone), `anyview-ui` (the window, the edge and the seams), `ds` (the palette's group and row) |
| `anyview-runtime` | `anyview-core` (`work::Backend`, `Ticket`, `Stop`); `thiserror` |
| `anyview-media-host` | `anyview-core`, `anyview-media` (feature `player`; with `audio`, the built-in audio player), `anyview-platform` (without `desktop`: the `MediaSession` trait and the now-playing vocabulary; no bus), `anyview-plugin` (`Subject`, `MissingPlugin`, `Installed`), `anyview-runtime` (`Actor`, `Mailbox`), `anyview-ui` (`MediaHost`, `MediaNotice` and the rest of the seam it implements), `ds` (`ImageSource`), `ui-blitz` (`AppHandle`, `TextureHandle`); `tokio` (the hub's channels and timeout) and `thiserror` |
| `anyview-media` | `anyview-core`, `ui-core` (`Word`, for the closed vocabularies); with `audio`, `symphonia` (the decoders `anyview-peek` already links for probing) and `cpal` (the sound card) |
| `anyview-image` | `anyview-core`, `ui-core` (`Word`, for the facts' labels) |
| `anyview-text` | `anyview-core`, `anyview-fs` (`OpenFile`, for a window of lines read by offset), `ui-core` (`Word` for token classes, and `base64` for `data:` URLs) |
| `anyview-system` | `anyview-core`, `anyview-platform` (`Env`, `BusRoute`, `PlatformError`, `ThumbPixels`, `file_uri`), `anyview-plugin`, `anyview-plugin-protocol`, `plugin-host` (`host`), `base-fs` (the cover's atomic write), `base-words` (`Word` for the closed vocabularies), `settings-store-fs` and `settings-types` (the file that turns Extensions off), `ui-extensions` (the Extensions scan); with `desktop`, `zbus`, `memfd`, `futures-util` and `percent-encoding` |
| `anyview-store-writer` | `anyview-core`, `anyview-store` (the shared types and the read of the history), `base-fs` (capped reads, atomic writes and moving a damaged file aside), `base-time` (`UnixSeconds`) (and `rustix`, for the no-replace rename, extended attributes and `kill(pid, 0)`: safe wrappers, no `unsafe` here) |
| `anyview-pdf` | `anyview-core` |
| `anyview-export` | `anyview-core`, `anyview-image`, `anyview-pdf`, `anyview-store-writer` (`free_beside`, `link_new`, `partial_beside`, `sweep_leftovers`: the one way to claim a name), `anyview-text`, `ui-blitz` (`pdf`, behind the `print` feature: the printer of a text document), `ui-core` (`Word`, for the extension's slug) |
| `anyview-archive` | `anyview-core`, `ui-core` (`Word` for entry kinds) |
| `anyview-book` | `anyview-archive`, `anyview-core` (its `data:` URLs through `image_data_url`) |
| `anyview-font` | `anyview-core` |
| `anyview-peek` | `anyview-archive`, `anyview-book`, `anyview-core`, `anyview-font`, `anyview-fs` (`OnDisk`, `is_regular`, `open_regular`: the peek is the adapter that opens a path), `anyview-image`, `anyview-text`, `ui-core` (`Word`, `Size`, `Scale`); with `pane`, `ds` (the pane's components) and `ui-blitz` (`TextureLayer`, and the `pdf` feature's page cache) |
| `anyview-app` | `anyview-core`, `anyview-export` (the exports and printouts of images, PDFs and text), `anyview-image` (`Rgba8`, the picture a cached thumbnail lends the first frame, the encode of a saved frame, and `edited`, a picture's bytes after an edit), `anyview-machines` (`Trail`, the undo and redo machine the editing host steps), `anyview-media` (features `player` and `audio`), `anyview-media-host` (`PlayerHost`, `MediaHub`, `PlayerPlugins`; feature `audio`), `anyview-runtime` (the pool, the runner and the actors; the binary re-exports it as `anyview::runtime`), `anyview-pdf` (`apply`, a PDF's bytes after a page edit), `anyview-peek` (with `media` and `pane`; a recording's facts from its header when no plugin reads it, a window's size from a header, and `StillSource`, over the thumbnail cache), `anyview-fs` (`OnDisk`), `anyview-platform`, `anyview-plugin` and `anyview-plugin-protocol` (the registry and the plugins' export requests), `anyview-store`, `anyview-ui`, `ds` (`Appearance`, `WindowHost`), `ui-blitz` (`launch_idle`, `AppHandle`, `LastWindowClosed`, the clipboard), `ui-desktop` (`Desktop::probe`: whether PackageKit answers, for the Install... offer), `ui-extensions` (`look::stylesheet_for`: the chosen look Extension's sheet), `ui-helpers` (the catalog of tools, the probe and the PackageKit install of a missing one: the one crate that reaches PackageKit, on the bus `anyview-platform` otherwise owns; the binary names none of zbus) |

Dev-dependencies follow the same table, plus `wgpu` and `pollster` for `anyview`'s media-thread test (they never reach its normal build; they make the window's device and read a texture back), plus `tempfile` for `anyview-media`'s driver tests, plus `ui-harness`, `image` and `tempfile` and `anyview-platform`'s `testing` fakes for `anyview`'s window tests, plus `serde_json` for round-trip tests and `ui-core` with
its `testing` feature for `word_matches_serde` (`anyview-core`), and `tempfile` for scratch
directories (`anyview-store`, `anyview-fs`, `anyview-image`, `anyview-text`, `anyview-platform`, `anyview-peek`). `anyview-peek` also takes
`ui-harness` (a real Blitz document, and the hybrid GPU painter), `ui-lint` and `dioxus-ssr` as
dev-dependencies. `anyview-pdf` has none: its tests build their fixture in memory. `anyview-export` takes `tempfile`.

### Features

No crate turns a heavy dependency on by default: a default build of a library is its types and its
portable code, and the binary (or any other embedder) names what it links. `scripts/check-boundary.sh`
measures each crate with the features in this table (`flags_of`), so its checks see the tree a consumer gets.

| crate | feature | what it adds | the viewer |
|---|---|---|---|
| `anyview-platform` | `desktop` | D-Bus single instance with bus activation and the agent intents (Linux) | on, through `anyview/desktop` |
| `anyview-platform` | `testing` | the fakes of single instance and the thumbnail cache | tests only |
| `anyview-system` | `desktop` | the media session, portals, the file manager and Settings over D-Bus (Linux) | on, through `anyview/desktop` |
| `anyview-system` | `testing` | the fakes and the client of the media session on the shared private bus | tests only |
| `anyview-media` | `player` | the typestate player over the person's mpv | on |
| `anyview-media` | `audio` | the built-in audio player (symphonia, cpal) | on, through `anyview/audio` |
| `anyview-media-host` | `audio` | the built-in audio player (`anyview-media/audio`: symphonia, cpal) | on, through `anyview/audio` |
| `anyview-pane` | `player` | recordings play in the pane: `PaneEdge::with_player`, and `PlayerHost`, `MediaHub`, `FixedMpv` re-exported; the person's own mpv as a child process, no sound card | off (a host turns it on) |
| `anyview-peek` | `media` | a recording's header and cover (symphonia, mp4parse, matroska-demuxer) | on |
| `anyview-peek` | `pane` | the pane that draws (`ds`, `dioxus`, `ui-blitz`) | on |
| `anyview-export` | `print` | a text document printed to a PDF (`ui-blitz`'s `pdf`) | on |
| `anyview-image` | `encode` | the AVIF and metadata encoders | on |
| `anyview-app` | `audio`, `desktop` | forward the two above | both on by default; `--no-default-features` is the portable build |

### External boundaries (`scripts/check-boundary.sh`)

| Crate | Never reaches |
| --- | --- |
| `anyview-core` | `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `ffmpeg-sys-next`, `image`, `syntect`, `blitz-dom`, `anyrender`; `serde_json` outside tests |
| `anyview-store` | `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `image`, `blitz-dom`, `blitz-paint`, `anyrender`: blocking file I/O only, so the launcher links it cheaply |
| `anyview-image` | `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, the `blitz-*` crates, `anyrender`, `syntect`, `pulldown-cmark`: blocking decode and encode on the caller's worker, no spawning, no clock |
| `anyview-text` | `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, the `blitz-*` crates, `anyrender`, `image`, `resvg`, `jxl-oxide`: blocking reads on the caller's worker, no spawning, no clock |
| `anyview-peek` | `mpv-wgpu-player`, `rsmpv`, `rsmpv-sys`, `ffmpeg-next`, `ffmpeg-sys-next`, `zbus`, `ashpd`, `cpal`, `alsa`, `alsa-sys` anywhere in its tree: no libmpv, no libav, no D-Bus and no sound card in the launcher's process, and no `anyview-media` at all (it probes with `symphonia`; playing is the media crate's). Its `media` feature (off by default; the viewer and the launcher ask for it) pulls in `symphonia`, `mp4parse` and `matroska-demuxer`, pure-Rust readers of a recording's header (section 2f); without it the crate leaves them out and a recording is peeked as facts only. `wgpu`, pdfrum and `tokio` are in its tree (they come with `ui-blitz`, which the launcher links) but it never names them itself: the DIRECT table of the script. Its tree is held to a package-count budget, and so is its headless tree (`--no-default-features`: no `pane`, so no `ui-blitz`, `dioxus` of its own or renderer, and no `anyview-image` encoder), which reaches none of `ui-blitz`, `wgpu`, `rav1e` or `zbus` and builds on macOS and Windows |
| `anyview-pdf` | `dioxus`, `tokio`, `zbus`, `wgpu`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, the `blitz-*` crates, `anyrender`, `image`, `resvg`, `jxl-oxide`, `syntect`, `pulldown-cmark`, `rayon`: the one crate that names pdfrum. It draws to CPU pixels with the vello-cpu rasterizer and never encodes them (`anyview-image` owns every raster encoder), spawns nothing and has no pool |
| `anyview-export` | `zbus`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `ffmpeg-sys-next`: blocking work on the caller's worker, no spawning, no clock. It names none of `pdfrum`, `image`, `wgpu`, `tokio` or the renderer itself (the DIRECT table of the script): the PDF comes through `anyview-pdf`, the pixels through `anyview-image`, and the printed page through `ui-blitz`'s `pdf`, which only the `print` feature links |
| `anyview-machines` | `dioxus`, `ds`, `ui-blitz`, `ui-shell`, `ui-motion`, `ui-style`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `image`, the `blitz-*` crates, `anyrender`, `syntect`: pure values and `step` functions, no spawning, no clock, no disk; the script also fails on a source file that names Dioxus, the toolkit's components, a decoder, the disk, a thread or a clock, and checks `cargo tree -p anyview-machines -e normal -i dioxus` is empty |
| `anyview-ui` | `zbus`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`: the player and the platform reach the views as `MediaHost`, `anyview-platform` traits and `HostRequest`s, never as dependencies. It never names `pdfrum` itself either, though `pdfrum` is in its tree through `anyview-pdf`. `tokio` and `wgpu` arrive only through `ui-blitz`, `image` through `anyview-image` and `pdfrum` through `anyview-pdf` (the DIRECT table of the script); the library never names them. The machines are in `anyview-machines` (below), which the script holds to that |
| `anyview-pane` | `zbus`, `ashpd`, `action-provider`, `action-core`, `account-core`, `mpv-wgpu-player`, `rsmpv`, `rsmpv-sys`, `ffmpeg-next`, `ffmpeg-sys-next`, `cpal`, `alsa`, `alsa-sys`; and it never names `wgpu`, `tokio` or `pdfrum` itself (the DIRECT table): it asks the OS for nothing, and abilities arrive as `PlatformAbilities`. Budget 590 packages (the window's 589 and the crate); the viewer and the peek budgets are untouched since only a host links it. With `player` it may reach `mpv-wgpu-player` (the child-process host) and `anyview-platform`'s portable half, and still none of the bus, the intents router, the accounts service, `rsmpv`, libav, `cpal`, `alsa` or `symphonia`: a second table in the script (`PANE_PLAYER_FORBIDDEN`) and a budget of 607 |
| `anyview-media-host` | `zbus`, `ashpd`, `action-provider`, `action-core`, `account-core`, `prov`, `rsmpv`, `rsmpv-sys`, `ffmpeg-next`, `ffmpeg-sys-next`, `cpal`, `alsa`, `alsa-sys`, `symphonia` in its default tree: no bus, no libmpv or libav and no sound card; the desktop's now-playing entry is a `MediaSession` the host passes in (the binary's MPRIS one), and the built-in audio player is its `audio` feature. Budget 606 packages. It starts threads, but only the media thread of a player and only through `anyview-runtime`'s `Actor` |
| `anyview-runtime` | `dioxus`, `ds`, `ui-blitz`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `image`, `syntect`, the player, libmpv, libav: pure threads over `anyview-core`. Budget 34 packages |
| `anyview-archive` | `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `ffmpeg-sys-next`, the `blitz-*` crates, `anyrender`, `image`, `resvg`, `jxl-oxide`, `syntect`, `pulldown-cmark`, `skrifa`: blocking reads on the caller's worker inside a byte budget, no spawning, no clock; the one crate that names the container codecs |
| `anyview-book` | `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `ffmpeg-sys-next`, the `blitz-*` crates, `anyrender`, `image`, `resvg`, `jxl-oxide`, `syntect`, `pulldown-cmark`, `skrifa`: blocking reads on the caller's worker, no spawning, no clock; it names no codec (the zip comes through `anyview-archive`) and decodes no picture |
| `anyview-font` | the same, and the archive codecs (`zip`, `tar`, `sevenz-rust2`, `flate2`, `bzip2`, `ruzstd`, `lzma-rust2`): the one crate that names `skrifa` for reading a face |
| `anyview-platform` | `dioxus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `image`, the `blitz-*` crates, `anyrender`, `syntect`, `pulldown-cmark`, `resvg`, `jxl-oxide`: the edge knows the desktop, not the pictures; it spawns no thread and runs on the binary's tokio runtime |
| `anyview-app` | `rsmpv`, `rsmpv-sys`, `ffmpeg-next`, `ffmpeg-sys-next` anywhere in its tree: it links no libmpv and no libav, and runs the person's mpv and the FFmpeg plugin as programs. It never names, in its own manifest, `cpal`, `symphonia`, `zbus`, `ashpd`, `freedesktop-*`, `wgpu`, `mpv-wgpu-player`, `rsmpv`, `rsmpv-sys`, `ffmpeg-next`, `ffmpeg-sys-next`, `pdfrum`, `image`, the `blitz-*` crates, `anyrender` or `dioxus-native` (the DIRECT table): the bus, the renderer and the decoders come through the platform and the window crates. It does name `dioxus`, for the root component every window shares, and is exempt from the "only `anyview-platform` reaches `zbus`" check for the same reason it links that crate; the DIRECT row holds it to not naming it. The runtime (`anyview-runtime`) stays generic over the back ends and names none of them |
| `anyview-media` | `dioxus`, `tokio`, `zbus`, `pdfrum`, `image`, `syntect`, `pulldown-cmark`, `resvg`, `jxl-oxide`, the `blitz-*` crates, `anyrender`: the one crate that names `mpv-wgpu-player` (with its `player` feature), built with the `subprocess` host only, so no libmpv and no `rsmpv`. Its `audio` feature names `symphonia` and `cpal`, which the launcher's library must never reach (`anyview-peek` links symphonia for probing and never `cpal`). It spawns no thread of its own (cpal's callback thread and the `null` output's clock are the only ones), reads no clock beyond that output's, draws nothing and has no runtime: `anyview-media-host` runs its driver on the media thread and the binary runs its exports on the pool |
| `anyview-plugin-protocol` | `anyview-core`, `ui-core`, `toml`, and everything `anyview-core` never reaches: `plugin-host`'s wire (no `host` feature, so no `toml`), serde and thiserror only, so a plugin author's tree stays theirs |
| `anyview-plugin` | `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `image`, the `blitz-*` crates, `anyrender`, `syntect`: pure values, no effects |
| `anyview-plugin-fake` | what the protocol crate never reaches, and `anyview-core`: a plugin knows the protocol and nothing of the viewer |
| `anyview-heif`, `anyview-raw`, `anyview-tool-kit`, `anyview-plugin-common` | the same as `anyview-ffmpeg` below, but `image` is theirs to name (they read the PNG, TIFF or PPM a tool wrote): and `libheif-rs`, `libheif-sys`, `libraw-rs`, `libraw-sys`, `rsraw`, `rawloader` and `rawler` are forbidden in every crate's tree, with the libmpv and libav bindings |
| `anyview-ffmpeg` | `anyview-core`, `anyview-media`, `anyview-platform`, `anyview-plugin`, `anyview-ui`, `anyview-peek`, `ui-core`, `ds`, `ui-blitz`, `toml`, `dioxus`, `tokio`, `zbus`, `wgpu`, `pdfrum`, `mpv-wgpu-player`, `rsmpv`, `ffmpeg-next`, `ffmpeg-sys-next`, `image`, `blitz-dom`, `anyrender`, `syntect`: a plugin knows the protocol, `serde`, `serde_json` and `thiserror`, and runs programs; it never links the libraries those programs are made of |
| every crate | `rsmpv`, `rsmpv-sys`, `ffmpeg-next`, `ffmpeg-sys-next`: no binding of libmpv or libav anywhere in the workspace (the script checks every crate in `crates/` and `plugins/` and `Cargo.lock`), and `dev/no-linked-codecs.sh` reads `ldd` of the built binary for `libmpv` and `libav*` |
| every crate but `anyview-platform` | `zbus`, `ashpd`, `freedesktop-*`, and the macOS and Windows bindings (the script checks the `zbus`, `ashpd` and `freedesktop` names for every crate in `crates/` and `plugins/`) |

`anyview-image` depends on `image` (png and jpeg from the pinned block, gif, webp, bmp, tiff, ico, tga,
qoi, exr and hdr added by its own manifest), `psd` (Photoshop, MIT OR Apache-2.0), `icns` (Apple icons, MIT),
`jxl-oxide`, `resvg` (without text), `kamadak-exif`, `thiserror` and `ui-core`; with the `encode` feature
(which the viewer and its exports turn on) also `img-parts` and `ravif`. `anyview-text` depends on `syntect` (the pure-Rust regex engine, no
oniguruma), `pulldown-cmark`, `csv`, `serde_json`, `serde`, `encoding_rs`, `unicode-segmentation` (the editor's caret motion), `thiserror` and `ui-core`.

`anyview-archive` depends on `zip` (deflate only: the central directory needs no codec, extracting an entry does), `tar`, `flate2` (its pure-Rust back end), `ruzstd`, `lzma-rust2`, `bzip2` (its pure-Rust `libbz2-rs-sys` back end), `sevenz-rust2` (decoders only, no encoder), `thiserror`, `anyview-core` and `ui-core`; no C library. `anyview-book` depends on `anyview-archive`, `roxmltree` (the package documents of an EPUB as a read-only tree), `thiserror`, `anyview-core` and `ui-core`. `anyview-font` depends on `skrifa`, `miniz_oxide` (the zlib streams of a WOFF), `thiserror` and `anyview-core`.

`anyview-peek` depends on the five crates below it, `anyview-fs`, `ui-core` and `thiserror`; its `pane` feature adds `ds`,
`ui-blitz` (feature `pdf`) and `dioxus`. Outside `card/` (and the PDF raster that feeds it) no module names a type of
`ds` or dioxus: the PDF page is the peek's own `PageLook` and `PageTrouble`, and the card converts them to the toolkit's
`PdfPage` at its boundary (`card/page.rs`). The headless tree has no dioxus, `ui-motion` or `ui-style`, and
`scripts/check-boundary.sh` fails if one returns. `wgpu` is not an exception to its rule so much as a fact of `ui-blitz`: `TextureLayer` and the PDF
thumbnail cache both live there, the launcher is a Blitz window and already links the renderer, and the
pane reaches the device only through `ui_blitz::use_gpu`, never by naming a `wgpu` type (FINDINGS, "The pane
and `wgpu`").

`anyview-pdf` depends on `pdfrum` (the pinned block's facade, with its `markdown`, `forms` and `edit` features added by the
crate's own manifest), `pdfrum-edit` (for `reorder_pages` and page-range writes, which the facade's
`DocEdit` lacks, and the annotation writers), `pdfrum-doc` (a form's fields as data, with the widgets that draw them, which the facade does not hand out), `pdfrum-common`, `pdfrum-object` (the dictionary keys a widget is read by) and `thiserror`.

`anyview-core` depends on `serde`, `thiserror`, `infer` and `ui-core` and nothing else. It does no
I/O and reads no clock: a function that needs bytes takes them (`FileHead`, `ZipEntries`), and one
that needs the time takes it.

## 2. Modules inside `anyview-core`

`lib.rs` declares private modules and re-exports each public item once at the crate root; there is
no other public path. A module names only modules above it in this list.

| Module | Holds |
| --- | --- |
| `error` | `CoreError`, the crate's one error |
| `units` | page, section (`SectionIndex`, `SectionCount`: the chapter or comic page of a book), media (time, length, volume, speed, chapter, time range, bitrate), ratio, zoom, turn, content-space and pixel newtypes; all integer |
| `media` | what a player says of a recording: `StreamKind`, `MediaTrack`, `TrackPlay`, `MediaChapter`, `VideoPresence`, `MediaTags` |
| `source` | `FilePath`, `FileName`, `FileStamp`, `Source` (a file's serialisable identity), `ReadAt` (bytes read by offset: a byte slice, a `Vec`, an `Arc`, an open `File`, or anything a host implements it for) and `ReadAtStream` (a `Read + Seek` over one), and `Input` (what a peek reads: name, stamp, shared bytes and, when they are a file of their own, the path; made from `&FilePath`, `&Source` or a name and a `Vec<u8>`) |
| `kind` | `FormatKind`, `Mime`, `FormatDetail`, `SyntaxName`, `kind_of_mime` and the format families |
| `sniff` | `sniff`, `sniff_zip`, `sniff_ole`, `Sniffed` and the head, entries and OLE directory names (`OleStreams`) they read; a head that is not UTF-8 but is printable bytes is plain text under a text extension (a legacy encoding) |
| `sequence` | `NonEmpty`, `Sequence`, `moved`, `neighbours` |
| `markup` | what a person writes on the pages of a document and the file keeps as standard annotations: `PageRect` and `PagePoint` (thousandths of the displayed page, from the top left), `Mark` (a page, a `MarkColor`, a `MarkShape`: highlight, underline, strike-through, note, rectangle, oval, line, arrow, text box; and `existing`, the `MarkRef` of the annotation the file already held that it stands for; `bounds`, `is_at`, `moved`), `MarkTool`, `FieldFill` and `MarkupSave` (the fields filled, the marks to write, made or changed, and the held marks removed, which the host writes) |
| `form` | `FormWidget` (one place a field is drawn: its name, `WidgetKind`, `WidgetAccess`, page, `PageRect`, value, the state that means on, the options), in the order the document lists them, which is the order Tab walks |
| `edit` | `Edit`, `EditKind`, and `Adjust` (a picture's whole adjustment as one value: cut to a `PixelRect`, `Reflection`, `QuarterTurn`, resized; `turned`, `flipped` and `cropped` fold each new step into it, so a series of edits is one `Edit::Adjust`) |
| `find` | `FindOptions` (how a find matches: `CaseMatch` and `WordMatch`, `#[non_exhaustive]` with `DEFAULT` and `with_*`; the one set text and PDF search both read) and `FindOption` (`MatchCase`, `WholeWords`: one toggle of it, with its label) |
| `action` | `FileAction`, `Reach`, `reach`, `shortcut`, `own_keys`, `file_action_of` |
| `export` | the per-format export enums, `AudioTarget`, `ExportChoice`, `ExportJob` (its `Transcode` is a cut, a track or a conversion of a recording) and its payloads |
| `resume` | `Resume`, `TrackChoice` |
| `facts` | `Fact`, `Facts`, `FactLabel` (and where each label is listed by default: `group`, `tier`), `FactGroup` (the sections of the Info panel, in display order, `General` last), `Tier` (headline rows make the summary line, `Facts::summary`), `FactValue` and its constructors (size with exact bytes, date, coordinate, altitude, version), `FactTime`, `LocalZone` (the person's time zone, read from the system by `jiff`; every shown time is converted to it and never names a zone), `Coordinate`, `kind_name` (Finder's "JPEG image"), and `FileDetails` with `Facts::general` (the General section: kind, size, created, modified, where, where from, permissions); `label`, `group`, `value`, `when`, `place`, `summary`, `kind_name` and `file` are private |
| `peek` | `Peek`, `PeekBudget` (`deadline_from_now`), `Deadline` (the budget's time as an instant a long loop asks about; cooperative; an `Interrupt`) |
| `work` | `Backend`, `Stop`, `Interrupt` (the one question a loop asks to end early: a peek's `Deadline` and a viewer job's `Stop` both answer it; reading the clock is its implementations', not the loop's), `Ticket`, `Ticketed`: the contract with the threads. The one public module: reached as `anyview_core::work::X` |
| `APP_NAME` | the name a person sees ("Viewer"): the welcome title, the helper sheet, the now-playing identity. Identifiers (binary, app id, bus names) keep `anyview` |
| `profile` | the one match on `FormatKind`: `actions_for`, `edits_for`, `mime_for`, `has_stage` |

## 2a. Modules inside `anyview-store-writer`

Same rules as section 2: private modules, each public item re-exported once at the crate root.
`io` is the only module that touches the disk; the others are pure, except the file-system modules
named below.

| Module | Holds |
| --- | --- |
| `error` | `StoreError`, `StoreOp` |
| `viewed` | `Viewed`, seconds since the epoch, handed in by the caller |
| `label` | `ResumeLabel` and `resume_label`, the row subtitle derived from a `Resume` |
| `history` | `HistoryCap`, `HistoryEntry`, `History` and the pure `history_after_view` |
| `record` | the per-file record, its hashed file name, `applicable` and `prune_decision` (private) |
| `io` | the effects: `Job` and `Done` (probe a file, make its first frame, open it, read a window of lines, search it, open a neighbour ahead, read a stamp, list a folder), `Workers` (the pool the binary owns), `Work` (with its `WorkLane` and `WorkKind`), `Reply`, `Seams` (the seams the host lends a window, `Default` = every seam absent, with `with_*` builders; `#[non_exhaustive]`) and `Edge` (what one window is wired to, made by `Edge::new(workers, on_request, seams)`), `HostRequest` (what it asks of the binary, among them `Provide`: install this tool), `Need` (a `Needs` row with the tool that would answer it), `HelperSource` and `HelperWords` (what the host lends the sheet to word it), `ResumeSource` and `FileLocks` (what the binary lends it to read; the small picture it lends for a first frame is `anyview_peek::StillSource`), `folder_sequence`, `Backend` and `Stop` |
| `reader` | `read_history`, `HistoryRead`: the API the launcher links |
| `writer` | `StoreWriter`: `record_view`, `save_resume`, `load_resume`; any number of writers, in any number of processes, may share one root: each write holds `guard::StoreLock` (an advisory `flock` on `<root>/.lock`), reads what is on disk, merges in only its own entry and replaces the file atomically, so the last writer wins per file, never per store; readers take no lock |
| `guard` | `SaveTurn` (one save of a file at a time in this process) and `StoreLock` (one writer of a store at a time across processes); both private |
| `save` | the save pipeline: `Pending` (bytes in memory, or `Pending::from_file`: a file read as it is written, for a cut recording), `BackedUp` (consumed by `write_in_place`), `Written`, `Durability` |
| `versions` | `Versions` (back up, list, restore), `Version`, `VersionId`, `KeepPeriod`, `SavedAt`; kept versions are private (`0700` folders, `0600` files), a version identical to the file's latest is not made again, a sidecar that cannot be read is skipped by `list` |
| `prune`, `rekey` | `Versions::prune` (by age, the half-made files of a crash, then the size cap `DEFAULT_CAP`, a file's newest version never; nothing by age when the clock is over a year past the newest version) and `Versions::rekey` (a renamed file's versions follow it) |
| `place` | `free_beside`, `is_free`, `rename_noreplace` (`renameat2` with `RENAME_NOREPLACE`, a link and unlink where the file system has none), `link_new`, `copy_new`, `partial_beside`, `is_taken`: Rename, Duplicate and every export claim names here, never by looking first |
| `details` | `file_details`: a file's size, dates, folder, permissions and the address it was downloaded from (the `user.xdg.origin.url` attribute), as `FileDetails`; best effort, a field the file system lacks is absent |
| `attrs`, `sweep`, `guard`, `original` | the owner, extended attributes and ACLs a save and a copy keep, and `is_read_only`; `sweep_leftovers` (temporary files of dead processes); one save of a real path at a time in the process; a file's identity at backup time, for the stamp check before the rename |

A save writes a temporary file beside the original (its mode, owner, xattrs and ACLs, named for the
process and a counter), syncs it and renames it over; a file with other hard links is written in place
after the backup so the links stay one file; a read-only file is refused. If the file changed since the
backup, what it holds then is kept before it is replaced. A save that fails before it touched the file
drops the copy it kept. A folder sync that fails after the rename is `Durability::Unconfirmed`, not an
error.

On disk, under a root the caller names: `history.json` (the `History`, newest first, capped) and
`resume/<hash of path>.json` (one record per file: path, `FileStamp`, `Resume`). A file is written
whole to `<name>.tmp` beside it, synced, and renamed over the old one, so a reader never locks and
never sees a partial file. There is no database: `redb` takes an exclusive file lock that blocks the
launcher while the viewer runs. The viewer is the one writer.

## 2b. Modules inside `anyview-machines` and `anyview-ui`

Same rules as section 2: private modules, each public item re-exported once at the crate root.
The modules from `chrome` to `viewer` in the table below, and `abilities` (`DesktopService`,
`PlatformAbilities`), are the crate `anyview-machines`; `io`, `families`, `views` and `look` are
`anyview-ui`, which re-exports every machine name from its own root (`anyview_ui::Viewer`), so
callers do not change. `anyview_machines::seam` is `#[doc(hidden)]`: the few names the views need
beyond the machines' surface (`entries`, `app`, `rows`, `standing`, `WrapChoices`). Each
region is a directory with `model.rs` (the states, inputs, outputs and params), `step.rs` (the
`Machine` impl) and `tests.rs`; a table in a test file is exempt from the size aim.

| Module | Holds |
| --- | --- |
| `chrome` | `Chrome`, `PinReasons` (a never-empty set), `ChromeParams` |
| `panel` | `Panel`, `PanelTab`, `PanelTabs` |
| `markup` | `PdfMarkup` (what is written on the open PDF and not saved: the fields filled by name, the marks made, the field the keyboard is in, the mark picked, the words selected, the shape being drawn, and the steps ⌘Z takes back and ⇧⌘Z does again; a run of letters in one field is one step), `MarkupIn`, `MarkupOut` (a page to show when Tab goes to a field on another), `Allowance` (what the document lets the person do) and `Using` (what the pointer does on the pages, which follows the pointer tool). A plain state like `PictureEdits`, held by the `Viewer`; the file is written only when the host is asked to (⌘S, as `Edit::Markup`, with the fields and marks read from this state when the request is carried out) |
| `picture` | `PictureEdits` (the open picture's changes that are not saved: one `Adjust`, the steps ⌘Z takes back and ⇧⌘Z does again, and the crop rectangle while it is drawn), `PictureEditIn`, `PictureEditing`, and the rectangle's arithmetic (`CropBox`, `CropGrip`, `CropShape` and `CropLean` as `CropAspect`: where a press takes hold, how a drag moves it, what a held aspect makes of it, all in whole pixels of the picture as shown). A plain state like `Hand`, held by the `Viewer`; the file is written only when the host is asked to (⌘S, as `Edit::Adjust`) |
| `trim` | `MediaTrim` (the open recording's trim: the bar's two handles while it is up, the stretch kept once it is applied and not saved, and the step ⌘Z takes back), `TrimIn`, `TrimWindow`, `MIN_KEPT`. A plain state like `PictureEdits`, held by the `Viewer`. While a stretch plays (the bar up, or a trim applied) `viewer/region.rs::stage` keeps the media stage inside it by rewriting its inputs (`viewer/trim.rs::within`), so any player that takes Seek and SetPlayback plays only that stretch, the built-in audio one included. The file is written only when the host is asked to (⌘S, as `Edit::Trim`): the FFmpeg plugin's `cut` target writes the cut into the scratch folder, and the store saves it over the file from there (`Pending::from_file`), the original kept as a version |
| `palette` | the toolkit's `PaletteState` (`ui_core::palette`: closed, or open with its text and highlight), under the names `Palette`, `PaletteOut` and `PaletteParams` (the ranked rows: commands, and for a find `Command::FindHit` rows, "Show All" and the `Command::FindOption` rows of Match Case and Whole Words); the `PaletteScope` (the commands the text names, or, as a find, the file's hits first) is not in it but in `Viewer::palette_scope`, and `step_with_scope` steps the two together: opening as a find, the Find row and "Show All" keep the palette open and change the scope, a find option is run and keeps it open as it is, and every other input is the toolkit's machine's, so anyview, temor's bar and a host of the pane walk rows by one machine |
| `context` | `ContextMenu` (closed, or open with its corner), `ContextParams` (the rows and where a key opens it), `ContextPick`, `ContextEntry`, `Spot`, and `entries`: which of the palette's commands a Mac's context menu shows, in what order, under what titles, with its rules |
| `sheet` | `Sheet`, `ExportDraft` (one format's export choice), `Sheet::Picture` with `PictureSheet` (Adjust Size: `ResizeDraft`, which keeps a width and a height in pixels or percent in proportion; and the Save, Don't Save, Cancel question asked before the window closes or another file opens, with the `PictureDeparture` it holds), and the install question for a missing tool: `Sheet::Helper` with `HelperPhase` (`Ask`, `Installing`, `Failed`, `NotFound`, `Unsupported`), `SheetIn::OfferHelper` and `HelperEnded(Helper, HelperEnd)`, `SheetOut::Provide` and `Reopen` |
| `navigate` | `Navigate` over the core `Sequence`; `Leave` ends a walk when a dropped file is not one of the list |
| `presentation` | `Presentation` |
| `load` | `Load`, `Ticket`, `freshness` (whether a file on disk is still the one opened: the decision behind a reload) |
| `stage` | `Stage` and its six machines (`raster`, `pdf`, `media`, `text`, `table` (the sheet and the row the cursor is on, and the `ColumnSort` that orders its rows, with `is_numeric` and `sorted_rows`) and `tree` (which nodes are open); the last two ask nothing of the window, so their `Out` types are empty; the media one steps on the player's events as `PlayerEvent`s and answers in `PlayerCommand`s, both the machine's own types), the shared `find` and `zoom` parts, `dispatch` (a command or a key becomes an input for the stage that is showing) and `resume` (the place a stage keeps, and the input that puts one back) |
| `keys` | `route`, `Route`, `Regions` |
| `viewer` | `Viewer`, `ViewerIn`, `ViewerOut`: the root |
| `command` | `Command` (a file action or a stage command), `StageCommand` and its keys |
| `typed` | `TypedText`: a query or a name, a static literal or typed |
| `trail` | `Trail`, `TrailIn`, `TrailOut`, `TrailStacks`: undo and redo for one file as a pure machine over the versions its saves kept, generic over what names a version; the editing host steps it |
| `io` | the effects: `Job` and `Done` (probe a file, open it, read a window of lines, draw tiles of a PDF), `WorkLane` (how soon a job is wanted: `Job::lane` is its one decision), `Workers` (the pool the binary owns), `Work`, `Reply`, `Seams` (the seams the host lends a window, `Default` = every seam absent, with `with_*` builders; `#[non_exhaustive]`) and `Edge` (what one window is wired to, made by `Edge::new(workers, on_request, seams)`), `HostRequest` (what it asks of the binary), `Backend` and `Stop`; `media` is the seam to the player: `MediaHost` (starts one for a file), `MediaLine` (what a window holds of it), `MediaNotice` (what it reports, in the machine's terms), `MediaWake`, `SlotPixels` |
| `families` | the full tier: `StageView` (one implementation per family of formats), the registry (`visit`, `family_of`, the one match on `FormatKind`), the views `raster`, `text`, `table` (the toolkit's `VirtualTable`: a row-number gutter, numeric columns at the trailing edge, hairline column rules, resizable columns, a view-only sort; the cell of a mounted row is asked of the sheet by `(row, column)` through the sort's order; the panel's Sheets tab lists the sheets and a footer note says a long file is cut), `tree` (visible nodes in a `VirtualList`, JSON Lines as one tree of its lines), `pdf` (its side panel's two lists are the toolkit `VirtualList`s: a thumbnail is asked of a worker when its row is mounted, so one is drawn for the rows on screen, at a fixed width because the list needs each row's height up front; the Contents list folds through `OutlineFold`, which the PDF shelf holds and the panel steps, the arrow keys handled in the list's wrapper so the window does not also read them; and, in `pdf/bound`, a book bound as a PDF), `media` and `peek_only` (office facts and the document's thumbnail), `card` (`InfoCard`, the one file card: the Info panel's Info tab and the facts-only stage draw it) and `found` (the capsule's part of a find: the `3 of 17` readout and the steps; finding itself is the palette's, below); the text view's `edit` module is the editor (the surface, the key table and the translation of what it hears into `Session` commands). A table and a tree edit through the document: `TableDoc` and `TreeDoc` hold their `TableEdits` and `TreeSession` beside what they show, a family's `edit` carries out what its stage asked of them (`EditDone`: what the stage is told, and a save's bytes or the job that builds them), and `inline_edit` is the plain text field a cell or a node is typed into. A family's `hit_lines` gives the palette the places the find found, as `HitLine`s. The media view: `MediaDoc` (the player started for a file), `MediaShelf` and `MediaLive` (what the window last heard of it: position, volume, tracks, chapters, trim marks), the capsule's slots, the panel's Tracks and Chapters tabs, and the album card of an audio file with no picture |
| `views` | the window: `ViewerApp`, `Launch`, `WelcomeApp` (the window of a launch with no file: an Open button, a drop target, ⌘O); `failed` (the screen of a file that did not open: the reason in words, and Show in Folder where there is a file manager); `window` (the component), `shelf` (the results the window holds, and `Dispatch`), `carry` (what each output of the root does), `arrive` (each result of a worker as an input), `effects` (what waits on a probe or the device), `editing` (the text being edited: reading the file for it, saving it, the stamp of the file under it, its find), `preloads` (the files opened ahead); the chrome, the palette, `context` (the right-click menu: the toolkit's `Menu` with `MenuPlacement::Context`, placed at the point the machine holds), the panel (the window's sidebar: the toolkit's `Sidebar` on the 32 ladder with the flat fill, in the body of the left `SplitView` pane and wrapped in `EdgePeek` with `SplitPane::peeking`, never the toolkit's `SidePanel`; it is one `Sidebar`: the file's views are the rows of its first section, and the chosen view's content is a `SidebarSection::Fill` under them, which takes the room that is left and is drawn only once the sidebar is open; the rows stay when a file has only the Info view; a button with the `PanelLeft` icon on the titlebar's leading side (`Titlebar`'s `leading`, titled Hide Sidebar or Show Sidebar with the Toggle Sidebar chord) toggles it for a file that has views, in a window with room for the bar's controls, never in a pane (which has no titlebar); folded away it peeks from the window's edge, and below 480 logical pixels it lies over the stage with a click-away behind it; it shrinks the stage, not the window, and its width is the split view's. Whether it is open and the view it is on are kept across launches with its width, by the host's `PanelMemory`: `PanelKept` in `anyview-core`, `panel.json` in the store), the sheets (`resize`: Adjust Size; `unsaved`: the Save, Don't Save, Cancel question, which knows nothing of what the changes are so that a text editor can ask it too), key events as presses (`press`: the keymap's action for a chord, else the plain key), `stylesheet` (one sheet for each concept: `window.css`, `peek.css`, `sheets.css`, `welcome.css`, and one beside each family's view) |

**Editing text.** Plain text, code and Markdown source are edited in place (`TextStage::Editing`: Return or Edit
in the palette starts it, Done ends it). The machines hold only whether the text has unsaved changes and whether
the file changed on disk (`Edited`); the text itself is an `anyview_text::Session` the window holds (the shelf's
`EditShelf`, lent to the views as `StageCx::edit`) so that the surface, the save, the find and the title bar's
edited dot all see one text. The view (`families/text/edit`) is a toolkit `EditSurface` around the Source line room:
the lines are the app's own spans with a `data-edit-node` for each, and the caret, the selection and the preedit
are drawn from the surface's geometry. A file is read whole on a worker (`Job::EditRead`), refused in words if
it is not UTF-8, and written by `HostRequest::SaveText` through the store's pipeline (the original kept first,
then the atomic write in place); the host says how it ended with `Edge::saved`, not by `Edge::changed`, so the
window's own write is not taken for another program's and the editor keeps its place. While the text is edited
the window's key handler passes on only the window's presses (`Press::for_the_window`: Esc and the actions that are not the text's own); everything else, undo and redo included, is the surface's.
Leaving with unsaved changes (another file, closing by key, Done) is held as a `Departure` behind the one
`Unsaved` sheet (the picture's changes ask it the same way) and goes ahead once the host reports the save or the person lets the text go. A find over the
text searches the `Session`, and again after every change. Wrapping starts by kind (`WrapChoices`: text and
Markdown wrap, code runs on) and follows the person's last choice for the kind.

## 2c. Modules inside `anyview-image`

Same rules as section 2: private modules, each public item re-exported once at the crate root.
Everything is blocking and runs on the caller's worker: no runtime, no spawning, no clock. `decode`
and `decode_bytes` are the one way pixels come out, and `encode` the one way they go in.

| Module | Holds |
| --- | --- |
| `error` | `ImageError` |
| `pixels` | `Rgba8` (straight alpha), `PremultipliedRgba8`, and the one conversion between them |
| `orientation` | `ExifOrientation` (a `Mirror` then a clockwise `QuarterTurn`), its tag table and `applied` |
| `exif` | `ExifFacts`, `Exposure`, `Ratio`, `SignedRatio`, `Flash`, `Location`: read with `kamadak-exif` (camera, lens, settings, bias, flash, software, copyright, density, and the GPS block; the body and lens serial numbers are never read); `ExifFacts::camera_facts` are the rows a preview may list; `ExifFacts` holds no place, and `Location::of_file` (read by `picture_facts` alone) is the place, which only the viewer's own Info panel lists; `format` words them; `patch` writes the orientation entry (private) |
| `picture_facts`, `resolution` | `picture_facts`: the colour, density, camera and location rows of the viewer's Info panel; `Resolution`: dots an inch from EXIF, a PNG `pHYs` chunk or a JPEG's JFIF block |
| `scale` | `resized` (the export's `Resize`); peek-budget fitting (private) |
| `decode` | `decode`, `decode_bytes`, `declared_size` (the upright size from the header and EXIF alone), `Decoded` (a still, an `Animation` with its `Plays`, or a `HeldStill` when the frames pass the 256 MiB cap), `Frame`, `FrameCount`, `ColourInfo`; `codec` is the one match on `RasterFormat`; `ceiling` (the peak memory a decode may hold, checked from the header before any pixel is decoded), `stills`, `plays` (loop counts from the container), `frame_count` (frame counts from the container, without decoding), `highrange` (EXR and HDR, tone mapped with extended Reinhard then sRGB), `layered` (Photoshop composite, largest icon of an ICNS), `jxl`, `svg`, `svg_limits` (a drawing's filter work and nested pictures, checked from its tree before it is drawn) and `look` are private |
| `decode::natural` | `natural_size`: the upright size a picture shows at, read from the first 256 KiB of the file (a header and its EXIF orientation, or an SVG's root tag); nothing is decoded and the claim is not checked against a decode's ceiling |
| `peek` | `RasterPeek` and `VectorPeek` (the two `Peek` implementations), `ImagePeek`, `PeekedFormat` |
| `encode` | `encode`, `encode_bmp`, `encode_with_metadata`; `codecs`, `avif` and `metadata` (EXIF and ICC splicing with `img-parts`) are private |
| `export` | `plan_export` (an image choice as `ExportJob`s: pure), `encode_file` (a file resized and encoded, keeping its metadata or not), `ImageFile` (a file's, or a comic entry's, bytes and what it sniffed as: its upright picture, an SVG's declared size, whether a JPEG is already upright) |
| `rotate` | `rotate_jpeg`, `flip_jpeg`: lossless rotation and mirroring by rewriting the EXIF orientation segment |
| `edit` | `edited`: an `Edit` applied to a picture file: a JPEG through its orientation tag alone, PNG, WebP, TIFF and BMP decoded, moved and written again with their metadata; animations and the formats with no lossless writer are refused. An `Edit::Adjust` that only turns or mirrors is those lossless edits one after the other; one that cuts or resizes decodes the picture, cuts, mirrors, turns and scales it, and encodes it again in its own format (JPEG at 92) with the colour profile and EXIF carried across, the orientation entry made upright (the turn is in the pixels now), and a place only if the file had one |

**Alpha** is straight (not premultiplied) everywhere in this crate; `Rgba8::premultiplied` is the
conversion a GPU compositor needs, and `PremultipliedRgba8` is a distinct type so the two cannot be
mixed. **Orientation** is applied in the decoder: pixels come back upright and nothing downstream
reads the EXIF tag. Encoding takes upright pixels, so a carried EXIF block has its orientation
reset to upright. A JPEG rotated "in place" is not decoded at all: `rotate_jpeg` rewrites one APP1
segment and copies every other byte.

The `avif` feature adds AVIF decoding through the `image` crate and the dav1d C library (BSD-2,
linked dynamically, found with pkg-config). It is off by default, so the default build needs no C
toolchain pieces; without it an AVIF file is `ImageError::NotCompiledIn`. AVIF encoding is `ravif`
(pure Rust, and with `rav1e` the largest tree in the crate), built only with the `encode` feature: that
feature gates every way pictures go out (the `encode` functions, `edited` and the exports) and the
metadata carried across a re-encode. A caller that only looks at pictures, as `anyview-peek` does,
links none of it.

## 2d. Modules inside `anyview-text`

Same rules as section 2. Blocking and effect-free except `bytes::FileBytes`, which reads ranges of
one file.

| Module | Holds |
| --- | --- |
| `error` | `TextError` |
| `bytes` | `ByteSource` (read a range), `FileBytes`, `HeldBytes` |
| `encoding` | `TextCodec`, `LegacyEncoding`, `detect` (byte-order mark, UTF-8 validity, else the encoding `chardetng` guesses from the first `DETECT_BYTES`, Windows-1252 when nothing else fits), `Coverage`, `Detected` |
| `lines` | `TextLines`, `LineCount`: a sparse line index (every 64th line) so any window of lines is read and decoded without the rest; a line past `MAX_LINE_BYTES` (1 MiB) comes back cut there and ending in `LINE_CUT` (an ellipsis) |
| `find` | `Needle` (a phrase, never empty; it ignores case and finds parts of words until `with_options` gives it a `FindOptions`: `CaseMatch::Exact` compares characters as they are, `WordMatch::Whole` rejects a hit that runs into a letter, digit or underscore beside it, but only on a side where the hit itself ends in a word character), `FindHit` (a line and the bytes of it a phrase covers), `ByteOffset`, `MAX_HITS`; `TextLines::find` reads the file once, in batches |
| `code` | `Highlighter`, `SyntaxId`, `CodeLines` (windowed highlighting with saved parser states), `TokenClass`, `TokenSpan`, `TokenLine`, `tokens_html`; `class` is the one table from syntect scopes to classes, `state` and `html` are private |
| `markdown` | `render`, `Rendered`, `RenderEnv`, `LocalFiles`, `NoFiles`, `DiskFiles`, `Heading`, `HeadingLevel`, `Anchor`; `events` (the safety pass), `images`, `links` and `outline` are private |
| `table` | `Table`, `HeaderMode`, `RowCount`, `RowIndex`, `ColumnCount`, `Separator` (comma, tab, semicolon or pipe, chosen by the rows), `CharWidth` and the read cap (`TABLE_BYTES`); `Workbook` and `Sheet` (calamine: XLSX, ODS, XLS, one `Table` per sheet, held in memory and capped by `SHEET_ROWS` and `WORKBOOK_CELLS`; XLSX and XLSB are streamed cell by cell, so a sheet that claims a grid it does not hold costs the cells it has; `open_start` reads the first sheet's start for a peek). A delimited file is not held: `Table::read` makes one pass that follows the quotes (a record is not a line, a quoted cell may hold line breaks) and keeps the offset of every 64th record, the record count and the widest row, as `lines` does for lines; `rows`, `cell` and `column` then parse a window of 64 records from its offset, and the last four windows are kept. `column` yields one column's cells window by window, so a sort keeps only its keys. `header` (the guess) and `indexed` (the record index and the windows) are private |
| `tree` | `Tree` (`read`, `children`, and `visible` / `visible_count`, the document flattened under an `OpenNodes` set and cut to a window), `TreeRow`, `VisibleRow`, `Openness`, `RowLabel`, `NodeKind`, `ChildCount`; `TreePath` and `OpenNodes` live in `anyview-core`. A tree is never parsed whole: one streaming scan checks the document is well formed (`grammar`) and indexes the children of its top level (`level`: the offset of every 64th child, sooner when children are large, as `lines` does), a container is indexed when it is first shown or opened, and a node's rows are read from the file when asked for, so a document of any size costs its index and the rows on screen and a number reads as written. A file longer than the limit given to `read` shows its start (`Coverage::Prefix`), and a peek of a JSON document over its budget lists the top-level keys that fit. `cursor` (bytes read in chunks) and `rows` are private |
| `edit` | the editor's model: `Buffer` (a piece table over the file's bytes with undo and redo: a run of typing, of Backspaces or of Deletes is one step, cut where the kind of character changes and at a line break, and a paste, a cut or a replaced selection is a step of its own; `Revision` stamps the text so "unsaved" is a comparison with the saved one), `Session` (a buffer with a caret or selection, the IME's preedit, and the commands a key, a click or the clipboard means; `Motion`, `Selection`, `Preedit`; `find` reads the edited text), `EditText` (a file read whole for editing, or the `EditRefusal` that stops it: not UTF-8, over `EDIT_BYTES` (8 MiB), unreadable); `motion` (grapheme and word boundaries, `unicode-segmentation`) is private. Line endings and a UTF-8 byte-order mark stay in the text as the file had them, so `Session::file_bytes` writes back what was read plus the edits. The data views edit without a buffer: `TableEdits` (in `table`) holds a table's changed cells, added rows and rows taken away as a sparse overlay of the file's rows, and `Table::write_edited` copies the file's own bytes around them (a changed cell is written quoted as it was, an added row in the file's line ending, so a diff shows only what changed); `TreeSession` (in `tree`) holds a JSON document as its bytes and edits it by splicing the spans the tree keeps (a value, a key, a node with its comma), so the indentation stays the file's; both keep their history in `edit`'s `Log`, whose `EditStamp` makes "unsaved" a comparison |
| `peek` | `PlainPeek`, `CodePeek`, `MarkdownPeek`, `TablePeek`, `TreePeek` and their `*Peeked` types, `Tally`, `PEEK_LINES` |
| `export` | `plan_export` and `plan_print` (a text choice, or a printout, as `ExportJob`s: pure) and `printable_html` (a Markdown, code or plain-text file as the whole page `ui_blitz::pdf` prints: Markdown rendered with its local images inlined, code highlighted, text as it is; `print.css` is its stylesheet, with fixed colours since paper is white) |
| `escape` | HTML escaping, the one place it is written (private) |

Token classes are words (`keyword`, `string`, `comment`, …), never colours: the stylesheet maps each
`tok-<class>` to a design-system colour token. Markdown never passes raw HTML through (it is shown
as text), keeps only web, mail and relative link targets, and writes local images as `data:` URLs
read through `LocalFiles`, because the toolkit's sealed frames load nothing else.

## 2e. Modules inside `anyview-platform`

Same rules as section 2: private modules, each public item re-exported once at the crate root; the
implementations are reached through `portable`, `linux` and `testing`. A second platform adds `macos/` or
`windows/` beside `linux/` and selects it in `lib.rs`; no other crate changes. None has been needed yet: macOS and
Windows are served by `portable` (its opener and reveal commands, the `service-locator` socket or named pipe), and the
few places that differ by platform are `cfg`s at the edge: `uri` (a Windows path is `/C:/..`), the thumbnail
cache's private modes, and `plugin/runner_absent.rs` (`plugin-host`'s runner is Unix's, so on Windows every plugin
request answers that it cannot be started). Off Linux, `anyview-media`'s `session/absent.rs` has the player's types and no
player (mpv-wgpu's host is a memfd ring and a seqpacket socket), and `anyview-store-writer`'s `sys/` is the one place
that names `rustix` and `std::os::unix`, with a standard-library half for Windows.

**Two halves, one feature.** The owner's rule (the toolkit's design/36) is that everything but the desktop itself is
cross-platform and the desktop's services are additive extras. So `portable` is built everywhere and calls no
desktop service, and `desktop` (public path `anyview_platform::linux`, kept for the shell) is the Linux desktop's services (D-Bus, the portals, MPRIS),
built only with the feature `desktop` on Linux. `desktop` is opt-in
(the default build is the traits, the portable stand-ins and the `testing` fakes; Cargo has no per-target default
features, so the code behind it is also gated on `target_os = "linux"`); the crate's `zbus`, `memfd` and `futures-util` are optional
dependencies of that feature. The binary forwards it (`anyview/desktop`, on in its defaults), and `--no-default-features` is the
portable build. `anyview-platform` is declared in the workspace with `default-features = false`, so only the
binary's feature decides it; the shell takes the crate by path and asks for `desktop`. Without the feature each
desktop ability is a trait the host still holds, answered by a portable stand-in:

| Ability | With `desktop` (Linux) | Without it |
| --- | --- | --- |
| Single instance | `DbusInstance`: the name `org.bardo.Anyview1`, with bus activation (the `.service` file starts the viewer for a call) | `SingleInstance`: the per-user socket |
| Link | `SystemOpen` (`xdg-open`; `linux::XdgOpen` is the same type) | `SystemOpen` (`xdg-open`, `open`, `explorer`) |
| Show in Folder | `FileManagerReveal` (`FileManager1.ShowItems`, the file selected) | `SystemReveal` (`open -R`, `explorer /select,`, else the folder through `xdg-open`) |
| Share | `MailShare` (`xdg-email`) | `NoShare`: no targets |
| Print | `PortalPrinter` | `NoPrinter`: `PrintOutcome::NoDialog` |
| Open... | `PortalPicker` | `NoPicker`: `PickOutcome::NoDialog` (no portable dialog yet; a later lane) |
| Now playing | `MprisSession` | none: `NowPlaying::Absent` |
| Thumbnails, window stacking | `FreedesktopThumbnails` and `NoStacking`, re-exported from `linux` | the same, from `portable` |

**What a file offers, declared once.** The commands of a file are the intersection of four tables, and the
palette, the context menu, the capsule and the keys all read the result (`views/session/commands.rs` `commands`, then
`context::entries`, `offered_slots` and `ViewerParams::files`): the kind's actions (`anyview_core::actions_for`,
which the launcher shares), what the showing stage can do to its file (`Stage::abilities` in
`stage/abilities.rs`: the edits it carries out and the export it writes), what the file allows (a save in place, an
edit that can be made, a player) and what the platform has (`PlatformAbilities`). `session::offered` is the one
match over `FileAction`, so an action added to the vocabulary has to say where it applies. The stage's own
commands are the ones its dispatch answers (`Stage::input_for`). The context menu only orders and titles; the
capsule's file buttons are dropped when the file action is not listed. The table tests in `views/session/tests.rs` hold
kind by command for the palette and the menu.

**What the platform can do, and who hides what it cannot.** `Picker`, `Printer` and `Reveal`
have `present()` (true unless the implementation only answers "not available": `NoPicker`, `NoPrinter`), and `Share` has its `targets()`. `host::Hosting::abilities()` reads them into
`anyview_ui::PlatformAbilities` (a set of `DesktopService::{FileChooser, PrintDialog, Sharing,
FileManager}`; `ALL` is the default), which the window's `Wiring` gives its `Seams` (`with_platform`). The views read it, never the operating
system: `views/session/offers.rs` `offered` filters the palette's commands (so the context menu and the file-action keys,
which derive from them, follow), `keys::Regions::platform` unbinds ⌘O, `StageCx::platform` gates the Show in Folder
button of the card and picture screens, `Offer::of` those of the failure screen, and the
welcome window drops Open.... The Install... of a missing tool is the host's: `HelperHost::installing_where` is
the toolkit's `Helpers` capability from `ui-desktop`, probed once in `program::start` (`ui-desktop/dbus` is on with
`desktop`; without it every capability is absent). `ui-desktop` describes the toolkit's own services, so it is not
consulted for the portals above.

Single instance without the bus (`portable::SingleInstance`, on `service-locator`): the first launch takes the
advisory lock and listens on `$XDG_RUNTIME_DIR/anyview/agent.sock` (macOS: under `$TMPDIR`; Windows: a named
pipe); a later launch finds the lock held, connects, writes one line of JSON (`{"op":"open","files":[..]}`,
`peek`, `play`, `handoff` with the same fields as the bus method) and reads one line back (`{"ok":true}` or
`{"ok":false,"why":..}`), then leaves. The viewer parses everything it receives and refuses what the bus
service refuses (a relative path, a place that is not a `Resume`); a line is cut off at 16 MiB. A killed viewer
leaves nothing to clean: the kernel drops the lock, and the next launch removes the stale socket under it.
Nothing starts the viewer when none runs, which the bus does; the launch that finds nobody home is the
viewer. Linux with `desktop` keeps the bus because activation (a launcher's call starts the viewer) and
`forward_over` (the launcher's own connection) are the bus's, and `service-locator` starts nothing by itself. Nothing reads
`std::env`, `dirs` or a bus address outside `env`: the binary builds an `Env` (`Env::from_process`, then `with_dirs`, `with_session`, `with_spawn`, `with_audio_output`, `with_tool_path`, `with_window_screen`; `PATH`, `ANYVIEW_AUDIO_OUTPUT` and `ANYVIEW_WINDOW_SCREEN` are read there and nowhere else; `Env` is `#[non_exhaustive]`),
a test builds its own (`Env::isolated`, which names no bus and refuses to start programs). Async
methods are driven by the caller's runtime and never spawn; blocking ones (thumbnails)
run on the caller's worker.

| Module | Holds |
| --- | --- |
| `error` | `PlatformError` (`NoBus`, `Bus`, `Io`, `Thumbnail`, `Spawn`, `Exec`, and the `Plugin*` family: `PluginSilent`, `PluginCrashed`, `PluginProtocol`, `PluginVersion`, `PluginLacks`, `PluginFailed`, `PluginCancelled`), `IoOp` |
| `env` | `Env` (`dirs`, `session`, `spawn`, `audio_output`: `ANYVIEW_AUDIO_OUTPUT`, as written), `Dirs`, `BusRoute` (`Usual`, `Address`, `Absent`) |
| `spawn` | `Argv`, the `Spawn` trait, `ProcessSpawn`, `RefuseSpawn` |
| `uri` | `file_uri`: the escaped `file://` URI the thumbnail spec hashes and the file manager takes |
| `instance` | `Instance`, `Request` (`Open`, `Peek`, `Play`, `Handoff`), `Handoff`, `Claim`, `Primary` (std channel: `next` blocks, `next_within(Duration)` gives up; an async program reads it on a thread of its own, as `program::relay` does) |
| `handoff` (private) | a `Handoff` as the fields both wires carry (`Wire`): encoded and parsed once, for the bus and the socket |
| `media` | `MediaSession`, `MediaState`, `MediaControl`, `PlaybackStatus`, `Ability`, `SeekDirection`, `TrackSerial` |
| `thumbnail` | `ThumbnailCache`, `ThumbSize`, `ThumbPixels` |
| `printer` | `Printer`, `PrintOutcome` (`Printed`, `Cancelled`, `NoDialog`), `JobTitle` |
| `share` | `Share`, `ShareTarget` |
| `reveal` | `Reveal` |
| `picker` | `Picker`, `PickOutcome` (`Chosen`, `Cancelled`, `NoDialog`): the desktop's file dialog |
| `link` | `OpenLink`: a web or mail address handed to the desktop's handler |
| `plugin` | `discover` and `discover_in` (the same with a folder in place of the person's data directory) (`Discovery`, `Rejected`), `PluginRunner` (`probe`, `thumbnail`, `decode`, `export`, and the routing seam `peek_facts`), `Timeouts` (`plugin-host`'s), `PluginFacts`; the `Wire` that tells `plugin-host` the viewer's messages is private |
| `stacking` | `WindowStacking`, `Stacking`, `StackingOutcome` |
| `portable` | built everywhere, no desktop service: `SingleInstance` (`new`, `under(dir)` for tests; the `frame` module is its line of JSON), `SystemOpen`, `SystemReveal`, `FreedesktopThumbnails`, `NoStacking`, and the absent abilities `NoApps`, `NoShare`, `NoPrinter`, `NoPicker` |
| `desktop` (feature `desktop`, Linux; the toolkit's design/36's module name), public as `linux` | one implementation per trait: `DbusInstance` (and `forward_over`, the call a launcher makes on its own bus connection; it also serves the intents router's `IntentProvider1`, `intents`, section 2n), `MprisSession`, `DesktopApps`, `PortalPrinter`, `PortalPicker` (the FileChooser portal), `MailShare`, `FileManagerReveal`; `FreedesktopThumbnails`, `NoStacking` and `XdgOpen` (an alias of `SystemOpen`) re-exported from `portable` under their old names; `portal` (private) is what every portal call shares: the request path, the `Response` code and the answer stream |
| `testing` (feature `testing`) | `FakeInstance`, `FakeMediaSession` (and `FakeMediaHandle`, its clonable test end, for when the session is given away), `FakeApps`, `FakeThumbnails`, `FakePrinter`, `FakePicker`, `FakeLinks`, `FakeShare`, `FakeReveal`, `FakeStacking`, `RecordingSpawn`; clones share their record. `PrivateBus` (a `dbus-daemon` with a configuration of its own) and `MprisClient` (the control center's end of the player) are the bus tests' rigs, and exist only with `desktop` |

The trait shapes (a trait whose method awaits returns `impl Future + Send`, so a consumer is
generic over it rather than holding a `dyn`):

| Trait | Methods |
| --- | --- |
| `Instance` | `claim(&Request) -> Result<Claim>`: own `org.bardo.Anyview1` (`Claim::Primary`, whose `Primary::next` yields what later launches forwarded) or forward the request to the owner (`Claim::Forwarded`) |
| `MediaSession` | `publish(&MediaState) -> Result<()>`; `next_control() -> Option<MediaControl>` |
| `ThumbnailCache` | `lookup(&FilePath, &FileStamp, ThumbSize) -> Result<Option<ThumbPixels>>`; `store(.., &ThumbPixels) -> Result<()>` |
| `Printer` | `print(&[u8], &JobTitle) -> Result<PrintOutcome>` |
| `Share` | `targets() -> Vec<ShareTarget>`; `share(&FilePath, ShareTarget) -> Result<()>` |
| `Reveal` | `reveal(&FilePath) -> Result<()>` |
| `WindowStacking` | `request(Stacking) -> StackingOutcome` |

On the bus: `org.bardo.Anyview1` at `/org/bardo/Anyview1` has `Open(as)`, `Peek(s)`, `Play(s)` and
`Handoff(s file, s resume, t results, as entries)` over absolute paths (a relative one is an
`InvalidArgs` error). A handoff is a file the launcher's pane was showing: `resume` is the JSON a
`Resume` is stored as (`Resume::Nothing` when the pane held no place of its own, which leaves the
viewer to continue where the person last left the file), `entries` the paths of the search's
results in the order shown with `file` among them, and `results` the id of that search
(`SequenceOrigin::Results`), so ← and → walk the results; no entries means no list. A file that is
not among its entries, or a place that is not a `Resume`, is an `InvalidArgs` error. The launcher
calls it with `forward_over(&connection, &Request::Handoff(..))` on its own connection, so the
wire is written once, here. `dist/org.bardo.Anyview1.service` is the activation file that starts
`anyview` when a call arrives while none runs. The player is
`org.mpris.MediaPlayer2.anyview` at `/org/mpris/MediaPlayer2`; its track id is
`/org/bardo/Anyview1/Track/<TrackSerial>`. Thumbnails live at
`<cache>/thumbnails/{normal,large,x-large}/<md5 of the file URI>.png` with `Thumb::URI`,
`Thumb::MTime` and `Thumb::Size` text chunks. The tests of the bus implementations run against a
`dbus-daemon` the test starts with its own configuration (no service directories) and skip with a
message when the program is not installed.

`anyview-platform` depends on `service-locator`, `tokio` (channels, `spawn_blocking` and a timeout), `md-5`, `png`,
`percent-encoding`, `serde_json`, `dirs`, and, behind `desktop` on Linux, `zbus` (its `tokio` feature, so
the binary's runtime drives it), `memfd` and `futures-util`; also the toolkit's `ui-extensions` (the Extension folder scan and the off list) and `ui-settings` without its D-Bus client (reading `bardo/extensions.toml`), `plugin-host` with its `host` feature (reading the manifests and running the plugins: `poll` on the plugin's pipe, so it is read with a deadline and no thread, and the process group it is killed with), `thiserror`, `anyview-core`, `anyview-plugin`, `anyview-plugin-protocol` and `ui-core`.
## 2f. Modules inside `anyview-peek`

Same rules as section 2: private modules, each public item re-exported once at the crate root. The peeks
are blocking and run on the caller's worker (`worker` is that worker, for a host that has none); only
`pane` draws. Its `pane` feature (off by default; the viewer asks for it) is everything that draws or rasterises, `ds`, `dioxus` and
`ui-blitz`; without it the crate links none of them, and a PDF is peeked as facts only.

Every peek reads an `anyview_core::Input`: a path (made by `anyview_fs::OnDisk::on_disk` on a
`FilePath` or a `Source`, since `anyview-core` does no I/O and opens nothing) or any bytes a host injects
(`Input::from((name, bytes))`, or its own `ReadAt`). A back end reads it through `ReadAt` or
`Input::reader`; only two things need a real path, and each refuses cleanly when the input has none:
the folder peek (a directory has no bytes) and a thumbnail read from the desktop's cache (the host's
`StillSource`). A PDF takes the page cache when it has a path and `pdf_thumb_bytes` when it has not.

The front door is `look(src, &Peeking) -> AnyPeeked`: it probes the file and peeks at it. `Peeking` is
`#[non_exhaustive]` with `Default` (the launcher pane's settings, `Peeking::pane()`) and `with_*` builders for
the budget, the box a PDF page is fitted into (`fit`, a `PixelSize`) and the host's `StillSource`. `probe` and
`peek` stay for a caller that holds a `Probed` between the two (the viewer's window probes on one job and
peeks on another).

| Module | Holds |
| --- | --- |
| `error` | `PeekError` |
| `registry` | `KindVisitor`, `visit`: the one exhaustive match over `FormatKind` in the light tier |
| `body` | `Body` (the type-erased result), `Light` (a `Peek` whose result and error convert into `Body` and `PeekError`) |
| `probe` | `Probed`, `probe`: what a file is, from its first 4 KiB and, for a zip, its entries (`anyview_archive::zip_entries`); a zip that cannot be listed is a plain archive. It takes a path or any `Input`, as `peek` does |
| `any` | `AnyPeeked` (with `still()`, the picture a card shows) and `peek`: runs the registry's visitor, adds the size and the date, and turns a failure into `Body::Unavailable`; a video that shows only its facts takes the host's still |
| `looking` | `look`, `Peeking`: probe, then peek, as the settings say; one front door for the launcher's pane, the viewer's cards and a host's worker |
| `unavailable` | `Unavailable` (`Missing`, `Unreadable`, `TooBig { len, allowed }`, `Damaged(reason)`, with `label()` for the words): why a card has no peek |
| `frames` | `StillSource`, `NoStills`: the seam through which the host lends a small picture of a file the peek does not decode, a video's cached thumbnail in the launcher and a picture's first frame in the viewer (the peek names no platform crate, so the host reads the cache) |
| `media` | `VideoPeek`, `AudioPeek`, `MediaLook`; with the `media` feature, private `recording` (`Recording`, the header as plain values, and its rows), `audio` (symphonia: MP3, AAC and ALAC in M4A, FLAC, Ogg Vorbis and Opus, WAV, AIFF; tags, track number and the front cover), `mp4` (mp4parse over the `ftyp` and `moov` boxes alone, found by seeking over the rest: MP4, M4V, MOV), `matroska` (matroska-demuxer: MKV, WebM) and `peek` (which parser a container goes to, the cover reduced to the budget); AVI, WMV, FLV, MPEG-TS, MPEG and Ogg video go to no parser; without the feature, `absent` (`FactsPeek`) |
| `described` | `FactsPeek<K>` and one marker per kind with no back end yet (`OtherPeek`; `VideoPeek` and `AudioPeek` only without `media`): what sniffing established, nothing pretended |
| `office` | `OfficePeek`, `OfficeLooked`: the package's facts and its own picture (a document's thumbnail) as `Body::Picture` |
| `book` | `BookPeek`, `BookLook`: an EPUB's title, author, publisher, language and chapters, or a comic's page count, over the cover (the package's cover image, else its first image; a comic's first page), reduced to the budget; a book that cannot be opened still shows its type |
| `folder` | `FolderPeek`, `FolderSummary`: one level, item count, size and kinds |
| `natural` | `natural_size`: the size a picture or a video shows at, from the first bytes of the file (a picture's header through `anyview-image`, a movie's `moov` or Matroska header up to 8 MiB); any other kind, a path that is not a regular file and a header that does not say give `None` |
| `pdf` | `PdfPeek`, `PdfPeeked`, `PageLook`, `PageTrouble` (a page drawn, blank or failed, in no component's types): the first page, through `ui-blitz`'s thumbnail cache for a file and `pdf_thumb_bytes` for bytes handed in; facts only without the `pane` feature |
| `worker` | `PeekWorker` (`spawn`, or `looking` for `look` itself), `WorkerConfig` (`#[non_exhaustive]`, with `with_*` builders): the one thread that looks at the latest file asked for (`ask(input, reply)`), a thread per peek with an 8 MiB stack, the 4 s overrun and the cap on abandoned peeks; it takes no async runtime |
| `when` | `modified_text`: a modification time as the Info panel words it, in the person's zone |
| `card` | `Card`, `Part`, `Parts` (which of the media, the name and the facts it draws; all by default), `STYLE`; `page` (a `PageLook` to and from the toolkit's `PdfPage`, the only place the two meet), `picture` (a `TextureLayer`), `lines` (plain and highlighted), `grid` (a table, a tree's top level and an archive's first entries, all as the toolkit's `Table`), `specimen` (a font's sample lines, each an inline SVG of the face's outlines) and `frame` (Markdown in a sealed frame) are private, and `card.css` is its stylesheet |

`peek(src, sniffed, budget)` never fails: a peek that cannot be made returns a `Body::Unavailable` with the
reason and the facts the file can still give. The pane draws a `Body` over the file's name and a `FactList`
of its facts; the actions under it are the host's.

## 2g. Modules inside `anyview-pdf`

Same rules as section 2. Blocking and effect-free except the jobs of `job`, which the binary's pool
runs; the crate spawns nothing, reads no file but the one it is asked to open, and draws only to
CPU memory.

| Module | Holds |
| --- | --- |
| `error` | `PdfError` |
| `halt` | where a `Stop` meets pdfrum: its flag is the one pdfrum polls, its deadline is pdfrum's budget on it (private) |
| `document` | `PdfDocument` (open, `Send + Sync`, shared in an `Arc`), `DocId` |
| `geometry` | `MilliPoints`, `PageSize`, `PageRect` (a rectangle as thousandths of the displayed page) and `displayed`, the one place page space becomes displayed space (crop box and `/Rotate`) |
| `layout` | `PageLayout`, `PagePlace`: pages stacked at one scale, a height to a page and back |
| `tile` | the pure scheduler: `ZoomBucket` (four steps to the doubling), `TileKey` (page, bucket, column, row), `schedule`, `Schedule`, `TileBatch`, `ViewWindow`; `key` and `zoom` hold the tile arithmetic |
| `render` | `PdfWorker` (pdfrum's caches, the last prepared page and the text of the pages searched, bound to one document), `Raster` (premultiplied RGBA8), `Tile`, `End`, and the two draws (private fns) |
| `search` | `SearchQuery` (the text and its `FindOptions`), `Hit` (a page, its rectangles and the `Snippet` of words around it), `Hits`, `search_page`, `search_document`; `texts` (`PageTexts`: the search text of the pages a worker has searched, kept by document and page under a budget of 4 Mi characters and let go oldest first, so a repeat search extracts only the pages that hit) and `snippet` (the clip of one line around a match). A phrase that begins at the end of a page and ends on the next is a hit of the page it begins on, found by matching the ends of two neighbouring pages joined by a line break; its rectangles mark the part on its own page |
| `outline` | `OutlineEntry`, `Disclosure`, `outline`; `PdfLink`, `LinkTarget`, `page_links` |
| `forms` | `form_widgets` (where each field of a document's form is drawn, page by page in the order the document lists the widgets; read from the form's own data, matched to each page's widget annotations) |
| `markup` | `write_markup` (the fields filled, by the facade's incremental form write, then the marks as annotations appended by `pdfrum-edit`, so the original stays byte for byte at the front), `page_words` (the boxes of a page's words, for selecting text), `existing_marks` (the annotations a file already holds that a mark can stand for, each with its reference; the document is then `hiding` them from its tile renders through pdfrum's `hidden_annotations`, because the window draws them, and a held mark that moved is translated in place with `move_annotation`, one recoloured or reworded has that key set with `modify_annotation` (every other key and the file's own appearance kept), one deleted goes with `delete_annotation`, the rest untouched), and the inverse of `displayed` that puts a point of the displayed page back in user space |
| `edit` | `PageOp`, `page_op` (a core `Edit` to a page edit), `apply` (edits to the bytes of a new file: the chain is folded into one page order, a deletion set and a turn per page, and written once) |
| `export` | `plan_export` (a PDF choice as `ExportJob`s: one for a PDF or a text file, one for each page of page images), `selected`, `write_pages`, `write_text` |
| `pictures` | `PagePicture` (a JPEG kept as it is, upright pixels, or an SVG drawn as vector paths) and `pdf_of_pictures`: one page for each, the size of its picture and at most an A4 sheet's long side |
| `bind` | `Bookmark`, `bind`: PDFs joined in order into one, with an outline whose lines go to the first page of a part, or to the first page that shows their words (how the viewer binds a book) |
| `info` | `PdfDocument::info` and `PdfInfo`: the Info dictionary (or the XMP packet when it lacks a title, author, subject or keywords), the version, the page size named (`A4`, `Letter`, `210 × 297 mm`, `Varies`), pages, protection and what an encrypted file takes away, tagging, attachments and signatures; `PdfInfo::facts` are the Document section's rows. PDF dates are parsed in `date`, XMP read with `roxmltree` in `xmp` |
| `job` | `PdfBackend` (implements `Backend`), `PdfJob`, `PdfDone` |

A view asks `schedule` for the tiles it needs (the visible ones nearest the middle first, then a margin
all round), takes `Schedule::batches` as jobs (one per page; the worker keeps the page it read, so the next batch of that page at that zoom does not read it again),
and runs each with `PdfBackend::run`. Tiles are drawn at a zoom *bucket*, the lowest step of the ladder
that is at least the shown scale, so a pinch redraws at a few scales, not every frame; a tile is the
same pixels as that region of a whole-page render at the bucket's scale. Every `PdfDone` carries the
`Ticket` of its job, and the receiver drops one that is not the latest. A `Stop` ends a job: its flag is
the one pdfrum polls, so a raise ends a draw between the drawn objects of a tile (`End::Stopped`), and
a deadline is pdfrum's budget on the same flag. A stopped job keeps what it finished.

Pixels are premultiplied RGBA8, the form `TextureLayer` uploads; `Raster::straight_rgba` is the form an
encoder takes. A page is drawn on white. Hits, links and outline entries carry pages, never object
numbers, and rectangles are fractions of the displayed page, so they need no zoom.

## 2h. Modules inside `anyview-runtime` and `anyview` (the program)

`anyview-runtime` holds the threads: the pool, the runner and the actors (section 5b). It names no back end: it
is generic over `anyview_core::work::Backend` and over an actor body. The binary starts the pool and
re-exports the crate as `anyview::runtime` (`pub use anyview_runtime as runtime`); the one library that starts a
thread, `anyview-media-host`, does so for a player through `Actor`. `main.rs` is the program.

| Module | Holds |
| --- | --- |
| `error` | `RuntimeError` (`Spawn`, `ActorEnded`) |
| `mailbox` | `UiWaker`, `Mailbox` (the UI thread's end, `drain`), `Outbox` (cloned to every posting thread; one wake per drain) |
| `pool` | `Pool`, `PoolSize`, `Lane` (`Visible`, `Preload`); the per-worker scratch map and the queues are private |
| `runner` | `Runner<B, T>`, `JobHandle`, `JobOutcome` (`Done`, `Skipped`, `Panicked`), `JobPanic` |
| `actor` | `Actor`, `ActorBody`, `ActorWake`, `Flow` |

The program is the rest of the library. `main.rs` reads the process's arguments, working directory and
environment once and calls `program::run`; nothing below it reads `std::env`.

| Module | Holds |
| --- | --- |
| `cli` | `parse`, `Invocation` (`Help`, or a `Launch` of the platform's `Request`), `CliError`, `USAGE`: the arguments as the request a launch makes |
| `program` | `run`; `claim_role` and `Role` (`Forwarded`, `Primary`, `Alone`: single instance over the `Instance` trait); `listen` and `Doorway` (the thread that holds the `Primary`; `close` at the end of the loop returns what came in too late), `hand_on` (starts another viewer for it), `relay`, `open_each`, `open_windows`, `wants_of`, `Want` and `Arrival` (what the viewer's name receives: each file, or a handoff that brings its own results and place, becomes a window through ui-blitz's `AppHandle`, or, for a `Play`, a player with no window); `WARM_FOR` |
| `media` | the program's players: `MediaHub` (the sessions, the desktop's one now-playing entry and the controls that come back, the sessions with no window), `PlayerHost` (the `MediaHost` a window is lent: a player on a thread of its own per window), `NowPlaying` (MPRIS, or absent without a bus), `MediaPlugins` (the registry and the runner: `player`, `reading`, `writer`, `offer`; section 2i), `Exports`, `ExportHandle`, `ExportEnd`, `PluginExport` (the pool's runner for transcodes through the FFmpeg plugin, with progress and stop). Private: `actor` (the `ActorBody` over a `Box<dyn MediaDriver>`), `engine` (which player a recording gets, `choose`, and what each is built from), `guard` (`Guarded`: a panic in a player becomes it failing), `line` (what a window holds of a player), `map` (the player's events and commands to the machine's, both ways), `snapshot` (the entry's state from the events, and how often a moving position is published), `orders` (what each desktop control means to a player), `sink` (the window's texture as the player's picture) |
| `seam` | `Workforce`: the `Pool`, the `Runner` for the views' `Work` and the `Mailbox` its endings come back through; `NoticeWaker`, `Notice`. The one implementation of `anyview_ui::Workers` |
| `host` | `route` (a `HostRequest` as a `Carry`: the window's own `WindowTask`, the desktop's `Task`, or a `Declined` with its reason; pure), `Shown` (the file a window shows), `Desktop` and the `Hosting` trait (the tasks carried out through the platform's traits), `PlatformDesktop` (the desktop of this build: the Linux services with `desktop`, else the portable stand-ins), `Trash` with `SystemTrash`, `Store` (the one writer of the history, behind a lock, stamping with `anyview_store::Clock`), `PlaceWriter` (carries out the `Remembering` policy of `anyview-machines`: the write on the blocking pool, the wait as a sleeping task, the flush as the program ends), `Watcher` and `WindowWatch` (the one file watcher and each window's end of it), `HostedResume`, `HandedResume` (the place a handoff held, read once for its file before the store's) and `CachedPictures` (the store and the thumbnail cache as the views' `ResumeSource` and `StillSource`), `Outcome`, `Declined` and `feedback` (the words the person is told of each outcome, `notice_of`, and the program's one log line, `log`: every task's end goes through `tell`, which logs it and hands the window its `Notice` through `Edge::notify`, which the window draws as a toast, with Show in Folder when the notice names a file), `StoreLocks` (the store's read-only check as the views' `FileLocks`), `Media` (the hub, the exports and a scratch folder) and its two tasks: play with no window from where the file was left, and write a media export beside the file (a cut or a track on the pool, the frame on screen from the player that shows it); `helpers` (`HelperHost`: the tools the plugins run and a missing one's install, below), `plugin_registry` (`PluginRegistry`: the plugins as they are now, read again when a tool is installed), `path_watch` (`PathWatch`: the folders of the search path, watched so a tool installed in a terminal is noticed), `documents` (the export of an image, a PDF or a text document through `anyview-export` on the blocking pool, and the PDF `Print` hands the printer for any file that prints) |
| `window` | `fit` (where a viewer window's size is decided, below), `Opening` (a file, its sequence (its folder's, or the results a handoff brought) and the place a handoff held), `Factory` and `Seed` (what every window shares, and what makes one window its own), `open_in_window` (a window opened through the `AppHandle` with its `Seed` as props) and `seeded_root` (a root that reads the `Seed` from a context: the harness's) |

**Where a window's size is decided.** `window::fit` is the one place, in two steps. As a window opens, `spec_for`
(from `open_in_window`, with `AppHandle::screen_area()`) asks `window_for(file, screen)`, which reads the file's
natural size with `anyview_peek::natural_size` (a few milliseconds, bounded, nothing decoded) in device pixels and
turns it into logical ones with `ScreenArea::logical_for_pixels` (one image pixel to one device pixel, as Preview
shows a picture: a 1200 by 800 picture is a 600 by 400 window on a 2x output). The pure `fitted(natural, work,
least)` then fits it with the toolkit's `WindowSize::fitting_with(.., Fit::KeepRatio)`: scaled down to 85% of `work`
keeping its ratio, never below `LEAST` (480 by 320, kept as the window's least size too), and `WINDOW` (1000 by
700, held to the cap per axis) for a file with no natural size. `work` is the screen's work area less the top bar
(`TOP_BAR`, a `Reserve` of 32 logical pixels at the top: Wayland reports no panel to a client, so the toolkit's work area
is the whole output), the fixed `DEFAULT_SCREEN` (1920 by 1200) before the event loop runs (the very first
window), or `ANYVIEW_WINDOW_SCREEN=WIDTHxHEIGHT` (for tests). A PDF's page is `NaturalSize::Points`: a point is a
logical pixel on any screen, so it is not divided by the scale.

Every different file sizes the window, as Preview does. When a file's full open has landed, the window tells the host
what to size to as `HostRequest::SizeWindow(SizeBasis)`: `Natural` when the document knows (`StageView::natural`: a
PDF's first page as displayed, at 100%, from pdfrum's crop box and rotation; a picture's decoded size, which a
plugin's HEIC or camera raw only has then), `Header` when it knows none (a recording's picture, a picture whose
plugin is missing), and `Default` when the file failed to load, so that it is sized as any file with no natural
size and not left at the last file's size. The shelf's `sizing` ticket is set by each different file's `Open`
and spent by the first of its landing or failing, so a reload of the same file, and a file the person has left,
send nothing. The window routes it to `WindowTask::Size`, which reads a `Header` with
`anyview_peek::natural_size` on a blocking thread (a video's is a probe of the file; never the UI thread) and drops
the answer if the window has moved to another file by then. `WindowFit::loaded` then calls the toolkit's
`WindowSizer::request_size(fitted)` unless the window is maximized or fullscreen (its size is the desktop's, so
a request would only fight it; `WindowState` has no tiled state, see FINDINGS), or already is that size. The size a
person gave a window does not hold against the next file: Preview and Photos size each document, and so does
this. It fits to `WindowSizer::screen()`, which is exact once the window is mapped (its own output and fractional
scale), so a first window that opened before the screen was known is corrected here. A request nobody answers
expires in the toolkit after 500 ms and is not retried. A test runs the harness's window (`SizerAck`, `WindowScreen`,
`Harness::window_requests`). The mini window is never resized. The mini and welcome windows keep their own constants.

A wheel's detents reach the PDF, picture and text views as `WheelDelivery::Eased` gestures: one
`Gesture::Scroll` per frame whose shares sum to 60 px a detent over at most 200 ms (design/11 §11.3.11). A touchpad's
run reaches the same listener as `Began`, `Changed`, the glide after a fast lift (one `Changed` a frame) and
`Ended` (`ScrollSource::Finger`), all the toolkit's; the views apply `by` as they do a share and clamp at the edges (no
rubber band). Under Control a wheel reaches every listener raw, one 60 px gesture per click, and the PDF view zooms
by it. The PDF view carries the part of a share under a device pixel to the
next frame. Table, tree, the failure and welcome screens and the PDF panel are native overflow or the toolkit's
`VirtualList`, which the window scrolls by design/11 with no code of ours.

A window's `HostRequest`s go from its `Edge` over a channel to a task of its root component, which routes each
and either does it itself (closing the window, the clipboard: only that thread can) or hands the task to
`Hosting::carry_out`, which runs it on the platform runtime and resolves with an `Outcome`. A second launch is
claimed by the first viewer over D-Bus (or, without `desktop`, over the per-user socket); its files become `Opening`s (the folder is listed on the blocking pool),
which a task of the platform runtime turns into `AppHandle::open_window_with` calls on the one event loop (a `Play` has no window: its arrival is a player with none). A window cannot change its own frame, so becoming the small borderless window of a recording (or a window again) is a window made again for the same file, opened with a `Seed` that says its `Presentation`, after the place the old one was at is written (`WindowTask::Reopen`). Every
window is opened that way, the first included: the loop starts with none (`launch_idle`), windows are independent,
and the last one closing leaves the process warm for `WARM_FOR` (`LastWindowClosed::StayFor`).

## 2i. Modules inside `anyview-media`

Same rules as section 2: private modules, each public item re-exported once at the crate root. The crate
links no libmpv and no libav. Playing is the person's own `mpv`, run as a child process with mpv-wgpu's C
plugin loaded into it (`mpv-wgpu-player`'s `subprocess` host, section 2m); the feature `player` is that and
the GPU texture the picture is drawn into. Writing a recording is the FFmpeg plugin's (section 2l): this crate
only plans the work, names the file and says what to ask. The launcher's pane links none of it: it reads
recordings with pure-Rust parsers (section 2f). Nothing here spawns a thread of its own, reads a clock or draws a
pixel: the binary runs the driver on the media thread and the exports on its pool. With no mpv, audio plays in
the crate's built-in player (feature `audio`), which the binary chooses per recording (`media/engine.rs`):
mpv when a plugin has it, else the built-in player when it decodes the file and the machine has a sound
output, else the facts card with the row that names what would play it (`anyview-mpv`, or a sound output).

| Module | Holds |
| --- | --- |
| `error` | `MediaError`, the crate's one error: the player (`Player`, and the typed `PlayerGone`, `PlayerSilent`, `PlayerStart` and `PlayerMissing` of the child process), the built-in player's (`Decode`, `NoDecoder`, `NoSoundOutput`, `SoundOutput`), `Export`, `WriterMissing`, `Stopped`, `NotMedia` |
| `command` | `MediaCommand` (what the viewer tells the player), `Pace`, `Direction`, `PictureSlot`, `ShotContent` |
| `event` | `MediaEvent` (what the player says, including `Length`, the length a recording gives after it is loaded), `EndReason` |
| `session` (feature `player`) | the typestate: `Session<Idle>` (made on a device and queue and an `MpvHost`, given a file with `open`), `Session<Opening>` (`poll` says whether it opened or gave up: `Opened`), `Session<Loaded>` (the only one that has `tracks`, `chapters`, `seek`, `set_volume`, `set_speed`, `select_track`, `cycle_track`, `step_chapter`, `frame_step`, `screenshot_to_file`), `MpvHost` (the `mpv` and the C plugin, from a `play` entry of a plugin manifest), `Report`, `Frame`, `AudioDriver`, `Refused`. Moving between the states consumes the session. `convert` is where the player's words become the viewer's (private) |
| `driver` (feature `player`) | `Driver` (one session and the state around it: instructions that arrive before the file opens wait and run in order when it does, a position at most ten times a second and held back while a seek is in flight, the length said once it is known, the end of a file mpv holds open reported as `Ended`), `FrameSink` (where the picture goes: a new texture, a new frame, none) |
| `playing` | `MediaDriver`, the trait the media thread's actor holds a player behind (`command` and `woken`; two implementations, mpv's `Driver` and `BuiltinDriver`, and the actor's `Guarded` wraps either), `Handled`, `Continuation` |
| `builtin` (feature `audio`) | `BuiltinDriver` (the built-in player as a `MediaDriver`: opens the file, decodes ahead of the card, says `Loaded`, the position ten times a second, `SeekDone` and the end, and holds what is sent before it is loaded), `playable` (whether a file decodes: its codec has a decoder and its first buffer decodes; a picture or Opus does not), `SoundOutput` (the seam the card is behind: `negotiate`, `start`, `pause`, `resume`) with `CardOutput` (cpal's default device), `SilentOutput` (a clock thread that plays nothing, for `ANYVIEW_AUDIO_OUTPUT=null`) and `card_present`, `Pipe` (the queue between decoder and card, whose drained frames are the clock) with `Gate`, `StreamFormat`. Private: `source` (symphonia: probe, decode, accurate seek, with a replay from the start for a container that cannot seek), `convert` (channel mixing and a streaming linear resampler to the card's format) |
| `device` (feature `player`) | `headless_device`: the device a session with no window plays on |
| `export` | `plan_export` (a choice as `ExportJob`s: pure), `ask_of` (what a job asks of the plugin: its target, range and bitrate), `target_of` and `offered_kinds` (which target writes a kind, and which kinds fit a file's kind), `output_path` with `NameHints` (a free name beside the source), `ExportRequest`, `ExportProgress`, `ExportReport`, `ProgressSink`; `ask`, `naming`, `plan` and `request` are private |

The session is `Send` and not `Sync`, and its `poll` is called by whoever owns it: the media thread, which
is not the thread that presents (FINDINGS, "`Player::poll` works from a thread that does not present").
**What the child process changes.** Every call that reaches mpv is a round trip over a socket; the reads of
tracks, chapters, the position and the length are caches that mpv's events keep. mpv reports the length
and the chapters a moment after it says the file is loaded, so `Loaded` may carry no length and the driver
says `Length` when it arrives (the stage keeps it), a chapter instruction waits for the chapter list, and the
end of a held file is looked for once a poll's last position is in. A crashed or hung mpv is `PlayerGone` or
`PlayerSilent`: a `Failed` event, which the stage shows as "The player stopped"; a new session is how to play
again. The frame on screen is mpv's: `ExportJob::MpvScreenshot` is planned here and carried out by the player
that shows the frame (`MediaCommand::Screenshot`).

**The host (`anyview-media-host`).** `PlayerHost` is the `MediaHost` a window or a pane starts players with
(`start` reads the recording's facts through `PlayerPlugins`, chooses the player (`engine.rs`: `choose`) and spawns
the media thread, whose `MediaActor` holds the `MediaDriver` behind `Guarded` and turns the player's events into the
views' `MediaNotice`s (`map.rs`) and the desktop's now-playing entry (`snapshot.rs`)). `MediaHub` keeps the
sessions: a window's (its line is the view's; the hub only watches), a background one (the hub holds it and the
event loop), the desktop entry's controls carried out on the session shown (`orders.rs`), and a saved frame
(`screenshot`). `MediaHub::start` takes the entry as a `MediaSession` (the binary's MPRIS one);
`MediaHub::standalone` is the hub of a host with none. **One source of sound at a time:** `AudioFocus::Shared`
(the default; each window plays on its own) or `Exclusive` (what `standalone` sets, for panes sharing a hub): a
session that reports `Playing` after it was not pauses every other session that was playing
(`focus.rs`: `Sounding::heard`, which also ignores the late `Playing` of a session it has just paused). The hub
is the same for every pane of a window: one `MediaHub`, a `SessionId` per player. `PlayerPlugins` is what the host
asks of the plugins (`reading`, `player`, `writer`, `need_of`, `offer`); the binary implements it over its registry
(below), and `FixedMpv` answers for a host that has one `mpv` and its C plugin. The pane reaches all of it through
`anyview-pane`'s `player` feature (`PaneEdge::with_player`); an edge with no `MediaHost`, or one that says
`MediaSupport::Absent` (`NoPlayer`, the default), hands a recording to the host as `OpenElsewhere`.

**The binary's side (`anyview::media`).** `MediaPlugins` (the registry from `discover(&Env)` and the
`PluginRunner`, and `PlayerPlugins` for the host above) answers four questions: `player` (the `MpvHost` of a kind, else the package that would play it),
`reading` (a recording's facts and tags: the FFmpeg plugin's, else `anyview-peek`'s pure-Rust ones), `writer`
(the plugin that writes exports) and `offer` (which media exports the sheet lists). `offer` asks the writer's
greeting which targets this machine's FFmpeg can encode and keeps those that fit the file's kind (a frame is
a video's, and the player's, so it is on offer only with a player). With no plugin the viewer shows what it
can: a recording nothing plays opens as its facts with a `Needs: anyview-mpv` row, and an export sheet with
nothing to offer says which package adds it. `Exports` runs `PluginExport`, a pool job whose worker waits
for the plugin, reports its progress and cancels it when stopped (the plugin removes what it wrote).

## 2j. Modules inside `anyview-archive`

Same rules as section 2. Blocking and effect-free except the reads of the one file it is asked about.
A listing reads inside a byte budget: a zip or a 7z whose index is larger than it is refused
(`ArchiveError::OverBudget`), a tar or a compressed stream is listed as far as the budget reaches and
its count is a lower bound (`EntryCount::AtLeast`).

| Module | Holds |
| --- | --- |
| `error` | `ArchiveError` |
| `container` | `container`, the one match on `ArchiveFormat`: `Container` (`Zip`, `Tar`, `Compressed(Codec)`, `SevenZip`) and `Codec`; `format_name` and `kind_name`, the words for a format (private) |
| `entry` | `Entry`, `EntryKind`, `EntryCount`, `EntryLimit`, `Holds`, `Listing`; `Tally`, which keeps the first entries and counts the rest (private) |
| `limit` | `Limited` (a reader that stops at the budget and says so) (private) |
| `list` | `list`: the one entry point, and the compressed-stream case (a tar inside, or one file) |
| `extract` | `extract`, `ExtractLimits`: one entry's bytes, bounded by the entry and by how much of a stream is unpacked |
| `zip_archive`, `tar`, `sevenz`, `stream` | one container each: the central directory (and `zip_entries`, the names and `mimetype` sniffing wants), tar headers (also over a decompressed prefix), the 7z header (`sevenz_header` checks every size it states against the file, a count limit and a byte limit before the 7z crate allocates from it), and gzip, bzip2, xz and Zstandard unpacked up to a cap through readers that stream (private except `zip_entries`) |
| `peek` | `ArchivePeek`, `ArchivePeeked`, `PEEK_ENTRIES` |

A compressed stream is a tar when what it unpacks to parses as one (the header checksum decides), else
one file named like the stream without its last extension. Everything is held in memory up to the cap:
a listing's cap is the peek budget, an extraction's is `ExtractLimits::scanned`.

## 2k. Modules inside `anyview-font`

Same rules as section 2. Blocking: the peek reads the table directory of the first face (a collection's
header first) and only the tables it draws from, which together must fit the byte budget; a WOFF, whose
tables are packed, is read whole.

| Module | Holds |
| --- | --- |
| `error` | `FontError` |
| `face` | `Face`, `Variation`: the family and style names, glyph count and variation axes of a face, read with skrifa |
| `specimen` | `Specimen`, `SpecimenLine`, `EM`: sample lines set with each glyph's advance (no shaping, no kerning) as SVG path data in 1000 units to the em |
| `tables` | `sparse`: the directory read from the source by range, then the wanted tables (names, character map, advances, outlines) laid out as a plain font of their own (private) |
| `woff` | `to_sfnt`: a WOFF's tables unpacked and laid out again as the plain font it wraps, and `sfnt`, which lays any tables out as a font (private) |
| `peek` | `FontPeek`, `FontPeeked` |

The specimen is outlines, not a font handed to the renderer: the pane needs no font loading, the peek
stays a small value whatever the font's size, and what is drawn is the face the file holds. A font that
maps none of the sample letters shows the first characters it does map. A WOFF is unpacked to the
plain font it wraps (`woff.rs`: each table's zlib stream, the tables laid out again as an sfnt; the
tables together may unpack to 64 MiB and may not share stored bytes) and read
like one; WOFF2 is named (`face: None`) and not opened.

## 2l. Plugins

Codecs, and every other piece of code that is copyleft or patent-encumbered, are not linked. A plugin
is a separate executable the person installs, which uses their own distribution's mpv and FFmpeg and
talks to the viewer over a pipe. The viewer asks it to do one thing and kills it when it is done, so a
plugin that crashes, hangs or lies costs one request and never the viewer.

`plugin-host`, a crate of bardo's (used by other apps too), carries
the mechanics that do not depend on what a capability is: the wire's frames, the manifest's envelope, discovery in
`<data dir>/<app>/plugins`, the ranking of plugins, the package suggestion, and starting, timing out, cancelling
and killing a plugin. It is generic over the capability type; the viewer's capabilities and their messages stay
here, implemented on `plugin-host`'s two seams, `Provides` (one `[[provides]]` entry) and `Protocol` (the messages and the
greeting). Three crates, a test plugin and the FFmpeg plugin carry the rest:

| Crate | Holds |
| --- | --- |
| `anyview-plugin-protocol` (L0) | `Capability`, `HostMessage`, `PluginMessage` and the request and reply types, `PROTOCOL_VERSION`, `ImageSizeError`, and `plugin-host`'s frame codec re-exported (`encode_frame`, `read_frame`, `write_frame`, `FrameDecoder`, `WireError`). Pure: `plugin-host`'s wire, `serde`, `thiserror` |
| `anyview-plugin` (L1) | `Provision` (`Probe`, `Peek`, `Thumbnail`, `Decode`, `Export`, `Play`: `plugin-host`'s `Provides` for the viewer), `Handles`, `Subject`, `Plugins` (the registry over `plugin-host`'s), `Route`, `MissingPlugin`, `suggested_package`, `ProvisionFault`; and as `plugin-host`'s generic types fixed to the viewer's: `Manifest`, `Candidate`, `Installed`, `Unusable`, `Readiness`, `Package`, `PluginError`; `PluginId`, `Program`, `Origin` as they are. Pure |
| `anyview-system` (L2), module `plugin` | `discover(&Env)`, `PluginRunner` (`probe`, `thumbnail`, `decode`, `export`, and `hello`: what the plugin answers on this machine, which a host reads the export targets it can write from), `Timeouts`, `PluginFacts`, the private `Wire` |
| `anyview-ffmpeg` (`plugins/`) | `anyview-ffmpeg`, the FFmpeg plugin (below) |
| `anyview-plugin-fake` (dev) | `anyview-fake-plugin`, a plugin for one invented kind that can misbehave on request, and the tests |

The viewer's part of the manifest lives in `anyview-plugin`, apart from `anyview-core`, so that the core stays free of a TOML
parser and the protocol crate free of the viewer's vocabulary (a plugin author needs the messages and
nothing else); the registry is pure so that crates above the platform, which cannot name it, can still be
handed a `Plugins` value.

### The manifest

A plugin is an Extension (design: customization, section 4): a folder named for its reverse-DNS id with one
manifest, `bardo/extensions/<id>/extension.toml`, under a data directory: `$XDG_DATA_HOME` (the person's) and
each of `$XDG_DATA_DIRS` (the system's). The directories come from `Env`; a test builds its own. The scan is
the toolkit's (`ui-extensions`: `Search::new(person, system)`), which returns every copy of every id unranked and
sets apart the ids turned off in `bardo/extensions.toml` (in the config directory); `anyview-platform` then
reads this viewer's six words from each copy (`plugin_host::reparse::<Provision>`; the words of other owners, such
as `file_icons`, are left alone), and `Registry::resolve` sets the unusable ones aside and ranks the rest. A
file that cannot be read, is not a manifest, or sits in a folder not named for its id is reported
(`Discovery::rejected`) and skipped.

The four plugins this repository ships are `org.bardo.anyview.Ffmpeg`, `.Heif`, `.Raw` and `.Mpv`. For one
more release discovery also reads the old flat place, `anyview/plugins/<id>.toml` (`plugin-host`'s flat layout),
and gives `ffmpeg`, `heif`, `raw` and `mpv` the id they have now before ranking, so an old install is one
id with two copies and the new place wins at the same root (`discover.rs`, `legacy`: delete it after that
release, with `remove_legacy_manifests` in `dist/uninstall.sh`).

```toml
id = "org.bardo.anyview.Ffmpeg"  # dotted words; must equal the folder name
name = "FFmpeg"                # for people
protocol = 1                   # the newest protocol version the program speaks
version = "0.1.0"              # dotted numbers; shown, and breaks a tie between two copies
licence = "MIT OR Apache-2.0"  # SPDX
summary = "Facts, previews and conversions of video and audio, through your own FFmpeg"

[program]                      # what speaks the protocol; omit for a plugin that only provides play
path = "/usr/libexec/anyview/anyview-ffmpeg"   # absolute
args = ["--serve"]             # placed before anything the host adds (nothing in v1)

[[provides]]                   # one entry for each capability, at most once each
capability = "probe"           # probe | peek | thumbnail | decode | export | play
kinds = ["video", "audio"]     # FormatKind slugs (anyview-core)
mimes = ["video/x-extra"]      # optional; kinds and mimes may not both be empty

[[provides]]
capability = "export"
kinds = ["audio"]
targets = ["mp3", "flac"]      # required for export, rejected elsewhere: [a-z0-9_.-], up to 32

[[provides]]
capability = "play"            # not spoken over this protocol: mpv-wgpu starts the player from these
kinds = ["video", "audio"]
mpv = "/usr/bin/mpv"           # absolute; the stock player
cplugin = "/usr/lib/anyview/mpv-wgpu-cplugin.so"   # absolute; loaded into it with --script
```

(`plugin-host` holds an entry's paths in a folder layout to the folder, which an absolute `mpv` and `cplugin` fail;
FINDINGS, "The mpv Extension". The program's own `path` may be absolute.)

Unknown keys are ignored. Every capability except `play` needs a `[program]`; `play` needs both `mpv`
and `cplugin` and the others may not carry them. `peek` is not a request of its own: the host serves it by
asking `probe` and then `thumbnail`, so a plugin that lists `peek` answers both.

Discovery then checks every path the manifest names: the program and `mpv` must exist and be executable,
the C plugin must exist. A manifest that fails is `Unusable` with the reason and takes part in nothing.

Precedence, applied by `Plugins::resolve` and never dependent on the order the disk lists files in:

1. A manifest whose protocol is newer than the viewer's (`PROTOCOL_VERSION`), or whose programs are
   unusable, is set aside first, so a broken copy never shadows a working one. (An Extension that is
   turned off is not ranked at all: it is `Plugins::off`.)
2. Of the manifests with one id, the higher protocol version wins; at equal versions the person's
   directory wins over the system's; between system directories the earlier in `$XDG_DATA_DIRS` wins.
3. Plugins with different ids are tried in the same order (protocol, then the person's first), then by id.
   `serving(capability, subject)` picks the first that provides the capability and lists the subject's kind
   or MIME type, preferring one that lists the MIME type itself.

`Plugins::route` turns a request into `Route::Served(plugin)`, `Route::Off(&OffPlugin)` (nothing that is on
serves it and an installed Extension that is turned off would: the viewer says "<Name> is turned off." with a
Turn On… that opens Settings at `extension:<id>`, and never calls it missing), `Route::Missing(MissingPlugin)` (no plugin
serves it, and the static table in `missing.rs` names a package: `anyview-ffmpeg` for probing, peeking,
thumbnails, frames and exports of video and audio, `anyview-mpv` for playing them, and by media type
`anyview-heif` for `image/heic` and `image/avif` and `anyview-raw` for `image/x-dcraw`: a PNG needs no plugin and
is `Unserved`) or `Route::Unserved`.
`MissingPlugin::fact` is the `Needs` row a facts card lists. `export_targets` lists what an export sheet
may offer: each target of each installed plugin that exports the kind, once.

### Protocol version 1

**Process model.** The host starts the program once for each request and kills it when the call returns
or is dropped. The plugin reads one request, answers it, and exits. This costs a process start for each
request, which is nothing next to what ffprobe or ffmpeg cost, and in return a plugin holds no state, a
leak or a stuck codec cannot outlive its request, and cancelling is killing. A later version that keeps
a plugin alive for a session adds request ids and says so in `Hello`; version 1 has none, since only one
request is ever open.

**Streams.** The plugin's stdin carries host messages, its stdout carries plugin messages and nothing
else, and each line it writes to stderr goes to the viewer's log, prefixed `anyview: plugin <id>:`. The
last lines also ride in the error when a plugin dies. A line is kept to 4 KiB (the rest is dropped), and stderr
is drained when a request is sent as well as while the host waits, so a chatty plugin never blocks on a full pipe.

**Frame.** Every message is one frame:

```text
u32 little-endian: length of the JSON   (at most 1 MiB)
u32 little-endian: length of the payload (at most 512 MiB; zero for most messages)
JSON of the message
payload bytes
```

The JSON is adjacently tagged: `{"kind":"probe","v":{"path":"/a/b.mkv"}}`; a message with no fields is
`{"kind":"cancel"}`. Keys the reader does not know are ignored, and optional fields have defaults, so
fields can be added without a version. A plugin written in Rust uses `read_frame` and `write_frame`.

**Handshake.** The plugin speaks first:

```json
{"kind":"hello","v":{"protocol":1,"name":"ffmpeg","provides":["probe","thumbnail","decode","export"],"targets":["trim","mp3"]}}
```

`targets` is optional (empty when absent): the export targets the plugin can write on this machine, which may
be fewer than its manifest lists, since a distribution's FFmpeg may lack an encoder. A plugin that is asked
for a target it cannot write answers `unsupported`. A plugin that cannot do its work at all (no FFmpeg) says
hello with an empty `provides`, logs why on stderr and exits, and the host reports `PluginLacks`.

The host checks that `protocol` is the one it speaks (`PluginVersion` otherwise) and that `provides` lists
the capability it is about to ask for (`PluginLacks`), then sends the request. No `hello` within
`Timeouts::hello` (5 s) is `PluginSilent`.

**Requests** (host to plugin; paths are absolute):

| Message | Fields | Answer |
| --- | --- | --- |
| `probe` | `path` | `facts` |
| `thumbnail` | `path`, `max_edge` (pixels on the longer side) | `image`, longer side at most `max_edge` |
| `decode` | `path`, `max_area` (pixels) | `image`, width times height at most `max_area`; the plugin scales down to fit |
| `export` | `input`, `output`, `target`, `range` (`{start, end}` in microseconds, optional; an absent `end` is the end of the recording), `stream` (index, optional), `bitrate` (bits a second of a lossy target, optional) | any number of `progress`, then `done` or `error` |
| `cancel` | none | sent only during an export: the plugin removes its partial output and answers `error` with `code` `cancelled` |

**Replies** (plugin to host):

| Message | Fields | Meaning |
| --- | --- | --- |
| `facts` | `rows`: list of `{label, value}` | `label` is a `FactLabel` slug (`kind`, `title`, `codec`, `duration`...); an unknown label is dropped; `value` is text already formatted for a person |
| `image` | `width`, `height`; payload | the payload is exactly `width * height * 4` bytes of straight (not premultiplied) RGBA8, rows from the top, already upright |
| `progress` | `done`, `total` | any unit; `total` 0 when unknown |
| `done` | `output` (optional) | the export is finished; the plugin writes `output` completely before saying so |
| `error` | `code`, `message` | `code` is `unsupported`, `unreadable`, `corrupt`, `too_large`, `cancelled` or `failed`; the plugin then exits |

**Pictures** cross as raw RGBA8 in the frame's payload, on the same pipe. A 24-megapixel decode is 96 MB,
which a pipe moves in tens of milliseconds, against about a second to encode and decode it as PNG; there is
no side socket, no file descriptor passing and no `unsafe` on either side, and a plugin in any language can
write it. The host checks the payload against the header and the header against the budget it asked for
(a plugin that sends more than `max_edge` or `max_area` is `PluginProtocol`), and no payload may exceed
512 MiB. A reply that may carry a picture is held to the bytes of the pixels asked for: a header that
announces more is refused before any of the payload is buffered.

**Timeouts, cancel and drop.** Waiting is by `poll` on the pipe, so no thread is needed. A plugin may be
silent for at most `Timeouts::silence` (30 s) while a request is open; each message starts the wait again,
so a long export that reports progress is never cut off. When an export's `Stop` is raised the host sends
`cancel` and gives the plugin `Timeouts::cancel_grace` (2 s) to answer; after that it is killed. The result
is `PluginCancelled` either way, unless the export finished first. Dropping a call kills the process and
reaps it.

**Failures** are `PlatformError` variants a caller acts on, and none of them panics or ends the viewer:
`Spawn` (the program cannot start), `PluginSilent`, `PluginCrashed` (the output ended; carries the exit
status and the last stderr line), `PluginProtocol` (not a frame, a message out of turn, a picture the wrong
size or over budget), `PluginVersion`, `PluginLacks`, `PluginFailed` (the plugin's own `error`, with its
code) and `PluginCancelled`.

**Playback is not on this protocol.** `play` is a capability whose manifest names the `mpv` and the C
plugin; mpv-wgpu's player starts them and keeps its own frame protocol with its C plugin inside mpv-wgpu.

### The routing seam

Where the viewer chooses a back end for a kind, it asks the plugins when no built-in back end handles the
kind or capability. `PluginRunner::peek_facts(&Plugins, &Subject, &FilePath)` is that call for facts: a
plugin that serves `probe` for the kind is run and its rows become `Facts`; otherwise the answer is
`PluginFacts::Missing(MissingPlugin)`, whose `fact()` the card lists, or `PluginFacts::Unserved`.
Thumbnails and decodes are `PluginRunner::thumbnail` and `decode` after `Plugins::route(Capability::Thumbnail
or Decode, ..)`, and exports `PluginRunner::export` after `export_targets`. Like every blocking call these
run on a worker. Nothing in the viewer calls them yet: the peek registry and the stages still name their
built-in back ends (FINDINGS, "Plugins are not wired into the viewer").

### Writing a plugin

1. Depend on `anyview-plugin-protocol`.
2. In `main`, write a `hello` frame, read one frame, answer it as above, and exit. Read stdin on a
   thread of its own if the plugin must notice `cancel` during an export.
3. Install the program (the FFmpeg plugin's goes in `<prefix>/libexec/anyview/`), and the manifest as
   `<prefix>/share/bardo/extensions/<id>/extension.toml`, with the `version`, `licence` and `summary` Settings shows.
4. Write nothing to stdout but frames; log to stderr.

`crates/anyview-plugin-fake/src` is a complete example, and its tests drive it through the host.

**A plugin's process group.** The host starts a plugin in a process group of its own and, when the call ends
or is dropped, kills the group, so a program the plugin started (ffmpeg) dies with it even when the plugin
is killed and cannot clean up. A plugin that cancels still kills its own children and removes its partial
output before it answers.

### The FFmpeg plugin

`plugins/anyview-ffmpeg` (binary `anyview-ffmpeg`, package name `anyview-ffmpeg`) is the plugin the viewer
probes and exports recordings with. It lives in `plugins/` and not
in `crates/` because it is a program with its own package and its own licence story, not a layer of the
viewer: `crates/` holds what the viewer links, `plugins/` what it runs. It is the one place in the repository
that reads the environment and starts programs on its own account, since that is what a plugin is. Its
only edges are `anyview-plugin-protocol` and `anyview-plugin-common` (std only: picture fitting and program lookup, shared with the picture plugins; plus `serde`, `serde_json`, `thiserror`); `cargo tree` for it holds
no `ffmpeg-next`, `ffmpeg-sys-next` or `rsmpv`, and `check-boundary` says so for its dependency tree.

**Finding the tools.** `ffmpeg` and `ffprobe` are each found as an absolute path in the manifest's
`args` (`--ffmpeg PATH`, `--ffprobe PATH`), else `ANYVIEW_FFMPEG` and `ANYVIEW_FFPROBE`, else the first
match on `PATH`. A path that is named and is not an executable file is an error, never a reason to look
further. At startup it runs `ffmpeg -version` (FFmpeg 4 or newer, or a development build) and
`ffmpeg -hide_banner -encoders` once, so `hello` lists only the targets this machine can encode. With no
FFmpeg `hello` lists nothing and stderr says why.

**Facts.** `ffprobe -v error -print_format json -show_format -show_streams -show_chapters`, JSON only.
The rows, in order, each only when the file has it: `duration`, `dimensions` and `codec` (the first
moving picture), `framerate`, `audio-codec` (or `codec` for a recording with no picture), `sample-rate`,
`channels`, `bitrate` (the sound's, else the container's), `title`, `author` (the artist tag), `album`
(tags found in the container then the streams, whatever the case of their keys), `streams`
(`1 video, 2 audio, 1 subtitle, 1 cover`, when there is more than one) and `chapters`. Facts the viewer
fills itself (`kind`, `size`, `modified`) are not sent.

**Pictures.** `thumbnail` and `decode` run `ffmpeg -ss T -i FILE -map 0:N -frames:v 1 -vf scale=W:H,setsar=1
-pix_fmt rgba -f rawvideo pipe:1` and send the bytes as the `image` payload. The size is worked out from the
probe (pixel aspect applied, a quarter turn swapping the sides, never enlarged), so the reply is exactly what
the host's budget allows. `T` is a tenth of the duration, at most five seconds, and falls back to the first
frame for a recording too short for it. A sound shows its attached cover; one with none answers `unsupported`.

**Export targets**, spelled as the manifest spells them:

| Target | Writes | How |
| --- | --- | --- |
| `trim` | the recording cut to `range`, in the container the output's extension names | stream copy of every picture (not covers), sound and subtitle stream; chapters and tags kept |
| `cut` | the recording itself, made shorter: what Trim saves over the file | like `trim`, but every tag is kept (none is blanked), and the sound of a recording with no pictures is decoded and written again in its own codec at the rate it had unless it is PCM or has no encoder here, so the cut falls on the sample; a recording with pictures is cut at a keyframe |
| `audio-copy` | the audio track as it is | `-c copy` of the track FFmpeg would pick (most channels), or `stream` |
| `m4a`, `mp3`, `opus` | AAC, MP3 (LAME), Opus (libopus, else the native encoder) | `bitrate`, 192 kbit/s when absent; at most two channels; MP3 resamples to 44.1 kHz when LAME lacks the rate, Opus to 48 kHz |
| `flac`, `wav` | lossless FLAC, 16-bit PCM | the source's rate and channels |

All of them honour `range` (audio is cut to the sample) and `stream`. The viewer's own names for the
output files stay the viewer's: the host passes `output` and the extension it wants.

**Trim and the keyframe.** A cut of a recording with pictures can only begin where a picture does not depend on
an earlier one. The plugin finds the last video keyframe at or before `range.start` with
`ffprobe -select_streams INDEX -read_intervals ... -show_entries packet=pts_time,flags` (packets only, no
decoding; it looks 30 s back, then 10 minutes, then the whole file), and runs
`ffmpeg -ss KEY -i FILE -t END-KEY ... -c copy -copypriorss 0`. Seeking exactly to the keyframe and dropping
what precedes it (`-copypriorss 0`) makes the output begin on that keyframe at time zero, with every stream
aligned to it; without it a subtitle cue that began earlier pulls the
whole file's timeline back. `-ss` is given a microsecond before the keyframe so a rounded timestamp cannot
make FFmpeg drop the keyframe it was sent to find.

**Progress, cancel and the output.** Progress is `-progress pipe:1 -nostats`: each `out_time_us=` line is a
`progress` message with `total` the length written (zero when unknown); a last one reaches `total` before
`done`. ffmpeg writes to a hidden `.part-<pid>-<n>-<name>` beside the output (made new by the plugin, so it never
touches a file it did not make) and the file is given its name only when ffmpeg succeeded and left something, so
an export is whole or absent. It never overwrites: an existing `output` (a dangling symlink included) is an
error before anything runs, and a hard link claims the name at the end. The partial files of dead plugin
processes are removed at the next export. `cancel` (or the host closing
its pipe) kills ffmpeg, removes the partial file and answers `cancelled`; ffmpeg's last stderr lines ride in
the message when it fails.

**Install.** `dist/extensions/org.bardo.anyview.Ffmpeg.toml.in` is the manifest template; `dist/install.sh`
installs the program as `<prefix>/libexec/anyview/anyview-ffmpeg` and the template, with `@PREFIX@`
filled in, as `<prefix>/share/bardo/extensions/org.bardo.anyview.Ffmpeg/extension.toml`; `uninstall.sh`
removes both, and the old `<prefix>/share/anyview/plugins/ffmpeg.toml` of an earlier install. `dev/install-test.sh`
covers it. The plugin tests spawn the built program through `PluginRunner` against the media crate's fixtures,
using the shipped template.

### The picture plugins

`plugins/anyview-heif` and `plugins/anyview-raw` (binaries and package names of the same names) make pictures
of what the viewer has no decoder for, over `plugins/anyview-tool-kit`. Each answers `decode` and `thumbnail`
with raw RGBA (the protocol's `Image` frame), says in `hello` what this machine has (nothing when its tools
are absent), and runs the person's own tools: it links no libheif and no LibRaw. Tools are found as a manifest
argument (`--heif-dec`, `--heif-thumbnailer`, `--dcraw-emu`, `--dcraw`), then an environment variable
(`ANYVIEW_HEIF_DEC`, `ANYVIEW_HEIF_THUMBNAILER`, `ANYVIEW_DCRAW_EMU`, `ANYVIEW_DCRAW`), then the search path;
a named tool that is absent is never replaced by another. A tool runs with a deadline and is killed when the
host sends `Cancel` or closes its pipe (the host also kills the plugin's process group when it gives up).

| Plugin | Tools | Fedora, Debian | What it relies on |
|---|---|---|---|
| `anyview-heif` | `heif-dec` (libheif 1.17 and later) or `heif-convert`, and `heif-thumbnailer` | `libheif-tools`, `libheif-examples` | `<tool> <input> <dir>/out.png`; the first of `out.png`, `out-1.png`… is the primary picture. libheif applies `irot` and `imir` by default, so the PNG is upright and nothing more is applied. A thumbnail is `heif-thumbnailer -s <edge>`, else a scaled decode |
| `anyview-raw` | LibRaw's `dcraw_emu`, else `dcraw` | `LibRaw-samples` (and `dcraw`), `libraw-bin` (and `dcraw`) | `dcraw_emu -w` on a symbolic link in a scratch folder (it writes beside its input), reading the 8-bit PPM it writes; `dcraw -c -w` writes to standard output. The thumbnail is the embedded preview (`-e`), else a scaled development |

Acceptance of both against real tools is still to do: the tests run stand-in scripts for the tools.

**How the viewer routes a decode.** `anyview_ui::ImagePlugins` is the seam (`Seams::with_image_plugins`, carried
on `OpenPort`); the binary's `host::ImageHost` implements it over the registry: `Plugins::route(Decode, subject)`
is `Served` (it asks the plugin with `PluginRunner::decode`, on the worker that opens the file, never the UI
thread), `Missing` (a `Needs` row naming the package) or `Unserved`. A plugin that is installed whose tools are
not says so in `hello`, and the row names the tools. The raster back end asks it for HEIC (and AVIF in a build
without its own decoder): pixels become the picture, `Missing` becomes a card of the file's facts and the `Needs`
row (`RasterDoc::needs`, shown like a recording without a player), and `Unserved` stays the old
`Unsupported` error.

**A raw file** is shown without any plugin from the JPEG preview inside it: `anyview_image` finds every baseline
or progressive JPEG stream in the file by its markers (a tag walk would differ by maker), checks each to its end,
and takes the one with the most pixels, so the sensor data (lossless JPEG) is never taken for a preview. That
covers the TIFF-based raws (CR2, NEF, ARW, DNG, ORF, RW2, PEF, SRW…) and Canon's CR3 (an ISO media file with the
preview in a box); a raw whose only preview is not JPEG shows no picture and needs the plugin. Orientation is the
preview's own EXIF orientation, else the one in the raw file's first IFD. The stage shows that preview as its
first frame at once; when the RAW plugin is installed and works its full development replaces it, and when it
is missing the preview stays, with a `Needs: anyview-raw (to show it in full quality)` row.

### Missing tools

A plugin whose tool is missing says so (the `Needs` row), and the viewer offers to install the tool the way Totem
offers a codec, through the toolkit's shared missing-helper parts and never through anything of its own:

- **The data file** `dist/helpers/anyview.toml`, installed to `<prefix>/share/bardo/helpers/anyview.toml` (covered by the
  receipt and by uninstall), has one table for each of `anyview_core::Helper`'s four tools (`video-playback`,
  `media-probe`, `heic-decode`, `raw-decode`: the slugs of the enum, which a test holds equal): the name and purpose the
  sheet says, the executables that prove the tool is there, and the package names for `dnf`, `apt`, `pacman` and
  `zypper`. Each name is marked verified (looked up on Fedora 44) or not in a comment.
- **`host::HelperHost`** wraps `ui_helpers::Helpers` over that file (found in the person's data directory, then
  `XDG_DATA_DIRS`) and PackageKit. `words` words the sheet from the file; `need` turns a `Needs` row into a `Need` that
  carries the tool only when the file declares it; `provide` runs `Helpers::provide` as a host task
  (`Task::Provide`, on the platform runtime, never the UI thread) and maps its `Outcome` to `HelperEnd`
  (`Installed`, `Declined`, `NotFound`, `Unsupported`, `Failed`); the package manager's words go to the log through
  `feedback::line_of` and to the sheet, never a toast. A host with no file offers nothing, and a missing tool stays a row.
- **Where the offer is made.** The row stays as the passive state. `ImageHost` gives a HEIC or raw file whose plugin
  is installed and whose tool is not (`PlatformError::PluginLacks`) an Install… button; `PlayerHost` gives a recording
  with no player one when the mpv plugin is installed and its mpv is absent (`Plugins::tool_absent`: the manifest's
  `mpv` is a missing file), and none when the plugin itself is absent or its C plugin is, since a tool would not help. A
  raw file shown from its embedded preview has no button (a picture is on screen; nothing asks), but it reopens with
  the full development when the tool appears. The question is asked at the moment of use: the person presses Install…,
  and nothing opens a sheet by itself, not even on Play (a recording that cannot play is a card, as it always was).
- **The sheet** is the toolkit's `HelperSheet`, driven by the `Sheet::Helper` machine state: Return installs, Escape is Not
  Now, nothing does anything while the system installs (the password prompt is the system's). `Installed` closes the
  sheet and reopens the file in place (`ViewerIn::Reload`); `Declined` closes it quietly; the other ends are the
  sheet's own phases, closed by Return or Escape.
- **Hearing of a tool from elsewhere.** `HelperHost::following` (spawned on the platform runtime) awaits
  `Helpers::subscribe`; `PathWatch` watches the folders of `PATH` and, after a burst settles, `look_again` calls
  `Helpers::refresh` for each tool. A tool that appears makes `PluginRegistry::refresh` read the manifests again (the
  plugins' hellos are asked afresh on every request already) and then tells every window (`Edge::available`): a window
  whose file lacked that tool reopens it, a sheet that was asking closes, and held neighbours that lacked it are let go.
- **Tests** use `Installer::Fake` only: the sheet's phases (`sheet/tests.rs`), a window under the harness
  (`anyview-ui/tests/ui/missing_helpers.rs`), the host (`host/tests/helpers.rs`) and the real HEIF plugin end to end
  (`anyview/tests/anyview/missing_helpers.rs`).

## 2m. Processes, and what to install

The viewer links no codec and no copyleft code: video and audio are played and probed by programs the person
installs, which it runs as separate processes, never links. The processes of one running viewer:

```text
anyview                          the viewer: windows, the media thread, the pool; MIT OR Apache-2.0
|                                reads $XDG_DATA_DIRS/bardo/extensions/*/extension.toml once (`discover`)
|
+-- mpv                          the person's own, one for each playing recording (a child process)
|     |                          mpv --no-config --idle=yes --vo=libmpv --script=<cplugin> ...
|     +-- mpv-wgpu-cplugin.so    ours, loaded by mpv with --script; contains no mpv code
|           frames    a three-slot memfd ring mpv draws into, mapped by the viewer and uploaded
|                     into the window's wgpu texture
|           commands  a Unix socket: load, seek, properties, events, screenshots
|
+-- anyview-heif, anyview-raw    the picture plugins: one process for each decode or thumbnail; they run
|     |                          the person's heif-dec / dcraw_emu on a scratch folder and read the PNG or PPM
+-- anyview-ffmpeg               the FFmpeg plugin: one process for each request (facts, thumbnail, export),
      |                          killed when the call returns or is dropped; protocol v1 over its pipes
      +-- ffprobe, ffmpeg        the person's own, run by the plugin; progress on a pipe
```

A crash is an event, never a viewer crash: a dead mpv is `PlayerGone` and the stage shows that the player
stopped; a plugin that dies, hangs or lies costs one request.

**Runtime packages.** The viewer runs without either, and says so: a recording nothing plays opens as
its facts with a `Needs: anyview-mpv` row, and the export sheet offers no recording formats and says which
package adds them. To play and convert, install the distribution's `mpv` and `ffmpeg` (the patent-encumbered
codecs come from there: Fedora's `ffmpeg-free` plus RPM Fusion's `ffmpeg`, Debian's `ffmpeg`), and the two
plugins, which a plain `dist/install.sh` installs: it builds mpv-wgpu's C plugin (from `--with-mpv-from`,
`MPV_WGPU_DIR` or `../mpv`, else a shallow fetch of the revision pinned in `install.sh` into
`$XDG_CACHE_HOME/anyview/build`) and the FFmpeg plugin, finds `mpv` on the search path at install time
(`--mpv PATH` names another) and writes the Extension manifests `org.bardo.anyview.Mpv`, `.Ffmpeg`, `.Heif` and `.Raw` under `<prefix>/share/bardo/extensions`.
Distribution packages are named `anyview-mpv` and `anyview-ffmpeg`.

Pictures the viewer cannot decode work the same way: a HEIC opens as its facts with a `Needs: anyview-heif` row
until the distribution's libheif tools are there (the plugin itself installs with the viewer), and a raw file shows
its embedded preview with a `Needs: anyview-raw` row until LibRaw's `dcraw_emu` (or `dcraw`) is installed. Distribution packages: `anyview-heif` and `anyview-raw`. Each of these rows offers Install… (see "Missing tools").

## 2o. Modules inside `anyview-book`

Same rules as section 2. Blocking and effect-free except the reads of the one file it is asked about;
the zip is read through `anyview-archive`, one entry at a time.

| Module | Holds |
| --- | --- |
| `error` | `BookError` |
| `epub` | `Epub` (open: container, package document and spine; `contents`, `chapter`), `EpubMeta`, `TocEntry`; `package` (metadata, manifest, spine, cover), `contents` (the EPUB 3 navigation document, else the EPUB 2 NCX, else the chapters by number) and `chapter` (the zip's files behind a chapter, with what it may take in) are private |
| `comic` | `Comic`, `ComicPage`: the images of a zip in natural order, one page's bytes |
| `natural` | `natural_order`: digits by value, text without case |
| `seal` | `Chapter` (`styles` and `body`), `seal`: a chapter's markup rebuilt from an allowlist (`element`), its styles sealed (`css`), its images inlined through `Assets`; `tokens` (a forgiving HTML tokenizer), `walk`, `entities` are private |
| `cover` | `Cover`, `epub_cover`, `comic_cover`: one image's bytes, never decoded here |
| `zip_path` | the references a package makes, resolved to entry names (private) |

A chapter is sealed by writing only what is known: elements and attributes come from allowlists, so a
script, a frame, a form, an event handler or an unknown element never reaches the page (its text does).
Stylesheets lose `@import`, `@font-face` and every `url()` that is not a file of the package, which is
inlined as a `data:` URL, and so do images (an SVG `image` becomes a picture; an image the package does
not hold becomes its alt text). A link keeps only a fragment or a web or mail address. A chapter takes in
at most 24 MiB of files. The viewer lays each chapter out on a fixed reading page and binds the chapters as one PDF the PDF
stage shows (`families/pdf/bound`, below); fixed-layout books, scripts, audio and video, fonts and DRM are not supported.

### Books as PDFs

An EPUB and a comic zip are shown by the PDF stage (the registry maps `FormatKind::Book` to
`PdfStageView`), so they have its page stack, find, zoom, thumbnails, contents and resume (`Resume::Pdf`:
page and offset) and one wheel, with no frame to swallow it. `families/pdf/bound` makes the document on the
open worker: `epub` lays each chapter (sealed HTML with `data:` images, plus the book's styles) out with
`ui_blitz::pdf` on one fixed page of 776 by 1164 points, text 680 wide in 14 point Inter at line-height 1.6
(`book.css`: the Reading face of the text family, in points so that a page at 100% reads at `--fs-reading`);
`comic` puts each picture on a page of its own size (`anyview_pdf::pdf_of_pictures`, twelve at a time so a
comic is never all decoded at once); `anyview_pdf::bind` joins the parts and writes the outline: each line of
the book's contents goes to the first page of its chapter, and, where several lines lead into one chapter file,
to the first page from the previous line's on that shows the line's words. The result is kept for the session by
file and stamp (`kept`: four books, 256 MiB) so opening it again is instant; nothing is written to disk. The
`StageFamily`, `Stage` and `Job` of a book no longer exist; `Resume::Book` stays in `anyview-core` only so an
old store still reads.

## 2n. Modules inside `anyview-export`

Same rules as section 2: private modules, each public item re-exported once at the crate root. Blocking
and on the caller's worker: no runtime, no spawning, no clock. Each format plans its own jobs next to its
decoder (`anyview_image::plan_export`, `anyview_pdf::plan_export`, `anyview_text::plan_export`); this crate
runs `ExportJob`s and knows no format's options.

| Module | Holds |
| --- | --- |
| `error` | `ExportError` (`Image`, `Pdf`, `Text`, `Layout`, `Path`, `Read`, `Write`, `Exists`, `NoFreeName`, `NothingToWrite`, `NotADocument`) |
| `choice` | `DocumentExport` (`Raster`, `Pdf`, `Text`): what a person chose of a file that is not a recording |
| `run` | `export` (plan, run each job, write each file; the files already written are removed if a later one fails) and `printout` (a PDF as it is, an image or a text document laid out as one) |
| `name` | the suffix each job adds (`page 3`, `pages 2-4`, `copy`) and where a job's file goes (`anyview_store::free_beside`: the first free name) |
| `write` | `write_new`: a hidden temporary file beside the destination, made new, synced, linked to the destination; an existing destination is never replaced, and the hidden files of dead processes are swept first |
| `produce` | the one match on `ExportJob`: a job as the bytes of one file; `raster`, `pdf`, `pictures` and `print` are its parts, and `session` holds what the jobs of a run share (the open PDF and its worker, the highlighter) |

An export is a copy beside the original under a free name, never the original: a JPEG exported as a JPEG
is `photo 2.jpg`. A JPEG that is already upright goes into a PDF as the file it is, any other picture as
pixels, and an SVG as vector paths. A printout is made in memory and handed to the printer; it leaves no
file. A recording's export (`Transcode`, `MpvScreenshot`) is not a document's and is `NotADocument` here.

## 3. Layer rules

1. **A lower layer never names a higher one.** If something needed lives above, move the shared
   piece down or pass it in.
2. **`anyview-core` is pure.** Effects (reading files, listing a zip, decoding, playing) belong to
   crates above it, which hand it values: the first 4 KiB of a file, a zip's entry names.
3. **Every kind of file is mapped from day one.** A kind without a viewer stage is `PeekOnly` (facts
   only), never a stub.
4. **No `_` arm on our own enums.** The workspace turns on clippy's `wildcard_enum_match_arm` and
   `match_wildcard_for_single_variants` at `deny`. An input a state ignores is listed by name, so
   adding a variant is a compile error everywhere it matters.
5. **One exhaustive match per enum, in one file.** `FormatKind` is matched in `profile`;
   `FileAction` in `action`'s spec; each format family in its own file behind the `Family` trait.
   A second match elsewhere is a missing method.
6. **Typestate where a lifecycle is linear and owned in one place.** `Sniffed` can only be made by
   sniffing, so a loader that takes one is never handed a kind guessed from a name alone.

## 4. One home per concept

The single place a concept lives. Extend it; never write a second one.

| Concept | Home |
| --- | --- |
| Closed vocabulary (slug, label, ALL, parse) | `ui_core::word::Word` and `#[derive(Word)]` |
| Shortcuts and the reserved standard table | `ui_core::vocab::Shortcut`, `ui_core::standard_action::StandardAction` |
| What a file is (kind, MIME, detail) | `anyview_core::FormatKind`, `Mime`, `FormatDetail` |
| Sniffing, magic bytes first, extension as the fallback | `anyview_core::sniff`, `sniff_zip` |
| Which extensions and MIME types a format family has | `Family` in `kind/family.rs`, one file per family |
| Which actions, edits and stage a kind has | `anyview_core::actions_for`, `edits_for`, `has_stage` (`profile`) |
| Where an action may appear, and its keys | `anyview_core::reach`, `shortcut` (`action/spec.rs`) |
| Page, time, volume, zoom, turn, dpi, pixel units | `anyview_core` units (`units`) |
| The list the arrow keys walk | `anyview_core::Sequence`, `moved`, `neighbours` |
| Where a person left a file | `anyview_core::Resume` |
| Where it is kept between runs, and the recently-viewed list | `anyview_store::StoreWriter`, `read_history` |
| The folder the store lives in under the data directory (the launcher reads it too) | `anyview_store::STORE_FOLDER` |
| A kind's commonest media type, and the kind a media type names | `anyview_core::mime_for` (`profile`), `kind_of_mime` (`kind/of_mime.rs`) |
| A file handed to the viewer with its results and place, and its D-Bus form | `anyview_platform::Handoff`, `Request::Handoff`, `handoff.rs`; the viewer's half is `anyview::Opening::handed` and `HandedResume` |
| The "Page 143" a history row shows | `anyview_store::resume_label` |
| What each format exports, and the sheet's contract | `anyview_core::ExportChoice` and the per-format enums (`export`) |
| The shared encoders an export becomes | `anyview_core::ExportJob` |
| Rows of facts a pane lists | `anyview_core::Facts`; a row's section is its `FactGroup` and its weight its `Tier` |
| What every file has (kind, size, dates, where, where from, permissions) | `anyview_core::Facts::general`, read by `anyview_store::file_details`; the window adds it last to every document's rows |
| Where a photo was taken | `anyview_image::Location::of_file` and `Location::facts`, in the viewer's Info panel only (`ExifFacts`, and so the peek, never holds it); no preview, list or thumbnail lists it, and serial numbers are never read |
| The light tier of a format | `anyview_core::Peek` |
| Which peek a kind has (the light tier's one match on `FormatKind`) | `anyview_peek::visit`, `KindVisitor` (`registry.rs`) |
| A peek's result with its type erased, and the rows beside it | `anyview_peek::AnyPeeked`, `peek`, `Body` |
| What a kind with no back end yet shows | `anyview_peek::FactsPeek` (`described.rs`) |
| A folder's count, size and kinds | `anyview_peek::FolderPeek` |
| The first page of a PDF for a pane | `anyview_peek::PdfPeek`, over `ui_blitz::pdf_thumb_blocking` |
| An archive's entries, and one entry out | `anyview_archive::list`, `extract` |
| A zip's entry names for `sniff_zip` | `anyview_archive::zip_entries` |
| An EPUB's package, a chapter as sealed HTML, a comic's pages in order | `anyview_book::Epub`, `Comic`, `natural_order` |
| What a path is: stat, head, zip entries, sniffed | `anyview_peek::probe` (the viewer's `io::probe` calls it) |
| A file looked at: probed, then peeked as `Peeking` says | `anyview_peek::look`, `Peeking` |
| A path as the `Input` a reader takes | `anyview_fs::OnDisk` |
| Why a card has no peek | `anyview_peek::Unavailable` |
| Which container an archive format is stored in | `container.rs` in `anyview-archive` |
| A font's names, glyph count and specimen outlines | `anyview_font::FontPeek`, `Face`, `Specimen` |
| A modification time as words | `anyview_peek::modified_text` |
| Drawing what was peeked at | `anyview_peek::Card` |
| A picture on the screen without a PNG `data:` URL | `ui_blitz::TextureLayer`, from `anyview_peek`'s `card/picture.rs` |
| Token classes to colours | `anyview_peek::STYLE` (`card/card.css`), the `tok-<class>` rules |
| The crate error | `anyview_core::CoreError` (`ImageError` in `anyview-image`, `TextError` in `anyview-text`) |
| Raster and vector pixels out of a file (RGBA8, straight alpha, upright) | `anyview_image::decode`, `decode_bytes` |
| Straight to premultiplied alpha | `anyview_image::Rgba8::premultiplied` |
| Which decoder a raster format uses | `decode/codec.rs` in `anyview-image` |
| EXIF orientation as a mirror and a turn, and applying it | `anyview_image::ExifOrientation` |
| Camera, lens, exposure and date of a photo | `anyview_image::ExifFacts` |
| Fitting a picture to a peek budget, and the export resize | `scale.rs` in `anyview-image` (`resized`) |
| The image peek and its facts | `anyview_image::RasterPeek`, `VectorPeek` |
| Raster export encodes (PNG, JPEG, WebP, AVIF, TIFF, BMP) | `anyview_image::encode`, `encode_bmp` |
| Keeping EXIF and ICC across a re-encode | `anyview_image::encode_with_metadata` |
| Rotating a JPEG without re-encoding | `anyview_image::rotate_jpeg` |
| The encoding of a text file, and decoding it | `anyview_text::detect`, `TextCodec` |
| Reading a window of lines from a file of any size | `anyview_text::TextLines` |
| Highlighting a window of lines into token classes | `anyview_text::CodeLines`, `Highlighter` |
| Which class a syntax scope is | `code/class.rs` in `anyview-text` |
| Highlighted code as HTML | `anyview_text::tokens_html` |
| Markdown to HTML, and its outline | `anyview_text::render` |
| Which link targets and images a rendered document keeps | `markdown/links.rs`, `markdown/images.rs` in `anyview-text` |
| Escaping text for HTML | `escape.rs` in `anyview-text` |
| CSV and TSV rows, and the header guess | `anyview_text::Table`, `HeaderMode` |
| JSON and JSON Lines, one level at a time | `anyview_text::Tree`, `TreePath` |
| The text, code, Markdown, table and tree peeks | `anyview_text::PlainPeek`, `CodePeek`, `MarkdownPeek`, `TablePeek`, `TreePeek` |
| Which tiles a view needs, in what order, at what zoom | `anyview_pdf::schedule`, `ZoomBucket` (`tile/schedule.rs`) |
| A tile's pixels, and the page as laid out | `anyview_pdf::PdfBackend::run` (`PdfJob::Tiles`), `PageLayout` |
| Page space to displayed space (crop box, `/Rotate`) | `anyview_pdf::displayed` (`geometry.rs`) |
| Searching a PDF, and the hit a find shows | `anyview_pdf::search_document`, `Hits`, `Hit::snippet` |
| Whether a find ignores case and finds parts of words, and the toggles that change it | `anyview_core::FindOptions`, `FindOption`; `Viewer::find_options` |
| A PDF's outline and the links on a page | `anyview_pdf::outline`, `page_links` |
| Rotating, deleting and moving PDF pages | `anyview_pdf::apply`, `PageOp` |
| What a PDF export is made of | `anyview_pdf::plan_export` |
| What an image export and a text export are made of | `anyview_image::plan_export`, `anyview_text::plan_export` (`plan_print`: a text printout) |
| The jobs of an export as files, and the PDF a printer takes | `anyview_export::export`, `printout` |
| The one match on `ExportJob` for documents | `anyview_export`'s `produce.rs` |
| The name an export is written under (a free name beside the original) | `anyview_export::free_beside` (a media export's frame uses it too) |
| Writing a file whole, never partial, never over another | `anyview_export`'s `write.rs` (`write_new`) |
| Images on the pages of a PDF | `anyview_pdf::pdf_of_pictures`, `PagePicture` |
| A text document as the page that is printed | `anyview_text::printable_html` |
| The files a Markdown document refers to, read from the disk | `anyview_text::DiskFiles` |
| The contract a back end is run through, and cancelling it | `anyview_core::work` (`Backend`, `Stop`, `Ticket`; `anyview_pdf` re-exports them) |
| A pure timed state machine and its time | `ui_core::machine::Machine`, `ui_core::time::stamp::Stamp` |
| When the hover chrome shows and hides, and what holds it up | `anyview_ui::Chrome`, `PinReasons` |
| Which region a key goes to | `anyview_ui::route` (`keys/route.rs`) |
| What a command or a key means to the showing stage | `Stage::input_for` (`stage/dispatch.rs`) |
| Which keys stand for a stage command | `StageCommand::from_key` (`command.rs`) |
| Ignoring a result that arrived after the person left a file | `anyview_core::work::Ticket` (re-exported by `anyview_ui`), `Load`; `Ticketed` pairs a result with it |
| What a back end offers a worker, and how work is told to stop | `anyview_core::work::Backend`, `Stop` |
| The threads: the worker pool, its lanes, panics in jobs | `anyview_runtime::Pool`, `Runner` (`anyview::runtime`) |
| Handing a result to the UI thread and waking it | `anyview_runtime::Mailbox`, `Outbox`, `UiWaker` |
| An object one thread owns, with commands in and events out (the player) | `anyview_runtime::Actor`, `ActorBody` |
| The views' work on the pool | `anyview::seam::Workforce` (the one `Workers`) |
| The command line | `anyview::cli::parse` |
| Being the viewer, or forwarding a launch to it | `anyview::program::claim_role` over `anyview_platform::Instance` (`DbusInstance` or `portable::SingleInstance`) |
| What a window's request means to the host | `anyview::host::route` |
| Telling a window that its file changed on disk | `anyview::host::Watcher` (`WindowWatch`), calling `Edge::changed` |
| Writing where the person is, not for every scroll | `anyview_machines::Remembering` (the policy: the first place of a file at once, later ones coalesced to the latest once in `REMEMBER_EVERY`, an unchanged place not at all; the caller passes the time), carried out by `anyview::host::PlaceWriter` and by the pane's `Kept` |
| Carrying out reveal, share, print, trash, rename, duplicate, the history | `anyview::host::Desktop` (`Hosting::carry_out`) |
| Moving a file to the trash | `anyview::host::Trash`, `SystemTrash` |
| The one writer of the history and view memory, and the time it stamps | `anyview::host::Store`, `anyview_store::Clock` |
| A window of the viewer | `anyview::window::open_in_window`, `Seed` |
| Stepping to the next or previous find hit, wrapping | `anyview_ui::FindHits` (`stage/find.rs`) |
| A phrase found in a text, as hits that cut a line at character boundaries | `anyview_text::Needle`, `FindHit`, `TextLines::find` |
| The palette as a find: the scope, the hit rows and "Show All", and the stage's find following it | `PaletteScope`, `HitList` (`palette/model.rs`), `step_with_scope` (`palette/step.rs`), `rows_for` (`views/session/rows.rs`), `find_synced` (`viewer/step.rs`), `views/palette.rs` |
| The capsule's readout and steps while a find has hits | `families/found.rs` (`standing`) |
| How soon a job is wanted, and which pool lane that is | `Job::lane` -> `WorkLane`; the binary's one mapping to the runtime's `Lane` (`seam/workforce.rs`) |
| Which hits are on a line, how a line is cut at them, where the view scrolls to show one | `FoundHits`, `pieces`, `top_for` (`families/text/find/`) |
| How many lines fit a page when long lines wrap | `families/text/wrap.rs` |
| Where a key step through a text lands | `stage/text/steps.rs` |
| What a stage remembers of where the person is, and puts back | `Stage::resume`, `Stage::restoring` (`stage/resume.rs`) |
| Which files refuse a save in place (their edits are not offered) | `anyview_ui::FileLocks` and `Opened::access` (the binary implements it over `anyview_store::is_read_only`: `host/locks.rs`) |
| Which rows the right-click menu has, in what order | `context/entries.rs` (`entries`), over the palette's `commands` (`views/session/commands.rs`) |
| Where a file was left, read by the window | `anyview_ui::ResumeSource` (the binary implements it over `anyview_store`) |
| Where a file is left, kept | `HostRequest::Remember` (the binary writes it through `anyview_store`) |
| The cheap first frame of a file | `StageView::first_frame` (`families/view/stage.rs`); a picture's from `anyview_peek::StillSource` (the host's thumbnail cache), an animation's or a vector's from `anyview_image`'s peeks, a text's the first bytes of the file (`families/text/doc.rs`) |
| The size a picture will have, without decoding it | `anyview_image::declared_size` |
| The files opened ahead, and the one just left | `views/preloads.rs` |
| The folder of a file as the list the arrow keys walk, in name order | `anyview_ui::folder_sequence` (`io/folder.rs`) |
| Whether a changed file is reloaded | `anyview_ui::freshness` (`load/fresh.rs`); the host says a file changed through `Edge::changed` |
| The frames of an animation, and the clock that plays them | `RasterDoc` strip (`families/raster/doc/`) for the textures and delays; the clock is `RasterStage::wake` (`stage/raster/step.rs`) |
| The zoom a step in or out lands on, and the point it holds still | `stage/zoom.rs` (`stepped`, `centre_about`) |
| The person's directories, the session bus and starting a program | `anyview_platform::Env` (`env.rs`); nothing else reads `std::env`, `dirs` or a bus address |
| One viewer process, and forwarding a launch to it | `anyview_platform::Instance`, `Request` |
| Now playing and the desktop's media controls | `anyview_platform::MediaSession`, `MediaState`, `MediaControl` |
| The shared thumbnail cache, and a file's `file://` URI | `anyview_platform::ThumbnailCache`, `file_uri` |
| What a plugin says of itself (the manifest), and its checks | `plugin-host`'s `manifest` (the envelope), `anyview_plugin::Manifest`, `PluginError`, `Provision` (the viewer's `[[provides]]` entries) |
| Which plugin serves a kind and capability, and which wins when manifests collide | `plugin-host`'s `registry` (the ranking), `anyview_plugin::Plugins` (`resolve`, `serving`, `route`, `export_targets`) |
| The package to suggest for a kind no plugin serves, and the facts row that says it | `plugin-host`'s `Package` and `suggest`, `anyview_plugin::suggested_package` (`missing.rs`), `MissingPlugin::fact` |
| The plugin protocol's messages | `anyview_plugin_protocol` (`HostMessage`, `PluginMessage`) |
| Framing: the length-prefixed JSON a message travels in | `plugin-host`'s `wire` (`encode_frame`, `read_frame`, `write_frame`, `FrameDecoder`), re-exported by `anyview_plugin_protocol` |
| Finding manifests on disk and checking their programs | `plugin-host`'s `discover`, called by `anyview_platform::discover` |
| Starting a plugin, its timeouts, cancel and kill | `plugin-host`'s `run` (`Runner`, `Session`) |
| Asking a plugin something | `anyview_platform::PluginRunner` |
| The facts of a kind with no built-in back end, from a plugin or the package that is missing | `anyview_platform::PluginRunner::peek_facts` |
| Printing, sharing, revealing a file, keeping a window above | `anyview_platform::Printer`, `Share`, `Reveal`, `WindowStacking` |
| Which view shows a kind of file, and opening it | `anyview_ui::visit`, `family_of` (`families/registry.rs`) |
| What a family draws, controls and lists | `anyview_ui::StageView` (`families/view/stage.rs`) |
| Where a picture lands in the room, and which texels show | `families/raster/geometry.rs` |
| Where the pages of a PDF are in the room, what a zoom means for it, and the tiles the room asks for | `families/pdf/scene.rs` (`Scene`, `fits`, `scale_of`) |
| Which PDF tiles are on the GPU, in flight or given up on, and the hits, thumbnails and links of the open PDF | `families/pdf/live.rs` (`PdfLive`, held by the window as `PdfShelf`) |
| Which PDF tiles a cache lets go of | `families/pdf/cache.rs` (`evictions`) |
| Drawing, uploading and searching for a PDF stage on a worker | `families/pdf/work.rs` (`PdfTask`, `PdfAnswer`) |
| How the PDF room moves (scroll, drag, pinch, a jump, a hit) | `families/pdf/steer.rs` |
| A key event as a `Press` (the keymap's action for a chord, else the key with at most Shift) | `views/press.rs` |
| The viewer's actions and their default chords | `keys/act.rs` (`Act`), `anyview_core::own_keys` |
| Running a blocking job off the UI thread | `anyview_ui::Workers`, `Work`, `Job::run` (`io/`) |
| What a window asks of the binary | `anyview_ui::HostRequest` (`io/workers.rs`) |
| The viewer's own stylesheet and the token colours of code | `anyview_ui::stylesheet`, `TOKEN_CSS` |
| What lets the root's regions affect each other | `Viewer`'s `step` (`viewer/step.rs`), `viewer/pins.rs`, `viewer/command.rs` |
| A player with its states in the types (tracks, seek and volume exist only once a file is loaded) | `anyview_media::Session` (`Idle`, `Opening`, `Loaded`) |
| One player on the media thread: instructions queued until the file opens, the position, the end of a held-open file, the texture announced | `anyview_media::Driver` (mpv), `FrameSink`; behind the one trait `MediaDriver`, which `BuiltinDriver` (audio, no mpv) also implements |
| Which player a recording gets (mpv, the built-in audio player, or the row that names what would play it) | `media/engine.rs` (`choose`, a pure function of the plugin route and `BuiltinAbility`) |
| The sound card, and a fake one a test drains by hand | `anyview_media::SoundOutput` (`CardOutput`, `SilentOutput`) |
| The player's instructions and news, as data | `anyview_media::MediaCommand`, `MediaEvent` |
| What a player says of a recording (tracks, chapters, tags, whether a picture shows) | `anyview_core::MediaTrack`, `MediaChapter`, `MediaTags`, `VideoPresence` (`media`) |
| Speed, chapter, trim range, bitrate | `anyview_core::Speed`, `ChapterIndex`, `TimeRange`, `Bitrate` (`units`) |
| A recording's facts and tags | `media::MediaPlugins::reading` in the binary: the FFmpeg plugin's rows, else `anyview-peek`'s |
| A recording in the launcher's pane | `anyview_peek::VideoPeek`, `AudioPeek` (pure-Rust parsers, `media/`), drawn by `anyview-peek`'s pane |
| A video's frame in the launcher's pane | `anyview_peek::StillSource`, `Peeking::with_stills` (the host's thumbnail cache; `frames.rs`) |
| What a media export becomes, what it asks of the plugin, and its name | `anyview_media::plan_export`, `ask_of`, `output_path` |
| Which media exports a recording offers | `media::MediaPlugins::offer` (the plugin's greeting and the file's kind), `anyview_ui::MediaOffer` |
| Cutting, copying and converting a recording, with progress and stop | `media::PluginExport` (a pool job asking the FFmpeg plugin), `media::Exports` in the binary |
| The frame on screen, saved | `MediaCommand::Screenshot` on the player that shows it, then `host/media.rs` encodes it as the format asked |
| Which players run, the desktop's one entry and its controls, one source of sound at a time | `anyview_media_host::MediaHub` (`anyview::media::MediaHub`), `AudioFocus` |
| What a desktop control means to a player | `orders_for` (`media/orders.rs`) |
| The now-playing entry built from the player's events, and how often a moving position is published | `media/snapshot.rs` (`Snapshot`) |
| The player's events and instructions as the stage machine's, both ways | `media/map.rs` |
| Starting a player for a window | `anyview_ui::MediaHost`, implemented by `anyview_media_host::PlayerHost` (`anyview::media::PlayerHost`) |
| What a window holds of its player | `anyview_ui::MediaLine`; the news is applied by `MediaShelf` (`families/media/shelf.rs`) |
| Playing with no window | `MediaHub::play_in_background`: it holds the event loop open (`ui_blitz::AppHandle::hold`) while it plays |
| The small window of a recording | `Presentation::Mini`; `WindowTask::Reopen` makes the window again; `WindowStacking` asks the desktop to keep it above |
| The media capsule's controls | `families/media/capsule.rs`, over the toolkit's `CapsuleSlot::Scrub` and `Level` and its `Scrubber` |
| Which capsule slots fit the stage's width | the toolkit's capsule (`ds::components::chrome::capsule`): a family hands it `RankedSlot`s (`.essential()` or `.droppable(rank)`) and the capsule drops the highest rank still showing, a rank at a time, until the rest fits the stage it has measured; the media, PDF and picture capsules rank their slots, the rest are `essentials` |
| The tracks, speed and chapters panel | `families/media/panel.rs` |
| The trim marks an export is cut by | `TrimMarks` (`families/media/live.rs`), set by `MediaOut::Marked` |
| Where a recording is left | `Resume::Media`, put back by `MediaIn::Restore` (told at once, applied by the driver when the file opens) and kept by `views/arrive.rs` |

## 5. The canonical traits

A trait exists where two or more implementations swap or a generic consumer runs over many
(a trait is not for a single implementation). Closed sets stay enums.

```rust
/// The light tier of one format: cheap, no GPU, no player. One implementation per kind.
pub trait Peek: 'static {
    const KIND: FormatKind;
    type Peeked: Clone + PartialEq + Send + 'static;
    type Error: std::error::Error + Send;
    /// Blocking; run on a worker. Bounded by `budget` (bytes read, pixels decoded, time).
    fn peek(src: &Source, sniffed: &Sniffed, budget: &PeekBudget) -> Result<Self::Peeked, Self::Error>;
    fn facts(peeked: &Self::Peeked) -> Facts;
}

/// One format's closed set of exports. The export sheet is generic over it.
pub trait ExportChoice: Clone + PartialEq + 'static {
    type Kind: Word;
    fn kinds() -> &'static [Self::Kind] { Self::Kind::ALL }   // the format pop-up's entries
    fn kind(&self) -> Self::Kind;                            // the pop-up's current entry
    fn default_for(kind: Self::Kind) -> Self;                // options pre-filled
    fn extension(&self) -> ExportExtension;
}
```

`anyview-core` holds no registry and no visitor over `Peek`: it declares the trait and cannot name
its implementations. The light tier's registry (one exhaustive match over `FormatKind`) lives in
`anyview-peek` and the stage registry in `anyview-ui`:

```rust
pub trait Light: Peek<Peeked: Into<Body>, Error: Into<PeekError>> {}   // blanket: every peek here is one
pub trait KindVisitor { type Out; fn visit<P: Light>(self) -> Self::Out; }
pub fn visit<V: KindVisitor>(kind: FormatKind, visitor: V) -> V::Out;  // the one exhaustive match
```

Two traits belong to the back ends, each because a fake swaps for the real thing in tests:
`anyview_text::ByteSource` (read a range of bytes: `FileBytes` on disk, `HeldBytes` in memory) and
`anyview_text::LocalFiles` (read the files a Markdown document refers to: the edge's disk reader, and
a map in a test). `TextLines` and `CodeLines` are generic over the first so a window of lines is
tested without a file.

`Machine` is the toolkit's pure state machine trait (`ui_core::machine`); every viewer region implements it
(section 5a). The viewer's `Stage` is the machine enum of the stage region; the full tier of a family
of formats is the trait `StageView`, named for what it draws:

```rust
pub trait StageView: 'static {
    const FAMILY: StageFamily;
    type Doc: Debug + Send + Sync + 'static;     // what opening makes: the picture on the GPU, the line index
    fn open(ticket: Ticket, src: &Source, sniffed: &Sniffed, link: &OpenPort) -> Result<Self::Doc, OpenError>; // on a worker
    fn facts(doc: &Self::Doc) -> Facts;
    fn tabs(doc: &Self::Doc) -> PanelTabs;
    fn params(doc: &Self::Doc, stage: &Stage, area: Option<Area>) -> StageParams;
    fn stage(doc: &Arc<Self::Doc>, cx: &StageCx) -> Element;                  // the content
    fn slots(doc: &Self::Doc, cx: &StageCx) -> Vec<CapsuleSlot<Command>>;      // the capsule's controls
    fn panel(doc: &Arc<Self::Doc>, tab: PanelTab, cx: &StageCx) -> Option<Element>;
    fn lines(doc: &Arc<Self::Doc>, ticket: Ticket, first: LineIndex, rows: u32) -> Option<Job>; // default None
}
```

The window holds a `LoadedDoc` (an `Arc<dyn DocView>` made by `LoadedDoc::of::<S>`), so drawing needs no
match on the family. `visit(kind, FamilyVisitor)` in `families/registry.rs` is the one exhaustive match over
`FormatKind` for the full tier: every kind maps to a view, and the kinds the full tier does not show yet
map to `PeekOnlyStageView` (facts, a real view). `anyview_core::stage_support` says the same in
the core's table, and a test holds the two equal. `Workers` (`io/workers.rs`) is the one seam to the
binary's pool: `fn submit(&self, work: Work)`.

## 5b. Threads

The binary owns every thread; libraries never spawn, with one exception: `anyview-media-host` starts the
media thread of each player, through `anyview-runtime`'s `Actor`. Back-end crates expose `Backend::run` and
their work items and nothing else.

| Thread | Owner | Runs |
| --- | --- | --- |
| `anyview-watch` | `host::Watcher` | the file watcher's burst settling: it owns the one `notify` instance's events and calls `Edge::changed` from here |
| UI | the window (`ui-blitz`) | the machines, the views, `TextureLayer`, Markdown and HTML layout; never blocks |
| workers, `PoolSize::from_cores(cores)` (cores minus one, at least one) | `runtime::Pool` | back-end jobs, visible-lane first, and media exports (`media::Exports`) |
| `anyview-media` (one per recording that plays) | `anyview-media-host`, on `runtime::Actor` | the media player (mpv's `Driver` or the built-in `BuiltinDriver`): built, polled and commanded only there; the built-in one decodes there, whenever the sound card's wake or an instruction brings a turn |
| (cpal's) | the sound card's callback | drains `anyview_media::Pipe` into the card and wakes the actor as it runs low or time passes; it decodes nothing and takes one short lock. `SilentOutput` (`ANYVIEW_AUDIO_OUTPUT=null`) is a thread of ours that drains the same pipe at the recording's pace |
| (none: plugin calls) | the worker that makes them | `PluginRunner` calls block their worker and poll the plugin's pipe, so they spawn no thread of their own; a plugin is a child process, killed when its call ends |
| async runtime | the binary's tokio runtime (`program::start`: one worker, `anyview-platform`) | `anyview-platform` (D-Bus, MPRIS) and the host's tasks (`host::Desktop`); blocking work among them runs on its blocking pool |

`ui-blitz` keeps a process-wide tokio runtime of its own (two workers, entered by `launch`) for the design
system's portal watch and timers; the binary's is a second one, started before the window so the instance can
be claimed first. A window's results reach its UI task through the `Edge`'s reply channel, whose waker is the
task's; the runtime's `Mailbox` carries only how each job ended, for the report of one that panicked
(`seam`).

The contract, in order of a job's life: a machine output becomes `Runner::submit(lane, ticket, doc,
job, deadline)`, which returns a `JobHandle` (the ticket and the job's `Stop`). A worker skips a
job whose `Stop` was raised or whose deadline passed before it started (`JobOutcome::Skipped`),
otherwise runs `B::run(&doc, &mut worker, job, &stop)` with the worker's own scratch (made once per
thread by the runner's `make_worker`, rebuilt after a panic). The result, `Ticketed<JobOutcome<Done>>`,
goes through the runner's `into_input` to the `Outbox`; the first post after a drain calls the
`UiWaker`, and the UI thread `drain`s the `Mailbox` and feeds each message to its machine, which
drops a stale `Ticket`. The runtime delivers every ticket and filters none. A panic in a job is a
`JobOutcome::Panicked` with the message, never a dead worker. `Stop` carries a flag and an optional
deadline; this crate reads no clock, so a back end asks `stopped_at(now)` with its own `Instant::now()`,
or reads `deadline()` for a limit of its own, or hands `flag()` to a back end whose own stop polls a flag. Dropping the `Pool` discards what is queued, lets running
jobs finish and joins the workers.

An actor owns an object that cannot be shared. `Actor::spawn` runs `make(ActorWake)` on the new
thread, so the object is built there and may be `!Send`; commands arrive through `Actor::send`, the
object's own callback calls `ActorWake::wake` (coalesced) and the body's `woken` polls it; events
go out through an `Outbox`. The player runs this way, one actor per recording that plays (a window's
or a background session's): `anyview-media-host`'s actor owns a `MediaDriver` (mpv's `Driver`, or the built-in `BuiltinDriver`
when there is no mpv and the file is audio), so `poll` is only ever
called on its thread (`crates/anyview-app/tests/media_thread.rs` checks that, FINDINGS). The window holds a
`MediaLine` to it: commands go in without blocking, the news comes back through the actor's mailbox, and the
window is woken by a `Done::Media` on its own reply channel (a wake that comes before the document has
landed is not lost: the line keeps what it has and the landing drains it). The picture is written into the
window's `TextureHandle` by the media thread itself, which then asks for a redraw; no frame passes through the
UI thread. Transcodes are pool jobs (`media::Exports`, a `Runner` over `ExportBackend` with a `JobHandle` to stop one).

## 5a. Machines

Each is a `ui_core::machine::Machine`: `step(self, In, Stamp, &Params) -> (Self, Vec<Out>)` and
`wake(&self) -> Option<Stamp>`. A state is an enum whose variants hold only that state's data; an
input a state ignores is listed by name; time arrives as a `Stamp`. A machine that waits on the
clock holds the instant it waits for in the state (`wake` takes no params), so a setting that
changes applies from the next step. Only the chrome keeps a timer; every other `wake` is `None`.

| Machine | States | Notable inputs | Outputs |
| --- | --- | --- | --- |
| `Chrome` | `Hidden`, `Revealing`, `Shown`, `Pinned { by: PinReasons }`, `Hiding` | `PointerMoved(Zone)`, `PointerLeft`, `Pin`, `Unpin`, `Elapsed` | `Fade { to, over }` |
| `Panel` | `Hidden`, `Shown { tab }` | `Toggle`, `Choose`, `Close`, `TabsChanged` | `Show(tab)`, `Hide` (the root adds `PanelSaid` when the person was the cause) |
| `Palette` (the toolkit's `PaletteState`, with the scope beside it in `Viewer`) | `Closed`, `Open { query, selection }` | `Open`, `OpenFind`, `ToFind`, `Typed`, `Move`, `Pick`, `Enter`, `Close` | `Opened`, `Closed`, `Run(Command)` |
| `ContextMenu` | `Closed`, `Open { at }` | `Open(Spot)`, `OpenAtCentre`, `Pick`, `Close` | `Run(ContextPick)` |
| `Sheet` | `Closed`, `Export { draft }`, `ConfirmTrash`, `Rename { name }` | `OpenExport`, `AskTrash`, `AskRename`, `PickKind`, `Change`, `Typed`, `Confirm`, `Cancel` | `Opened`, `Closed`, `Export`, `Trash`, `Rename` |
| `Navigate` | `Idle`, `Walking { sequence, heading }` | `Start`, `Next`, `Previous`, `First`, `Last`, `Gone`, `Leave` | `Open(path)`, `Preload(neighbours)` |
| `Presentation` | `Window`, `Peek`, `Mini`, `Background`, `Pane` (a pane never becomes another) | `ToWindow`, `ToMini` | `Become(presentation)` |
| `Load` | `Idle`, `Probing`, `Peeking { frame }`, `Opening`, `Ready`, `Failed { reason }`, each with its `Ticket` | `Begin`, `Probed`, `Peeked`, `PeekFailed`, `Opened`, `Failed` | `Probe`, `Peek`, `Open`, `Cancel`, `UseStage`, `ShowFirstFrame`, `ShowFull` |
| `RasterStage` | `Fitted`, `Zoomed`, `Panning`; an `Animation` (`Still`, `Playing { due }`, `Paused`, `Ended`) rides in each; `wake()` is the playing frame's `due` | `ZoomStep`, `SetZoom`, `DoubleClick`, `PanStart`/`PanBy`/`PanEnd`, `Rotate`, `Restore`, `Animated`, `TogglePlayback`, `StepFrame`, `Elapsed` | `Remember`, `Turned`, `ShowFrame` |
| `PdfStage` | `Reading`, `Finding { query, hits }`, `Jumping { target }` | `Scroll`, `SetZoom`, `Find`, `Results`, `NextHit`, `GoTo`, `NextPage`, `Arrived`, `Restore` | `Remember`, `ScrollTo`, `Find(..)` |
| `OutlineFold` (a PDF's Contents tab; `stage/pdf/outline.rs`, params `OutlineShape`, the depth of each bookmark) | the folded bookmarks and the cursor's bookmark | `Toggle` (a triangle), `Select`, `Move` (a `RowStep` over the bookmarks in view), `Fold` (Left: fold an open branch, else step out to its parent), `Unfold` (Right: unfold a folded branch, else step into it) | none |
| `MediaStage` | `Opening`, `Playing`, `Paused`, `Scrubbing { resume }`, `Ended`, `Failed` | `Player(PlayerEvent)`, `Position`, `Toggle`, `Seek*`, `Scrub*`, `SetVolume`, `SetSpeed`, `StepSpeed`, `Select`, `CycleTrack`, `StepChapter`, `GoToChapter`, `Mark`, `Restore` | `Command(PlayerCommand)`, `Buffering`, `VolumeChanged`, `TracksChanged`, `Marked` |
| `TableStage` | `Browsing { sheet, sort }`, `Selected { sheet, row, sort }`; the row is a position in the order the sort gives, and `sort` is a `ColumnSort` (the file is never reordered; `anyview_machines::sorted_rows` makes the order, on a worker as `Job::Sort`, and `is_numeric` types a column) | `NextSheet`, `PreviousSheet`, `ChooseSheet` (a new sheet drops the cursor and the sort), `Select`, `Move`, `PressHeader` (ascending, descending, none; drops the cursor), `Deselect` | none |
| `TreeStage` | `Browsing { open }`, `Selected { open, row }` | `Toggle`, `Open`, `Close`, `CollapseAll`, `Select`, `Deselect` | none |
| `TextStage` | `Reading`, `Finding { query, hits }` | `Scroll`, `Step` (a line, a page, the start, the end), `Find`, `Results`, `NextHit`, `ToggleSource`, `ToggleWrap`, `Restore` | `Remember`, `ScrollTo`, `Show(view)`, `Find(..)` |
| `Stage` | `NoStage`, `Raster`, `Pdf`, `Media`, `Text`, `Table`, `Tree` | one family's input each | each family's output, lifted |
| `Viewer` | one state per region above | `Open`, `Reload` (a changed file: the stage stays), `Dropped` (the first file opens, and the walk ends; one's folder or the several are the list. `begin`, which every different file goes through, is what cancels a sheet, closes the palette and the context menu, and gives the stage, a held Space, the crop tool and the picture's unsaved edits back; the pointer tool and the side panel stay. A picture with unsaved edits is never left by it directly: `Open`, `Dropped`, `Chosen`, an arrow key and ⌘W go through `leaving`, which asks Save, Don't Save or Cancel first and, on Save, goes on once the saved file has been read again; `CloseRequested`, which the window sends when its frame's close button or the compositor's close is used with changes unsaved (`use_close_request` answers Keep, and a clean window answers Close), goes through `leaving` the same way; the app closes a window itself through its `WindowHandle`, which is never put to that request), `Chosen` (the same, once the file chooser ends, with no files when it was cancelled; one chooser is asked for at a time), `StartAs` (the window was opened in a presentation: nothing is asked of the host), a region's input, `Run` (a command from a control the window drew), `Key` | each region's output, lifted; `Probe`, `Reload`, `ListFolder`, `Run`, `PickFile`, `CloseWindow` |

**Why the machines are a crate of their own.** The machines are the part that must stay pure, and
they are: they name only `anyview-core`, `ui-core` and `keymap`, which Cargo enforces, and the script
checks every source file and the absence of Dioxus from the tree. A second consumer (temor) wants the
machines (`chrome`, `navigate`, `palette`, `load`, `keys`) without compiling a window, so they are
`anyview-machines`; `anyview-ui` is the edge: `io`, `families` and `views` carry out what the machines
say and draw it. The module list above is the boundary: the modules before `io` are the machines.
`anyview-ui` names Blitz, vello and anyrender through `ui-blitz`, which is why the root `Cargo.toml`
carries the toolkit's `[patch]` sections.

**The pane.** `anyview-pane` is the viewer drawn in a region of another Bardo app's window
(`Presentation::Pane`; the first host is temor). It is the window without the window, by a switch in the
machines and the one view that draws them, not a fork:

- *Drawn:* the file, the capsule (when the pointer is over the pane), the sidebar (a layer over the file when
  the pane is under 480 logical pixels wide) and the context menu. `PaneChrome` takes the capsule and the panel
  away. *Not drawn:* the titlebar, the traffic lights, the welcome window, sheets, the palette and file drop. The
  close-request hook is not registered (the pane has no window of its own to close), and the viewer's actions are
  not declared on the host's keymap.
- *Keys:* `keys::route` takes a `Chords` flag in `Regions`; `Chords::None` (a pane) sends every action to
  `Route::Swallowed`, and the window reads plain keys only (`press_of` does not ask the keymap), so the host keeps
  every Ctrl, Alt or Super chord. With `focused` false the root handles and consumes no key. Esc undoes the
  innermost thing (the context menu, then what the stage has open) and then `ViewerOut::Unfocus`
  reaches the host as `PaneRequest::Unfocus`; it never closes the pane.
- *Sheets and the palette are machine-level no-ops in a pane* (`viewer/region.rs` `sheet`, `viewer/step.rs`
  `palette`), so no command can open one that is not drawn. What would have asked a question is handed over:
  `file_action` turns every file action into `ViewerOut::Run`, which the host hears as
  `PaneRequest::File(FileRequest::Run(..))` and carries out or declines. A pane is read-only: its access is
  `ReadOnly`, a text is not editable, no picture edit is offered, and Find is not listed (the host's ⌘F opens a find mode in its own palette, below).
- *Requests:* `PaneRequest::from_host` is the one total function from `HostRequest`; the mapping table is
  in the module and tested by `tests/pane/mapping.rs`, which fails to compile when a request is added without a row.
- *Commands:* the host makes a `PaneHandle` (`use_pane_handle`) and passes it as the pane's `handle`. The window
  publishes the unranked command list (the rows the palette would show for an empty query) into the handle's
  link and serves a runner that sends `ViewerIn::Run`, the path a palette row and a context-menu row take.
  `PaneHandle::commands()` is a `PaletteGroup<PaneCommand>` (one group titled with the file's name, each row with
  its keys) for the host's own `CommandPalette`; `run` is the pick. The host owns the handle (as it owns a toolkit
  `EditHandle`) because its palette is the pane's sibling, and a handle it already holds can be read in any render.
- *Find:* the link also holds a finder and the find's hits. The window serves a finder that turns a query into the
  stage's own `find_input` (an empty one, or `None`, into `dismissal` while a find is up) and sends it as
  `ViewerIn::Stage`, the input `find_synced` sends for the window's palette, so text and PDF search by the same
  stage machines and the file marks its hits; the palette stays closed. While a find is up in a pane the window
  computes the family's `hit_lines` and publishes them with the count; `PaneLink::hits(HitList)` builds rows from
  them with the palette's `hit_row` (`Command::FindHit(i)`, then `ShowAllHits` for `Brief`), and `PaneHandle::hits`
  groups them as "In This File". Running a `FindHit` row is the ordinary `ViewerIn::Run`. The host drives it:
  `find(query)`, `hits(list)`, `run(row)`, `end_find()`; the host's ⌘F and its palette's mode are its own.
- *Edge:* `PaneEdge::new(workers, seams)` takes the host's `anyview_ui::Seams` (re-exported by the pane crate);
  `PaneEdge::portable(workers)` is `new` with every seam absent and `PlatformAbilities::NONE`. The pane-only
  builders are `with_store`, `with_clock` and `with_player`; the store goes in as resume source and keeper
  whatever the order. Two edges are equal when they are the same value. `PaneRequest` and `FileRequest` are
  `#[non_exhaustive]`, so a host ends its `match` with an arm that ignores what it does not know. The pane owns the
  request handler (a channel into a task that calls the host's `on_request`), so the `Edge` is built inside the pane.
- *A recording* in a pane is sent to the host as `PaneRequest::OpenElsewhere` until the player is extracted from
  the binary (`PlayerHost`, `MediaHub`); the stage shows its facts meanwhile.

**Threads.** The library never spawns one. A window hands each blocking job to `Workers` (the binary's
one bounded pool) as a `Work`; a worker calls `Work::run`, and the `Done` it makes goes through the
`Reply` into the window's mailbox, where a task turns it into a machine input carrying the load's
`Ticket`. A decoded picture is uploaded into the window's `TextureHandle` by the worker itself, so
pixels never pass through the UI thread; a window of lines is read and highlighted on a worker and the
UI holds only the lines it returned. `Backend` and `Stop` are `anyview_core::work`, re-exported from `io`, the contract of the shared work
module.

**Behaviours over time.** The window keeps what workers made on its `Shelf` (signals), and each of these is a
machine input or a worker job, never a decision of a view.

- *First frame.* A family whose `StageView::FLOW` is `PeekThenOpen` gets `Job::Peek` beside `Job::Open`; a
  result that comes back is shown only while the full open has not (`Shelf::shown`), and the load machine's
  `Peeking` state counts it. A picture's first frame is the host's thumbnail when `StillSource` has one
  (shown in the box `declared_size` says the picture will fill), otherwise the first frame of a GIF or WebP or a
  drawn-small SVG; a large text's is its first 256 KiB.
- *Neighbours.* Each `Navigate` move says `Preload(neighbours)`; the window opens those two files on the
  `WorkLane::Preload` lane into textures of their own (`Job::Preload`) and keeps the file it just left as it was
  left. Arriving at a held file shows it with no probe and no open, and reads its stamp (`Job::Stat`) to see that
  it is still current.
- *Resume.* `Job::Probe` asks the host's `ResumeSource` for where the file was left (`Opened::resume`); after the
  load machine installs the stage, `Stage::restoring` turns it into the stage's own `Restore` input. Every
  settled gesture says `HostRequest::Remember`, which is how the host keeps it.
- *Access.* `Job::Probe` also asks the host's `FileLocks` whether the file takes a save in place
  (`Opened::access`); a file that refuses one has its picture edits, Revert To and page edits left out of
  the palette's commands, so the palette, the context menu and the keys all stop offering them.
- *Reload.* The host says a file changed (`Edge::changed`); the window reads its stamp and, if `freshness` says it
  differs from the one opened, sends `ViewerIn::Reload`. The root probes again with the stage left in place, a
  probe of the same family keeps it, and what is on screen stays until the new copy lands. The window asks the
  host to watch the shown file (`HostRequest::Watch`, replaced by the next); the watcher itself is the binary's,
  so no crate here names `notify`.
- *Drop.* The window is a drop target (`ds::file_drop`); `ViewerIn::Dropped` opens the first file, ends the walk,
  and asks for the folder as the new list (`ViewerOut::ListFolder`, answered through `folder_sequence`).
- *Animation.* An open that finds frames uploads each into a texture of its own; the stage machine's `Animation`
  says which is on screen and when it is due: `wake()` names the due time and the root's `Elapsed` advances
  the frame, reading the frame delays, the runs the file asks for and the desktop's reduced-motion answer
  from `RasterParams` (`Motion::Reduced` opens it paused). Space plays or pauses, `,` and `.` step a frame
  and pause. After the last run the animation holds on its last frame (`Ended`); Space plays it again. Frame
  delays at or under 10 ms are shown as 100 ms. The frames of one animation are held whole up to 256 MiB of
  RGBA8; past that the file opens as its first frame with a "too large to play" note in the Info tab. The
  export sheet and the saved copy of an animation use its first frame, and rotate and flip decline it.

**The PDF stage.** The stage machine holds the page at the top, how far down it and the zoom; the view
(`families/pdf`) holds what those point at, in a `PdfShelf` the window makes once. Each frame the view works
out the room's place in the stack of pages (`scene.rs`), asks `anyview-pdf`'s scheduler for the tiles it
shows and a margin of them, and submits the ones not held as `Job::Pdf` batches, visible before preload.
A worker draws a batch with `PdfBackend` and uploads each tile into a `TextureHandle` itself
(`work.rs`); the window turns the `Done::Pdf` into `PdfLive::received`, which holds the handle under a byte
budget, and the page boxes draw it as a `TextureLayer`. A search is a job too, and its answer is the
machine's `PdfIn::Results`. What the machine's outputs ask (scroll here, show this hit, search for this) is
left in `PdfLive::wants` for the view to carry out, because only the view knows the layout.

**The media stage.** The stage machine holds where playback is (`Playing`, `Paused`, `Scrubbing`, `Ended`)
and speaks to the player in `PlayerCommand`s; the window holds what the player last reported (position, volume,
speed, tracks, chapters, whether a picture shows, trim marks) in a `MediaShelf`, and the capsule, the
panel and the stage read it. A recording opens by starting a player (`Job::Open` calls `MediaHost::start`
through the `OpenPort`; a preload's link has none, so a neighbour never plays). The player's news arrives
as `Done::Media`, the window drains its `MediaLine` and feeds each piece to the machine as an input (the
position, the events) or to the shelf (the lists), and what the machine asks goes out through
`MediaLine::send`; the stage tells the player the size of the room (`MediaLine::resize`) whenever it
changes, since the player draws the picture into a texture of exactly that size. The capsule is
the toolkit's, with its `Scrub` and `Level` slots: a drag on the progress bar is `ScrubStart`, `ScrubTo` and
`ScrubEnd` (the toolkit's `Scrubber` captures the pointer, so the drag goes on outside the bar), and Esc cancels
it. A place left (`Resume::Media`) is put back by `MediaIn::Restore`, which the view sends when the
document lands, and a place the person is at is kept by the window as it moves.

Keys are actions, not modifiers. The window never asks which modifier is held: the toolkit's `Keys` (`keymap`'s
keymap, which follows the system's own shortcut settings and the platform's conventions) says what a chord
means, and `views/press.rs` turns a key event into a `Press`, either `Press::Act(Act)` (the action the keymap
resolved, when the viewer answers it) or `Press::Key(Shortcut)` (a key with at most Shift: letters, arrows,
Space, Esc, Enter, Tab). `Act` is the viewer's vocabulary: the standard actions it answers (Find, Find Next,
Find Previous, Close, Open, Save, Undo, Redo, Bigger as zoom in, Smaller as zoom out; Print, Reveal, Copy,
Save As and Move to Trash through `FileAction`) and its own, declared once per window with a `Primary+…` default chord
(`keys/act.rs`; the file actions' own rows come from `anyview_core::own_keys`): the palette (⌘K), Info (⌘I,
the chord the viewer forgoes Italic for), Zoom to Fit (⌘0), Actual Size (⌥⌘0), Done (⌘Return), Move Page (⇧⌘↑,
⇧⌘↓), Next and Previous Sheet (⌘PageDown, ⌘PageUp), Copy Path, Duplicate, Export and Rotate. Delete Page has no
chord, as in Preview (⇧⌘⌫ is the standard Empty Trash): the palette lists it. Copy and
Move to Trash go to the stage first: with rows picked in an edited table or tree they copy or delete the rows. The viewer forgoes the standard Italic (it never styles text). Each row is added to a growing registration (an app's registration replaces its earlier one) and a refused row is left out, so a chord the system keeps for itself leaves that action unbound
and no other. A text field has the focus in `Context::TextEntry`, where the keymap keeps the typing keys
for the field.

Key routing is `route(press, Regions) -> Route`, not a machine: a sheet, then the palette, then the
context menu, then the global actions (the palette, Info, Close, Open, Save, Undo, Redo, the Menu key and ⇧F10,
Esc), then the stage, then navigation, then the chrome. A sheet, the palette and an open context menu take every
press, so a press that means nothing to one is `Swallowed` (the menu's own arrows, Enter and letters are the toolkit's
`Menu`, which has the keyboard while it is up; the window leaves those keys to it, and Esc closes it).
Esc undoes the innermost thing: what the stage has open, then a quick look; it never hides the sidebar, as in Preview, whose Toggle Sidebar (⌃⌘S, F9 on a CUA desktop; `Act::ToggleSidebar`, the standard action) and palette row "Show/Hide Sidebar" (`Command::ToggleSidebar`) do. A bare toggle opens it on the view it was last on (`Viewer::panel_last`), and the person's own word on it (`ViewerOut::PanelSaid`, never the file changing under it) is what the window keeps. The Menu
key and ⇧F10 (read as `ShortcutKey::ContextMenu` by `views/press.rs`) open the context menu at the
middle of the content. `StageCommand` has two tables: the actions that mean a command (`CHORDS`) and the
plain keys (`KEYS`); the palette draws a command's action as the keymap binds it, else its plain key. A file
action's chord that no region claims runs as the palette's row does (`Act::File`). Duplicate's chord is also
Don't Save in the question about unsaved changes, as in a Mac's dialogs.

The right-click menu is the palette's command list under a Mac's grouping, so the menu, the palette
and the shortcuts cannot drift: `views/session/` builds the one `commands` list (with what the
file allows: playback, the edit offer, `FileAccess`), `context::entries` picks the rows a context
menu shows from it, and a row is run by the same `run` a palette row is. A secondary click on the
content (not on the capsule or the titlebar) sends `ContextIn::Open` with the pointer; the menu
opens only over a file that is showing and no sheet or palette. A pick runs at once, but the menu
stays in the state until the toolkit's fade ends and it sends `Close`. The window with no file has no
context menu.

A picture's edits (a turn, a mirror, a cut, a new size) are not saved as they are made. They wait in
`Viewer::picture` (`PictureEdits`) as one `Adjust` over the picture as it was opened, with the steps
that can be taken back, and the stage draws the kept part turned and mirrored from the original
texture (`families/raster/view.rs`: the box is rotated and `scaleX(-1)`, the texels are the cut). The
crop tool is the third `Tool` (Select, Pan, Crop; the titlebar draws Pan and Crop as icon toggle buttons in one
`IconButtonGroup`, Select being none pressed, and Crop is offered only where the file takes a save with
changes, `PictureEditing`; a text file's Source toggle and the PDF markup dock's tools are icon buttons the same way): choosing it draws the rectangle (`families/raster/crop.rs`), a press takes
hold of the grip nearest it, Enter cuts to it and Esc drops it, and `viewer/picture.rs`
(`crop_synced`) keeps the tool and the rectangle agreeing whichever moved. ⌘S asks the host to write
`Edit::Adjust` through the same pipeline a turn always used (original kept first, atomic write, Revert
To); a save that loses something asks first, and a picture that cannot be written offers the Export
dialog instead. The title bar's edited dot is `PictureEdits::is_edited`. Leaving the picture asks
(`sheet/picture.rs`, `views/unsaved.rs`).

Hits of a find live with whoever searched (a document can have thousands): the stages hold the
hit count and a cursor, and ask for a hit to be shown by index. How a find matches is not the
stage's: `Viewer::find_options` (`FindOptions`) is kept for the window, so Match Case and Whole Words
stay across finds and files. The palette lists them as `Command::FindOption` rows, checked, under
"Options" between a find's hits and the commands, when there are hits to narrow or an option to undo;
`run` switches the option and searches again through `searched`, as typing does. The edge reads the
options from the machine when a stage's `FindOut::Search` reaches it and hands them to the job
(`Job::Search`, `PdfAsk::Search`); an answer carries the options it was made with and is dropped when they
are no longer the window's (the stage's own check is of the query alone). The root couples regions in three
places only: a file starting to load (the stage goes, a new ticket is issued), a palette command
(which region it belongs to), and the chrome's derived pins (a sheet, the palette or the
context menu open, media paused).

## 6. Recipes

**Add a kind of file.**
1. Add the variant to `FormatKind` (`kind/mod.rs`) and its row in `profile/table.rs`.
2. If it has formats, add a family enum implementing `Family` (`kind/<family>.rs`), a `FormatDetail`
   variant, and its lookup in `sniff/extension.rs`.
3. Add its cases to `sniff/tests.rs` and `profile/tests.rs`.

**Add a format to a family.** Add the variant with its extensions and MIME type in the family's
file; its `the_table_is_well_formed` test checks them.

**Add an action.** Add the variant to `FileAction` and its reach and binding in `action/spec.rs`;
list it in `profile/table.rs` for the kinds that offer it; extend the tables in `action/tests.rs`.
A binding that means what a standard action means uses `Binding::Standard`.

**Add a format's export.** Write its enum and its `Kind` enum in `export/<format>.rs`, implement
`ExportChoice`, and add it to the contract test in `export/tests.rs`. Name its output in
`ExportJob` payloads only if no existing job covers it.

**Add a peek.** Implement `Peek` in the back-end crate that owns the format (`anyview-image` for
images, `anyview-text` for text, code, Markdown, tables and trees) and add its arm to the registry
in `anyview-peek`, with a `From<Peeked> for Body` (a new variant of `Body` if it draws something new,
and its view in `pane`). A kind whose back end lands replaces its `FactsPeek` marker's arm with the
real type. A peek reads from the file by its `Source`, stays inside the `PeekBudget`, and
reports a count as a `Tally` when it saw only the start.

**Add a machine.** A directory in `anyview-machines` with `model.rs`, `step.rs` and `tests.rs`: an enum of
states, each variant holding only its data; `impl Machine` with an outer match on the state and an
inner one on the input, no `_` arm; a `const CASES` table of name, state, input, time, state after,
outputs; and, if it keeps a timer, a test that steps `Elapsed` at each `wake()` (`testing::settle`).
Add its region to `Viewer` and its keys to `route` if it takes any.

## 7. Tests

Pure functions get one `const CASES` table and one loop, each row named, so a failure names the
row. Stored types (`Resume`, `FileAction`, `Zoom`, `Edit`, `FilePath`, …) have a round-trip test
against the exact JSON, and a stored `Word` enum is checked against its serde form with
`ui_core::testing::word_matches_serde`. Fixtures are small byte literals of real file signatures,
in the test that uses them; where a decoder needs a real file, a fixture under
`crates/<crate>/tests/fixtures/` (each under 50 KB; those of a format whose reader moved to bardo are in `fixtures/<that crate>/`) is loaded through the crate's `tests/<name>/support/mod.rs`, which
builds the `Source` and sniffs it the way the viewer does (`anyview-peek` reuses the image and text
fixtures and adds one PDF). The pane is checked three ways: server-side renders linted against the
toolkit's stylesheet and markup lint, and a
real Blitz document through `ui-harness`, with a hybrid-painter test that reads the picture's pixels back
and skips where no GPU adapter opens. A `Peek` fake in `peek/tests.rs` shows how a generic consumer drives the
trait.

## 7b. Testing the binary

The command line, the routing of requests and the platform tasks are table tests and `#[tokio::test]`s over the
platform's fakes (`FakeInstance`, `FakeApps`, `FakeReveal`, `FakeShare`, `FakePrinter`) and a recording `Trash`:
no bus, no desktop, no real trash. `Env::isolated` stands in where the real `DbusInstance` must report that
there is no bus. `crates/anyview-app/tests/anyview/open_image.rs` runs a window's real root under `ui_harness`
with the runtime's pool and a desktop of fakes, opens a picture, reads back the pixels it drew and the history
file it wrote. `tests/launch.rs` holds the launch budget (ignored; FINDINGS, "The launch budget"). The media tests use the real
player on `anyview-media`'s fixtures with `ao=null` and a device with no window: `tests/anyview/media_hub.rs` (a window's
session, the desktop's entry and its controls, a session with no window, the exports and the frame),
`tests/anyview/mpris_bus.rs` (the real `MprisSession` on a private bus), `tests/media_thread.rs` (the thread the
player is polled on); they skip, saying so, where there is no graphics adapter or no `dbus-daemon`. The
fake desktop's `FakeMediaSession` has a clonable `FakeMediaHandle` to read what was published and press a
control once the session is given to the hub.

## 7a. Testing the views

The window is tested through `ui_harness` on the virtual clock (`crates/anyview-ui/tests/ui/viewer_window.rs`):
the pointer brings the chrome and rest takes it away, ⌘K lists the shared actions, the arrow keys walk the
folder; the PDF window is driven the same way (`tests/ui/pdf_window.rs`): the fixture is the one
`anyview-pdf`'s tests build in memory (`#[path]`-included, not copied), its tiles are real textures on the
harness's hybrid painter, ⌘F with the next hit moves the page, and the pixels it draws are saved when
`ANYVIEW_SHOTS` is set. Workers there run each job where it is submitted, so a result is in the mailbox by the time the
harness looks (`tests/ui/support/mod.rs`). A view component's SSR markup, the viewer's stylesheet and the
markup the harness renders go through `ui_lint`. Behaviour over time (`tests/ui/behaviour.rs`, `text_stage.rs`,
`animation.rs`) wires a window to a `Gate` that holds the jobs of chosen kinds until the test lets them go and logs
every job with its lane, a `Memory` that stands for the host's store (it hears the window's requests and answers its
reads), and the host's small pictures (`tests/ui/support/mod.rs`), so a first frame is seen while the open is still
out and a result for a file left behind is released late. The media window is driven the same way (`tests/ui/media_window.rs`) with a scripted player (`tests/ui/support/player.rs`:
a `MediaHost` that records what the window sends and says what the test makes it say, and uploads a gradient
for the picture). The registry has a test that every `FormatKind` is mapped
and agrees with `stage_support`. `ANYVIEW_SHOTS=<dir>` makes the window tests save a PNG of what they drew.

## 7d. Appearance

The one desktop appearance (`bardo/appearance.toml`, the settings portal) is read and watched by the binary alone:
`host/appearance.rs` (`Appearances::follow`) loads `ui_settings::AppearanceFile` from a `Store` rooted at
`env.dirs.config`, starts `SystemPrefsWatch`, and publishes each settled change as a `Look` through a
`LookSender` (`anyview-ui`'s `LookFeed::new`, std only, no runtime in the type). Every window gets the `LookFeed` as a root context; `ViewerApp` follows it (a window
with none keeps `Launch.look`). `anyview-ui` holds `Look` as plain data and does not name `ui-settings`. The program
never writes the file and keeps none of its own. The host (`ui-blitz`) calls `follow_root` per frame, so a scheme
switch repaints text; the viewer runs no frame loop of its own.

The look is customizable (the toolkit customization design section 7). The same `Look` carries `styles` (the chosen look
Extension's sheet from `ui_extensions::look::stylesheet_for`, `~/.config/bardo/style.css` and
`~/.config/anyview/style.css`, with `StyleHomes` set to each sheet's own folder) and `custom_styles` (`appearance.custom_styles`,
forced `Off` while the crash guard has the styles off). `host/appearance/styling.rs` reads them: the two `style.css`
files are watched like the appearance file; the look's sheet is read when `appearance.look` changes. `ViewerApp`, `PaneApp` (when it is its
own `Ds` root) and `WelcomeApp` pass them to `Ds { styles, custom_styles }`; a pane that takes the host's tokens takes the host's styles. The crash
guard (`ui_blitz::StylesGuard`) is the process's, begun once by the host and carried in `Look.rescue`; each window's
`StylesWatch` calls `use_styles_guard` and shows `StylesOffNotice` ("Turn On Again") when the guard started without the styles.
The viewer publishes no selector table yet: its parts are `viewer-` classes, and a published part must start with `anyview-`.

## 7c. Packaging (`dist/`)

`dist/org.bardo.Anyview.desktop` is the desktop entry (`Exec=anyview %U`, and no `DBusActivatable` line: neither
bus name serves `org.freedesktop.Application`). Its `X-Bardo-BusNames` (`org.bardo.Anyview1;org.bardo.Anyview;`) and
`X-Bardo-IntentsApp` (`org.bardo.Anyview`) are the identity the shell reads through ui-helpers' `AppIdentity`. Its `MimeType` line is
`anyview_core::opened_mimes()`: the media types of the kinds with `StageSupport::Stage`, the one kind-to-MIME
map; `crates/anyview-core/tests/anyview-core/dist.rs` fails if the line drifts. `%U` hands the viewer `file://` URIs, which
`cli/parse.rs` decodes (another scheme or host is `CliError::NotLocal`). `dist/install.sh` and
`dist/uninstall.sh` (sharing `dist/lib.sh`; install records a receipt, uninstall removes only what it names) take `--dry-run` and `--prefix`, honour `DESTDIR`, and install the
binary, the entry, the service file (Exec rewritten to the installed binary) and the icons from
`$ICON_DIR/<px>.png` (default `assets/icons`); `--set-default` is opt-in; every plugin installs by default (`--without-plugin NAME` and `--no-plugins` leave them out; `--with-plugin` is an ignored
leftover; section 2m). A plugin whose tool is missing is still installed, since it greets the viewer with nothing on offer
until the tool is there. The mpv plugin is skipped with one warning, and the rest installs, when there is no git, network or build; with no `mpv` it still installs, naming `/usr/bin/mpv` (a warning says so), so the plugin works the moment mpv is installed. The helpers file `dist/helpers/anyview.toml` installs to `<prefix>/share/bardo/helpers/anyview.toml`. The mpv plugin's manifest template is
`dist/extensions/org.bardo.anyview.Mpv.toml.in`: `mpv` is the one found on the search path at install time (or `--mpv`) and the
C plugin is installed as `<prefix>/libexec/anyview/mpv-wgpu-cplugin.so`. `dev/install-test.sh` (also run by
`cargo test -p anyview-core --test anyview-core dist::`) runs both in a scratch HOME with shimmed registration tools and a shim `cargo`, and fetches mpv-wgpu only from a local repository.

## 8. Repo rules

- **Effect boundary** (`scripts/check-boundary.sh`): the tables in section 1. A pure crate that
  seems to need an effect returns a description of it to its caller.
- **Gate:**

  ```bash
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  cargo test --workspace
  ./scripts/check-boundary.sh
  cargo deny check licenses
  bash dev/install-test.sh
  bash dev/no-linked-codecs.sh        # after cargo build -p anyview: ldd shows no libmpv, no libav*
  ```

  Nothing in the workspace links libmpv or libav, so building needs neither (no `libmpv-dev`, no
  `libavcodec-dev`, no libclang for bindgen). The tests that play need the programs a person has: an `mpv` (`MPV_WGPU_MPV`,
  else the first on the search path) and mpv-wgpu's C plugin (`MPV_WGPU_CPLUGIN`, built with `cargo build -p
  mpv-wgpu-cplugin --release` in an mpv-wgpu checkout); the tests of the plugin and of the exports need `ffmpeg` and
  `ffprobe` and the plugin built by `cargo test --workspace`. Each skips, saying so, when its program is absent.

  Where the image does not have `libdav1d-dev` and `pkg-config`, `anyview-image`'s `avif` feature cannot
  build, so clippy and the tests run without `--all-features` (FINDINGS, AVIF decoding).

- **No `unsafe`** anywhere in the workspace; `unsafe_code = "deny"`. `mpv-wgpu-player` is a
  safe API and `anyview-media` needs none.
- **No `unwrap`** outside tests: clippy's `unwrap_used` is `deny`, and `clippy.toml` allows it in
  tests only.
- **Stored forms:** a type with `Serialize` is stored or crosses a wire, is adjacently tagged when
  it has data, and has a round-trip test. `FilePath`, `Mime`, `SyntaxName`, `PageRange`, `Dpi`,
  `Quality` and `Volume` validate on load, so a stored value cannot hold what a constructor
  refuses.
- **Integer units only** in data: a float appears inside arithmetic and nowhere in a type.

## 2n. The agent layer (the intents router)

The viewer is reachable by the intents router, the desktop's agent layer, through the same edge as single instance and
only with `desktop` (design/36): `scripts/check-portable.sh` still builds without the intents router or zbus.

- **Declaration.** `dist/intents/org.bardo.Anyview.toml` is the intents router's manifest (vocab 1, app
  `org.bardo.Anyview`). It declares `anyview.file.open`: Read, reach `offered`, target `files` (one or several
  absolute paths). The router requires an action's name to start with the app's last name element, so it is
  `anyview.file.open`, not `file.open`. No action writes, converts or deletes; the viewer's editing and exports are
  not declared. The file is embedded in `anyview-platform` (`include_str!`) and parsed with `action-manifest`'s
  `Manifest` and `validate`, so the file the installer ships is the file the viewer answers for.
- **Serving.** `DbusInstance::claim` already owns `org.bardo.Anyview1` for single instance; once it holds the name
  it calls `action-provider`'s `serve_on_with` on the same connection, which exports `org.bardo.IntentProvider1` and
  claims `org.bardo.Anyview` (the name the router calls). Only the router is answered: `action-dbus`'s `Identity` finds the
  caller's process in `/proc` and asks the systemd manager for the router's unit's main process, never trusting a
  bus name. `DbusInstance::with_proc_root` gives it a fixture `/proc` instead, for a test on a private bus. `ViewerIntents::perform` turns `anyview.file.open` into the
  `Request::Open` a second launch would have forwarded, on the same channel the program already reads, so a call
  opens in the running window like any forwarded launch. Every path must be absolute and exist, or the whole call is
  refused and nothing opens. A failure to serve is logged and the viewer carries on without the agent layer.
- **Activation.** `dist/org.bardo.Anyview.service` (beside `org.bardo.Anyview1.service`) lets the bus start the
  viewer when the router calls `org.bardo.Anyview`; the request that started it waits in the channel until the
  program reads it. `install.sh` installs the service, the manifest (`share/bardo/intents/`) and the skill
  (`share/bardo/skills/files-viewer/`); `uninstall.sh` removes them through the receipt.
- **Context.** The window is reported as private: the viewer holds no entities, and what is open is the person's.
- **Skill.** `dist/skills/files-viewer/` (`SKILL.md`, `skill.toml`) teaches the planner to open files with the
  action. It names only `anyview.file.open`, so it grants nothing.
- **Dependency.** The router's `action-*` crates, `provenance` and `account-core` are taken from bardo at one tag
  (FINDINGS).
