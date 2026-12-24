# Findings

This file holds two kinds of entry: **open items**, things still unresolved with the condition
that ends each, and **standing facts**, things true at the current pins that code and tests rely
on. It is a reference, not a log: how each was found lives in git history.

## Open items

- **A crates.io release or a distro package cannot be built from this tree: it depends on git forks and unreleased
  libraries pinned by rev.** Forks of other projects: vello (five crates, `[patch.crates-io]`; ends when the
  changes are released upstream), anyrender (five; the same), dioxus (five; the dirty-task fix, ends when a
  dioxus release has it) and blitz (with taffy reached through it; ends when its changes are released upstream).
  The owner's own libraries, none yet a crates.io release: bardo's crates (the UI kit, `blitz-embed`, `keymap`, `plugin-host`,
  the intents router, the accounts service with the memory and model layers and the caller-identity crates, and
  `service-locator`) and mpv-wgpu (each ends when it is published). `deny.toml` allows
  each git source by name. A source build is reproducible while those repositories keep the revs (`Cargo.lock` is
  committed, CI builds with `--locked`). The tag workflow (`.github/workflows/release.yml`) builds the Linux
  tarball from that lock and drafts a GitHub release; it never publishes to crates.io, which refuses a git
  dependency. A distro package also needs `cargo vendor` of all of them, a licence and advisory check that
  covers the vendored tree (deny's graph is x86_64 Linux), and a tag on every fork rev so a rewritten branch
  cannot orphan it. The pins move with the desktop manifest, so they are not changed here.
  `scripts/check-release.sh` (CI) fails when `MPV_WGPU_REV` in `dist/install.sh` differs from the
  `mpv-wgpu-player` rev in `Cargo.toml`, and when the version in `Cargo.toml`, the metainfo's newest release and
  `CHANGELOG.md`'s newest numbered entry differ. Ends when every fork above is released (or the desktop manifest
  vendors them).
- **The metainfo has no `<screenshots>`.** Software centres list the entry without a picture. The repository
  holds no checked-in screenshot of the viewer, and the entry may not point at an image that is not published. Ends when a screenshot of the running viewer is
  checked in under `dist/` (or published at a stable URL) and the metainfo names it.
- **A picture's edits are saved in its own format only where anyview-image has a writer.** A cut or a resize of a
  JPEG is encoded again at quality 92 (a turn or a mirror alone stays lossless through the orientation tag); a
  PNG or TIFF with 16-bit samples or a palette comes back as 8-bit RGBA when it is cut or resized (the save asks
  first when the file's headers say something would be lost). A still picture with no writer (a GIF, an icon, a
  Targa, an AVIF, an EXR, a flattened PSD) is turned, mirrored and cut all the same: ⌘S, and Save when leaving,
  write the picture as changed to a copy beside it (`EditOffer::Copies`, `RasterExport::Adjusted`, PNG, or JPEG
  for the photo formats), and the window goes back to the picture it opened. Left out: an animation and an SVG
  (no still copy holds them), and a HEIC or a RAW developed by a plugin, whose pixels the export cannot read from
  the file. Ends when the export can be handed the plugin's pixels, and if leaving after a copy should go on
  (today the person stays, told where the copy is).
- **Leaving a picture that was only turned or mirrored writes it without asking; a cut or a resize still asks.** As in
  Preview and Loupe a turn is part of looking at a picture, and it is lossless where the file has a writer (a JPEG's
  orientation tag, a PNG's samples), so `Departure` saves first (`after_save`) and goes on once the file is read
  again; the original stays a version for Revert To. A turn that would lose something (`EditOffer::Asks`) and a cut
  or resize keep the Save, Cancel, Don't Save question, since the person did not only look. Ends if cuts should be
  kept without a question too.
- **A zoom step out goes below fit, down to the smaller of 10% and a quarter of fit.** `stepped_past_fit`; a step that
  crosses fit either way lands on fit itself, and the capsule's Zoom Out greys out at the floor. A picture zoomed below
  fit keeps the centre a step left it at, so one zoomed about the pointer may sit off the middle of the room.
- **Adjust Size does not estimate the file's new size, and a resized picture is not drawn at its new size.** The
  dialog says the new width and height; the stage keeps showing the kept part at its own pixels until it is saved
  and read again. Ends when the size of the encoded file can be had cheaply (a lossless estimate from the area
  ratio is what Preview shows).
- **The crop rectangle's grips are found with the pointer events of the picture's root.** A press outside the
  rectangle and farther than 10 logical pixels from an edge takes nothing (a new rectangle cannot be drawn
  from scratch, as Photos does not either); the guides are drawn at whole pixels of the picture.
- **A mirror is drawn with `scaleX(-1)` on the texture's box, and the turn with `rotate`.** The headless
  harness renders both, but nothing has measured the transform on a GPU texture layer on a real desktop yet;
  `RasterStage::turn` stays unused (the edits hold the turn). The harness tests (`tests/ui/edits.rs`) read the
  pixels of a turn and a flip; ends when a screenshot of each has been looked at on a real output.
- **A book is bound as a PDF all at once, on the open worker.** `families/pdf/bound` lays every chapter out
  before the window shows the first page, behind the load skeleton. Measured in a release build on a loaded
  machine (load 80): a novel of 117 000 words (30 chapters, 209 pages) is laid out in 1.0 s, an omnibus of
  650 000 words (100 chapters, 1099 pages) in 3.3 s, and the same book opened again in 0.17 s from the
  session's copy. A debug build is ten times slower. Laying out lazily (first chapters first, pages appearing)
  needs a `PdfDocument` that grows, which the stage's page sizes, outline and shared `Arc` do not allow; it is
  not built because nothing measured needs it. Ends if a book that people open takes more than about 5 s.
- **A bound book is kept in memory for the session, never on disk.** `bound/kept.rs` holds four books, 256 MiB
  in all, by file and stamp, so a book that changed is laid out again. The views are given no cache folder (the
  host owns the paths, and a test must not touch the real one), so a book is laid out once per launch. Ends when
  the host lends the open worker a cache directory, or when the 1 s to 3 s of layout is felt.
- **A book's own look is partly lost.** Every chapter is laid out on one fixed page, 776 by 1164 points (a 2:3
  page with 680 points of text between 48-point side margins) in 14 point Inter at line-height 1.6, so that a
  page at 100% reads at `--fs-reading` on the Markdown measure. The chapter's own styles come first and the page's
  rules after, so the reading face and measure win; its colours, rules and pictures stay. Fixed-layout books,
  columns, floats and `break-*` rules are laid out as Blitz and the toolkit's pagination do: a break is made only
  between lines, rows and pictures, so a picture taller than a page is cut.
- **A contents line that leads into the middle of a chapter file goes to the page that shows its words.** A book
  whose chapters are a few long files lists its parts by fragment (`file.xhtml#part-2`); the binder does not
  know where a fragment fell, so it takes the first page, from the previous line's on, whose text holds the
  line's words (`anyview_pdf::bind`). A title the text does not repeat (a contents line "I" over a heading
  "Chapter the First") stays on the previous line's page. Ends if `ui_blitz::pdf` reports where each
  `id` landed.
- **A book has no export or print.** `anyview-export` reads the file named by the path as the PDF it is, and a
  book's PDF exists only in the window (`bound`), so the Export and Print rows stay off the book's menu
  (`FormatKind::Book` keeps its plain action list) even though the stage is the PDF stage. Ends when the binder
  moves to a crate the exporter can name, or the host lends the kept bytes.
- **`Resume::Book` is not written any more.** A book remembers a page and an offset as a PDF does
  (`Resume::Pdf`). The variant stays in `anyview-core` so an old store file still reads (and is ignored), and
  because the shell matches the enum exhaustively. Ends with the shell's next release that drops it.
- **Times follow the zone the system reports when a file is opened.** File, PDF and EXIF times read as
  `2 Oct 2026 at 22:30` in the person's zone (`LocalZone::system`, over `jiff`, which added two packages to the dependency budgets, read when the facts are built), with no
  zone name. A camera time with no `OffsetTime` is taken as written, since a camera clock is the owner's own; a PDF
  date with no zone likewise. Changing the system zone while a file is open is not followed until it is reopened.
- **The Info card's chips are only "Animated".** The card (`families/card.rs`) shows the summary line and a
  "Details" disclosure of stacked captions; its chips come from the rows the facts already have (a frame count
  makes "Animated"). HDR, Encrypted and Signed have no row in `anyview-core`'s facts to read them from. Ends when
  `Facts` carries notable traits.
- **A PDF's forms, embedded fonts, PDF/A claim and linearization are not listed.** `Document::form` needs pdfrum's
  `forms` feature, which the viewer does not turn on; the others are D-tier in the audit.
- **A tiled window is still resized by a new file, until the blitz fork patches winit.** `WindowFit::loaded`
  leaves a maximized, fullscreen or tiled window alone: `holds_its_size` is `maximized || fullscreen ||
  tiled.any()`, with the tiled edges read from `WindowHost::tiled()` (the toolkit v0.3.1's `Tiled` and `TileEdge`).
  The check is wired, but ui-blitz always reports `Tiled::NONE` because winit does not expose xdg_toplevel's
  tiled states, so on a real desktop a snapped window is still resized (the compositor answers with its own
  size). It starts working when the blitz fork patches winit to report them. The unit test covers it
  through the vocabulary: a window told it is tiled on any edge is never asked for a size.
- **A double-click on the left panel's divider returns to the width kept, not to 240.** The panel's width is kept
  across launches (`PanelMemory`, `panel.json` in the store), and a window opens at it by making it the pane's
  `preferred` size, which the toolkit's split view also resets to; it has no separate starting size. The width is read
  once as the program starts, so a second process sees what the first wrote only on its own start. Ends when
  the toolkit's `SplitPane` takes a starting size apart from `preferred`.
- **The harness cannot hold a key.** `Input::key` is a press and a release, so a test cannot show Space held across
  a window deactivation; the release on `WindowState::activated == Inactive` (`views/window/`) is covered by the
  pure `hand` machine's cases and the viewer step, not by a held key in the harness.

- **A window is fitted to a guess of the screen's work area off the desktop shell.** Where the desktop's shell
  reports the work area (`WorkBasis::Desktop`, its panels and docks already taken off) `window::fit` uses it as it
  is. Elsewhere the toolkit reports the whole output on Wayland (a layer-shell panel is never told to a client), so
  `window::fit` takes a fixed 32 logical pixels off the top (`TOP_BAR`, GNOME's bar) and caps to 85% of the rest. A
  taller panel, or a dock, is covered only by the 85%. Before a window is mapped the toolkit knows the output's
  whole-number scale, not the fractional one, so the first window of a run (opened before the event loop, with no
  screen at all) is fitted to a 1920 by 1200 screen at scale 1 and corrected once its first file has loaded
  (`WindowFit` reads the exact `WindowSizer::screen()`); a picture whose header gave its size, on a fractionally
  scaled output, opens at that size and is corrected by the same step. Ends when every desktop reports the
  compositor's reserved zones.
- **A video's size comes from its header only.** The window opens at a recording's resolution when the mp4 or
  Matroska header says it (`anyview_peek::natural_size`). The player line (`MediaLine`, `MediaNotice`) does not
  report the picture's size, so a container the header readers do not know opens at the default window. Ends
  when the player reports the resolution: a `MediaNotice` for it, and `MediaDoc` answers `StageView::natural`
  (the seam that sizes a window after its first file loaded, as a PDF's page and a plugin-decoded picture do).
- **A PDF's page keys step by a thousandth of a page, not 40 px.** design/11 §11.3.10 says a line is 40 px and a
  page `max(0.8 v, v - 40)`. The PDF machine places the reader in pages and thousandths of a page and knows no
  pixels (`stage/pdf/place.rs` `LINE`, 80), and Page Down is one whole PDF page; the view's cursor (device
  pixels, `families/pdf/steer.rs`) is what knows them. Ends when a line and a page are asked of the view's
  `Steering` in pixels and the machine only hears where the reader landed.
- **The portable build has no file chooser, so it has no Open....** (A chooser for macOS and Windows would be
  `rfd`, which is not in the dependency tree yet.) The platform abilities set (below) hides
  Open..., Print and Share where their service is absent, so the portable build shows none of them
  (a launch with files, drag and drop and the command line still open files). Ends when a portable chooser is
  written: `NoPicker` is replaced and its `present()` says yes.
- **The install offer follows PackageKit as the program started.** `ui-desktop`'s `Helpers` capability is probed
  once at start (`program::start::can_install`); a PackageKit that appears later is not noticed until a restart.
  Without `desktop` the probe has no bus, so no Install... is offered (the row still names the tool).
- **The portable build compiles on macOS and Windows and has not been run on either.** CI builds the workspace
  with its default features off, the viewer with `audio`, and the pane with its player on `macos-latest` and
  `windows-latest` (`cargo check --locked`; nothing is linked or run). `portable`'s opener command lines are
  table-tested for all three platforms. What is Linux's alone is left out of those builds: the video player
  (`anyview-media`'s `session/absent.rs` has its types and refuses to start one), the D-Bus services
  (`desktop`) and, on Windows, the plugin runner (`plugin-host` starts a plugin with a process group and a
  poll on its pipes; `plugin/runner_absent.rs` answers every request that the plugin cannot be started, so
  Windows shows only what the built-in readers give). the toolkit still pulls `zbus` (`ui-settings`, `ui-helpers`)
  into every build, unused off Linux. Ends when the viewer is built and run on a Mac and on Windows, a
  `plugin-host` runner for Windows (a job object and overlapped pipes) exists, and the video player has a
  portable frame transport.
- **Single instance without the bus starts nothing.** The bus starts the viewer for a call to its name
  (`dist/org.bardo.Anyview1.service`); the per-user socket (`service-locator`) does not, so a launcher cannot call a
  viewer that is not running. Linux with `desktop` keeps the bus for that, and `forward_over` stays the
  launcher's call. Ends if a launcher without the bus needs it: `service_locator::spawn` is the closure it would pass.
- **the toolkit's `PdfPage::Ready` carries a PNG `data:` URL.** The PDF peek goes through `ui_blitz::pdf_thumb_blocking`
  (the cache the launcher already uses), whose page is `ImageSource`, so a PDF's first page is the one
  picture here that is not a `TextureLayer`. Ends when the toolkit's `PdfPage::Ready` can hold pixels for a
  `TextureLayer` (a `TextureHandle` or a `Pixels`); then `PdfPeek` hands them over and the pane draws them
  the way it draws any picture.
- **the toolkit's markup lint flags the toolkit's own `TextureLayer`.** The `object.ds-texture-layer` it renders has a
  class no stylesheet rule defines (it styles itself inline), so `ui_lint::markup` reports
  `UnstyledClass` for any page that shows one. `crates/anyview-peek/tests/peek/pane.rs` skips exactly that selector. Ends when the toolkit
  gives the class a rule or the lint an allowance for it.
- **A decoder we do not own cannot be stopped from outside, only its worker abandoned.** `PeekBudget::time` is a
  `Deadline`, and a viewer job's `Stop` is the other answer to the one question a loop of ours asks
  (`anyview_core::work::Interrupt`). Every loop that is anyview's own asks it: an archive's entry walk and the
  unpack of a compressed stream (`list_until`, `extract_until`), the table and line index passes, an XLSX or XLSB
  sheet's cells, a JSON scan, the head a text peek reads, a font's tables, a movie's boxes and an audio or
  Matroska header's reads, an EPUB chapter's unpack, and the highlighting of a window of lines. A peek that is
  late ends with the start it had (a listing's first entries with a lower-bound count, a text file's first
  megabyte) or, with nothing yet, the facts card (`Unavailable::Slow`, drawn like `TooBig`, no words); an open
  that is stopped ends with an error nobody reads. What remains unstoppable is third-party code that holds the
  thread until it returns: the `image` crate's decoders and `jxl-oxide`, `resvg`, pdfrum (a PDF's page, which
  has its own flag in the viewer but not in a peek), `calamine` reading a whole XLS or ODS, `symphonia`'s
  probe once it is inside a tag, `mp4parse` on a header already gathered, the `zip`, `sevenz-rust2` and
  codec crates inside one call, `syntect` inside one line, and `ui_blitz::pdf` laying out one EPUB chapter.
  The launcher abandons such a peek's worker (the shell's launcher patch in `h3`), and the viewer's pool thread holds until the
  call returns. Ends when those decoders run in a plugin process the host can kill.
- **A peek refuses a picture, font, book or office file over the budget's bytes.** The check is in
  `anyview_peek::peek` (`look` runs it), ahead of the peeks that read the file whole; a very large camera RAW file shows
  its facts card in the launcher until the image peek reads only the preview it needs.
- **A PDF's page count and title are not known to a peek.** pdfrum is reached only through `ui-blitz`, whose
  thumbnail answers the first page's raster and size; the facts list the page size in points, and the
  Pages and Title rows wait for `anyview-pdf`. A PDF is read whole by `ui-blitz`, so `PdfPeek` refuses one
  longer than the budget's bytes (`PeekError::OverBudget`): the launcher's budget must cover the PDFs it
  wants to show. Ends when `anyview-pdf` supplies a peek that reads only the first page (the registry arm
  names it instead).
- **The kinds with no back end show only what sniffing says.** Unknown files
  are `FactsPeek`: the type, the size and the date, with no cover and no listing. Each ends when its crate
  lands and the registry's arm names the real peek. Books are read by `BookPeek` (their cover and facts) and office documents by `OfficePeek` (their facts and the document's own thumbnail). Video and audio are read by pure-Rust header parsers (below).
- **The launcher's media peek is pure Rust, and has gaps a codec library would not.** `anyview-peek`'s `media` feature
  reads headers with `symphonia` (audio), `mp4parse` (MP4, M4V, MOV) and `matroska-demuxer` (MKV, WebM); no
  libav, no libmpv and no `anyview-media` is in its tree. The viewer uses the same parsers for a recording's facts when
  the FFmpeg plugin is not installed. What it cannot do:
  - **AVI, WMV, FLV, MPEG-TS, MPEG and Ogg video get facts only** (type, size, date): nothing here parses them.
  - **A video has a frame only from the desktop's thumbnail cache.** The host passes a `StillSource` to
    `Peeking::with_stills` (`look` takes the `Peeking`); with none, or no cached thumbnail for this version of the file, the pane shows the facts card.
  - **A Matroska cover is not read**: `matroska-demuxer` has no attachment accessor. A WebM or MKV shows its
    cached thumbnail or its facts. An MP4's `covr` cover is read.
  - **HEVC is named by scanning the movie box for its sample-entry code**, since `mp4parse` has no codec type
    for it; other codecs it does not know show as `video`. Fragmented MP4 gets its length from `mvhd`, which
    may be zero (no duration row).
  - **The bitrate is the file's size over its length** (less the cover), not the stream's stated rate, and
    `Bitrate` clamps to 32..512 kbit/s, so a lossless file shows 512 at most.
  - **Track lists are counts** (`1 video, 2 audio, 1 subtitles`), only when there is more than one track.
  - **`symphonia` is 0.6**, whose video support is experimental and left off; audio is the stable part.
  - The tree is 590 packages against the budget of 590.
- **An archive listing is bounded by memory and by the budget, and by time between entries.** A zip or a 7z reads its whole
  index inside `PeekBudget::bytes` and is `ArchiveError::OverBudget` past it, so a zip of a hundred thousand
  entries shows "unavailable" until the launcher's budget covers its index. A compressed stream is unpacked
  into memory up to the same number of bytes, so a tarball larger than that lists its first entries with a
  lower-bound count. A 7z's header is checked against the file's length, a count limit (500 000 entries) and
  a byte limit (32 MiB, and 256 MiB of LZMA dictionary) before the 7z crate sees it, an encoded header being
  unpacked inside that limit for the check; `sevenz-rust2` has the same allocate-then-read sites as the crate it
  replaced, so the check is ours. An XLS (whose grid the format limits to 65 536 by 256 cells, about 540 MB of
  cells at the worst) and an ODS are read whole by calamine; XLSX and XLSB are streamed. The time budget
  is asked once per entry and once per 64 KiB of a stream unpacked; the zip and 7z crates' own parse of an
  index, a codec inside one chunk and calamine's whole-file read are not reached by it. Ends when a listing
  can stream a tar without holding it. Extracting from a solid 7z decodes every entry before the wanted one, which
  nothing can stop midway, so the sizes the header states for them are held to `ExtractLimits::scanned` first; the
  header check stays as long as `sevenz-rust2` allocates from the numbers a header states, and a bump of that pin
  re-audits it. A zipped workbook (XLSX, XLSB, ODS) is checked by the sizes its zip states before calamine
  unpacks it: 64 MiB for a part read whole (shared strings, styles, an ODS's content), 256 MiB for those together,
  and a `uniqueCount` no larger than the part has bytes, since calamine reserves for the count the file states.
  A zip that states smaller sizes than its data has is not caught by this; ends when calamine bounds both.
- **Archive entries are shown as the archive spells them.** A path that is not UTF-8 is lossily converted, a
  zip entry's encoding flag is not consulted (the `zip` crate's own reading decides), and an encrypted entry
  lists normally and is `ArchiveError::Encrypted` only when extracted. RAR is not supported (plan section 3.6a).
- **A font's outline table is read whole.** The peek reads the table directory and only the tables it draws
  from (names, character map, advances, `glyf` and `loca` or CFF), so GPOS, colour bitmaps and the like cost
  nothing; but `glyf` or CFF is read in full for the few glyphs of the specimen, and a WOFF (whose tables are
  packed) is read and unpacked whole. A face whose needed tables exceed the peek budget is
  `FontError::OverBudget` and the pane shows the plate. Ends if the specimen reads only the glyph ranges it
  draws (`loca` first) and a WOFF is unpacked by table.
- **The specimen is unshaped.** Each line is set with advance widths: no kerning, no ligatures, no
  right-to-left, no colour glyphs, and a variable font is drawn at its default location. A collection shows
  its first face. A WOFF is unpacked to its sfnt and read; WOFF2 is named, not opened (`face: None`): it needs a
  Brotli decoder and the glyf and loca transforms, and no permissive crate for them is in the tree. Ends
  when one is added to the pinned dependencies and, for shaping, when the specimen lines are drawn by
  parley instead of from outlines.
- **The specimen is fixed text.** The three sample lines are Latin capitals, lowercase and digits; a font
  with none of them shows the first characters it maps. Ends if the pane should show a script's own sample
  (a language of the person's choosing).

- **A folder summary is one level deep.** `FolderPeek` counts the first 10,000 non-hidden entries, adds up the
  size of the files directly inside it (not the contents of folders), and sniffs the first files the byte
  budget pays for (4 KiB each), so on a large folder the named kinds are those of the first files by name.
  Ends if a recursive size matters: the walk would ask the budget's `Deadline` per entry, as the listing does.
- **The card fills the box its host gives it, but a PDF page is told its size.** `Card` has no padding of its
  own (the host pads), is as tall as its parent, and its media box (220 px when the parent has no height)
  shrinks so the name and every fact stay inside; a picture, lines, a table and the Markdown frame take
  their size from that box. `PdfThumb` cannot (it draws a page into the `Size` it is given), so `Card`'s
  `page_room` prop (default `PANE_MEDIA`, 328 by 220 px) is the page's box and the host passes what its box
  leaves. A table still shows at most six columns and forty rows, and code and plain lines are clipped, not
  wrapped or scrolled. Ends when the toolkit's `PdfPage::Ready` becomes a texture the card draws like a picture.
- **The Markdown start is shown on a white sheet.** The peek's HTML goes into an `<iframe srcdoc>` whose own
  stylesheet has literal colours, because a frame cannot read the pane's tokens; it is dark on white in both
  schemes, as a mail's original message is (`--foreign-ground`). Ends when the Markdown stage's stylesheet
  lands in `anyview-ui` and the frame takes the same one (see the highlighted fences item above).
- **Each `Card` writes its stylesheet.** `Card` draws `AppStyle { css: STYLE }` itself, so the markup holds
  one `<style>` per card. Ends if the launcher wants it once for the window: it can draw `AppStyle` with
  `anyview_peek::STYLE` at its root and the card's copy is then redundant but harmless.
- **The picture needs the window's GPU.** `TextureLayer` draws nothing on the CPU painter and until the
  device arrives with the first frame; the pane shows a placeholder block meanwhile and for good on a CPU
  renderer. Ends if a CPU-only launcher matters: it then needs a fallback (a PNG `data:` URL from
  `anyview_image::encode`), which this crate does not carry.
- **`NoExportKind` is a hand-written `Word`.** `#[derive(Word)]` refuses an enum with no variant,
  and `ExportChoice::Kind` must be a `Word` even for a format with no export. The impl lists no
  variants. Ends when the toolkit's derive accepts an empty enum.
- **Two `Percent` types.** `anyview_core::Percent` is an unclamped whole percentage (a volume goes
  to 150); `ui_core::vocab::Percent` clamps to 100. They share no definition because their ranges
  differ. Ends if the toolkit's grows an unclamped sibling.
- **Export defaults and peek budgets are not settings yet.** The JPEG quality (90), the AVIF
  quality (65) and the default paper (A4, portrait) are constants in `export/`; `PeekBudget` has no
  default at all, so the caller reads it from settings. Ends when the toolkit's `22-SETTINGS` has
  `viewer.export.*` and `viewer.peek.*` keys that supply them.
- **The pinned block has no image codecs beyond png and jpeg, and none of the back-end crates.**
  `anyview-image` adds `gif webp bmp tiff ico tga qoi exr hdr` to the pinned `image` line from its own
  manifest, and `jxl-oxide`, `psd`, `icns`, `resvg`, `kamadak-exif`, `img-parts`, `ravif`, `syntect`,
  `pulldown-cmark`, `csv` and `encoding_rs` sit below the pinned block next to `infer`. Ends at the next
  change to the toolkit's `docs/workspace-deps.toml`: add those features to its `image` line and those crates
  to it, then copy the block verbatim here.
- **AVIF decoding is not built or tested here.** The `avif` feature of `anyview-image` needs the dav1d
  C library with its headers and a `dav1d.pc` for pkg-config; this build image has the runtime library
  (`libdav1d7`) but not `libdav1d-dev`, so `cargo clippy --all-features` and `cargo test --all-features`
  stop in `dav1d-sys`. The gate runs without `--all-features`, and an AVIF file is
  `ImageError::NotCompiledIn`. AVIF encoding (`ravif`) is built and tested with the `encode` feature, which the viewer, the exports and the workspace gate turn on. Ends when the image
  or CI has `libdav1d-dev` and `pkg-config`: run the gate with `--all-features`.
- **SVG text is not drawn.** `resvg` is built without its `text` feature and with no font database, and
  an `href` that is not a `data:` URL resolves to nothing (`Svg::parse` sets the resolver; usvg's default
  reads any path), so only what the SVG itself holds appears. Ends when
  `anyview-platform` can hand the decoder a font database (the `text` feature and `fontdb`).
- **The back ends' limits are constants.** `PEEK_LINES` (40), `DETECT_BYTES` (1 MiB), the largest image
  to decode (16384 by 16384), the largest animation in memory (512 MiB), the SVG long edge (1024 to 4096),
  the AVIF encoder speed (6), the longest line highlighted (4096 bytes), the largest inlined Markdown
  image (8 MiB) and the top-level keys a fact names (8) are not settings. Ends when the toolkit's `22-SETTINGS`
  has `viewer.peek.*` and `viewer.image.*` keys; the callers then pass them in.
- **`CodePeek` builds the highlighter's syntax set on every call.** `Peek::peek` takes no state to keep it
  in, and a global is not allowed. `syntect` loads syntaxes lazily, so a call costs the one syntax it
  uses. Ends if `Peek` gains an environment argument.
- **The syntax set is a committed dump, rebuilt by hand.** `Highlighter::new` loads
  `crates/anyview-text/src/code/syntaxes.packdump`: syntect's default syntaxes plus the Sublime syntax
  files under `crates/anyview-text/syntaxes` (TOML, TypeScript and TSX, Kotlin, SCSS and Sass, Dockerfile,
  CMake, Protocol Buffers, Zig, Terraform and HCL, Nix, Swift, Dart, PowerShell, `.env`, INI), packed by
  `dev/syntax-dump/build.sh`. That tool is outside the workspace because it needs syntect's YAML loader,
  which the viewer's tree must not carry (anyview-peek's package budget); CI rebuilds the dump and fails if
  it differs. Each source and licence is in `syntaxes/sources.toml` and `THIRD-PARTY-NOTICES.md`. Syntect's
  regex engine (fancy-regex) has no subroutine calls and its loader no `extends`, so two upstream files are
  patched or taken at an older commit (see `sources.toml`). Still plain: Vue, Svelte, GraphQL (WTFPL), Less, Julia,
  Elixir, Ninja, Jinja, Lean, Racket and others in bat's set; each needs a licence check or a
  `.sublime-syntax` that syntect can load. Ends if the highlighter moves to tree-sitter (research/arborium).
- **Fenced code in rendered Markdown is highlighted only when the caller passes a `Highlighter`.** The
  `tok-<class>` classes need a stylesheet in the sealed frame that maps them to colour tokens. Ends when
  the Markdown stage's stylesheet lands in `anyview-ui`.
- **A line is cut at 1 MiB.** `TextLines::lines` returns a line longer than `MAX_LINE_BYTES` cut there and
  ending in an ellipsis (`LINE_CUT`), so the view shows it as running on; the rest of that line cannot be
  read, searched or copied from the window (find sees the kept part only, and rendered Markdown with a
  paragraph on one line that long loses the rest). Ends if a view needs the whole line: window a line by
  bytes (`lines` gains a column range) instead of cutting it.
- **A guessed legacy encoding can be wrong.** `detect` asks `chardetng` over the first `DETECT_BYTES`; a
  short or mostly ASCII file in a legacy encoding can come out as Windows-1252, and the sniffer calls a
  non-UTF-8 head text only under a text extension (`.txt`, `.log`, `.srt`, source, tables), so a
  legacy-encoded file with another name is `Other`. Ends if a person needs to pick the encoding: an
  encoding menu in the text view that re-opens the file with the chosen `TextCodec`.
- **A big table or JSON document is indexed, and a few things still read more than a window.** A delimited file and a JSON
  tree keep an offset for every 64th record or child, not the file, and parse a window when it is asked for. A UTF-16
  JSON file is decoded and held up to its limit, because the scanner reads ASCII-compatible bytes. Sorting a column
  reads the column once and keeps a key and a row number for every row (a number, or the first 64 characters of the
  text, lower-cased, so text that agrees that far keeps the file's order). Whether a column is numbers is decided from
  its first 10,000 rows. The scan of a file reads at most `TABLE_BYTES` (1 GiB) of a table and `TREE_BYTES` (1 GiB) of
  a JSON file, one pass on the open worker. Ends if UTF-16 JSON of that size matters.
- **A JPEG XL animation shows its first frame.** The export sheet exports an animation's first frame, not
  the one on screen. A peek decodes the first frame only and takes the frame count from the container
  (`frame_count.rs`), so a GIF, APNG or WebP whose container lies about its count shows the lie.
- **`RasterTarget` has no BMP.** `anyview_image::encode_bmp` exists outside it, for callers that need
  the format. Ends if the export sheet offers BMP (the core target and `RasterExportKind` gain it).
- **The history cap and the pruning rule are not settings yet.** `HistoryCap::DEFAULT` is 200
  files, and `record_view` prunes view memory of vanished, replaced and no-longer-listed files
  with no switch. Ends when the toolkit's `22-SETTINGS` has `viewer.history.*` keys; the caller then
  passes the cap to `StoreWriter::new`.
- **A history row's media type is its kind's commonest one.** `mime_for(kind)` gives `image/png` for a raster and
  `text/plain` for code and plain text alike, so a launcher row built from the history shows that type's glyph and
  actions, not the file's own media type. The row's pane sniffs the file, so what it shows is right. Ends if the
  history stores the sniffed media type.
- **The pane holds no place, so a handoff brings `Resume::Nothing`.** The launcher's pane shows a file's start and
  scrolls nothing, so opening from it continues where the viewer last left the file. `Handoff` and the wire carry a
  `Resume` for a pane that holds one (a PDF page, a playing position). Ends when the pane has state of its own.
- **A handoff carries no activation token.** `Handoff` (like `Open`) has no platform-data argument, so the window the
  viewer opens for a launcher's handoff relies on the compositor to map it on top. Ends when the compositor
  refuses focus to such a window: the methods then take the xdg-activation token.
- **A touched file forgets its view memory.** The fingerprint is exact length plus modification
  time, so a `touch` or a restore from backup drops the stored position. Ends if that proves
  annoying: compare length only, or add a content hash of the head.
- **`Zoom::Scale` is not clamped by its variant.** Only `Zoom::scaled` clamps to 1% to 6400%; a
  stored or hand-built `Scale(Permille(0))` loads as written. The raster and PDF stages clamp what
  they restore and what they set, so no state of theirs holds an unclamped scale. Ends when `Scale`
  takes a validated scale type.
- **Proposed values of the machines are not settings yet.** The chrome's idle delay
  (`ChromeParams::HIDE_AFTER`, 2000 ms, the toolkit's design/20 section 2.6) should read
  `viewer.chrome.hide_after`; the zoom step (x1.25, `viewer.zoom.step`) and the seek step (5 s,
  `viewer.media.seek_step`) likewise. The reveal and hide fades are the motion token `--t-quick`
  (150 ms) and stay tokens. Ends when the toolkit's `22-SETTINGS` has the `viewer.chrome.*`,
  `viewer.zoom.*` and `viewer.media.*` keys; the view then builds `ViewerParams` from them.
- **Which tabs a kind has is the family's, not the profile table's.** `PanelTabs` and `PanelTab` live in
  `anyview-ui`, so `anyview-core`'s `profile` cannot carry a `panel_tabs` column without moving them down.
  `StageView::tabs(doc)` supplies them per document (a PDF's Contents tab exists only when it has an
  outline), and the registry's one match on `FormatKind` supplies the `StageFamily`. Ends if the panel's
  tabs are wanted before a file is open (the launcher's pane): then `PanelTab` moves to `anyview-core` and
  `profile/table.rs` gets the column.
- **A still picture has a first frame only when the shared thumbnail cache has one.** `anyview-image` decodes a
  JPEG or a PNG whole to make even a peek, so a first frame from it would cost what the open costs. The first
  frame of a still is the cache's (`host/pictures.rs`, over the freedesktop cache, large then normal), so only a
  file some program has already thumbnailed has one, and the viewer writes none; a GIF, a WebP or an SVG have
  peeks of `anyview-image`. Ends when `anyview-image` decodes a JPEG at a reduced size, or the viewer stores the
  thumbnail it makes.
- **A page of wrapped text is an estimate.** A line wraps where the stylesheet breaks it; how many lines fit a
  page (the size of a page step, and the lines a window reads) is counted from the width of one glyph of the
  code face (`families/text/wrap.rs`), so a line that breaks a row earlier or later than that makes a page step
  a line short or long. Ends when the renderer can report a laid-out line's height.
- **Home, End and the up and down arrows belong to a text or a PDF while it shows.** They scroll it (the stage is
  asked before navigation is), so such a file is left by the left and right arrows only; every other kind of
  file keeps Home and End for the first and last file. A PDF's Home and End go to the top of its first and last
  page, and a line key moves it a fixed eightieth of a page (`stage/pdf/place.rs`), whatever the zoom. Ends with
  the keymap setting (the stage keys item below).
- **A first frame of a text is only its start.** The first 256 KiB are indexed, so a Markdown file shows as its
  source until the page is rendered, the facts list no line count, a line remembered beyond the start is blank
  until the open lands, and a find waits for the whole file. Ends if a start must be searchable.
- **A search keeps at most 10,000 hits and has no regular expressions.** `anyview_text::MAX_HITS`; Match Case and
  Whole Words are the find's only options. Ends if a pattern search is wanted.
- **An animation holds every frame in a texture.** The decode cap (512 MiB of frames) bounds the GPU memory too,
  and an animation near it uploads for as long as it takes to decode. Ends if frames must stream.
- **A rendered Markdown page is a sealed frame that carries the whole design-system stylesheet** (about
  280 KB) in its own document, since a frame inherits nothing; scrolling inside the frame by the wheel is
  Blitz's and untested here. Ends if the toolkit offers the frame's token block alone.
- **The launch presentation is not applied.** `Launch` carries no presentation: the window starts as
  `Presentation::Window`, and `Mini` and `Background` need the binary to create the window that way.
- **The capsule's rotate buttons borrow the toolkit's `Undo` and `Refresh` glyphs.** the toolkit has no rotate marks.
  Ends when they are added there (the toolkit FINDINGS).
- **Plain keys are a fixed table.** The keys with no command modifier (`+ = - 0 1 9 v w c h Space ⇧← ⇧→
  PageUp PageDown Home End Return` and, for a recording, `[ ] ⌫ n p a s . , i o`) are `StageCommand`'s `KEYS`
  and the hand's, not actions, so a person cannot rebind them in the system's settings. The chords (⌘F, ⌘G,
  ⇧⌘G, ⌘+, ⌘−, ⌘0, ⌥⌘0, ⌘Return, the page edits, the sheets) are actions and can be. Ends when plain keys
  are declared as actions too (a `DefaultChord` with no Primary) and read from the keymap.
- **The editor's word, line and document moves read Ctrl, Alt and Command themselves.** `families/text/edit`
  resolves the letter chords (select all, undo, redo) through the keymap, but an arrow or Home with a
  modifier is the text's own table, as Blitz's text hook is. Ends when the toolkit feeds the keymap's text
  actions to the surface.
- **A rebound action keeps its declared chord in the menus.** The palette draws a standard action's chord as
  the keymap really binds it (Redo is Ctrl+Y on Windows), but the toolkit draws a `Shortcut` of the viewer's own
  as it was declared, so a person's own change to Info shows the old chord there. Ends when `Keys::text_of`
  draws an app action's live chord.
- **Zoom to Fit and Actual Size are the viewer's own actions.** `keymap` has no standard action for them:
  Bigger and Smaller are ⌘+ and ⌘−, Fit is ⌘0 and Actual Size ⌥⌘0, and Zoom to Width has only its key `9`.
  ⌘1 and ⌘9 are left to the tab and Space convention. Ends when `keymap` names them.
- **Info is ⌘I because the viewer forgoes Italic.** The viewer never styles text and text editing is plain,
  so its registration gives `StandardAction::Italic` away (`Registration::forgo`). Ends if text editing ever
  needs Italic: Info then goes back to ⌥⌘I.
- **⌘D is two actions.** Duplicate takes it, and the unsaved-changes question reads it as Don't Save because
  the keymap gives a chord to one action. Rebinding Duplicate rebinds Don't Save with it.
- **The viewer registers its actions by growing one registration, not with `use_register_actions`.** A
  registration is all or nothing and replaces the app's earlier one, so each row is tried added to what
  was accepted and a refused row is dropped. Ends when the toolkit's registration reports the rows it took.
- **Mini stays when the file stops being media.** Walking the sequence from a video in the mini
  window to an image leaves the presentation `Mini`; `Presentation` only leaves `Mini` on
  `ToWindow`. Ends when the root promotes the window as the stage family changes.
- **The mini window is a window made again.** A window cannot resize or restyle itself (`HostWindow` has no
  such call), so "Play in Mini Window" opens a new 480 by 270 borderless window for the file, picking up
  the place the old one wrote (the host flushes it first), and closes the old one. The compositor chooses
  where the new one goes. A press on the picture moves it (`begin_move`), so a click on the picture does
  not toggle playback there: the capsule and Space do. Ends when `HostWindow` can set a size and a frame.
- **Keeping the mini window above is asked for and refused.** `Reopen(Mini)` asks `WindowStacking` for
  `KeepAbove` and says once on stderr that the desktop does not allow it (Linux answers `Unsupported`).
  Ends with the platform binding a protocol (see `WindowStacking has no Linux protocol`).
- **Rotating a zoomed image refits it.** A centre in the old orientation has no meaning in the
  new one, so `RasterStage` returns to `Fitted` with the new turn. Ends if a rotated view should
  keep its zoom: the centre then needs rotating about the content's middle.
- **Switching a text file between rendered and source keeps the line number.** Rendered lines and
  source lines are not the same lines. Ends when `anyview-text` exposes the mapping.
- **Find hits are addressed by index.** The stages hold the hit count and the current index; the
  edge keeps the hits and maps an index to a place. A document whose hits change while a find is
  open (a reload) must send `Find` again. Ends if live re-search is wanted.
- **`has_stage` is the viewer's current truth.** Raster, vector, Markdown, code, plain text, tables, JSON,
  PDF, video, audio and books have a stage (images, text shown as source, PDF pages as tiles, a recording as the
  player's picture or an album card, an EPUB or comic as the pages of a PDF made from it); fonts, archives, office documents, folders and unknown files
  are `PeekOnly`. The registry (`families/registry.rs`) maps each `PeekOnly` kind to the
  facts-and-Open-With… view, and a test holds the two tables equal. Each row changes with the stage that
  lands, and the registry names the new view in the same change.
- **A place is written at most every 500 ms.** Every settled gesture of a stage says `HostRequest::Remember`
  (a PDF's wheel and a text's scroll make dozens a second), so the host keeps the latest place of each file
  (`host/remembering.rs`) and writes it `REMEMBER_EVERY` after the first, on the blocking pool, and what is still
  waiting when the program ends is written by `Hosting::flush`. A place said in the last half second before a
  crash is lost. The interval is a constant until the viewer has settings (a `viewer.*` key).
- **A changed file is told to its window after 150 ms of quiet.** The program's one watcher (`host/watch.rs`,
  `notify`) watches the folder of each window's file, keeps the events that name the file and lets a burst settle
  for `SETTLE` before it calls `Edge::changed`; a file renamed in the viewer is followed, but a folder that is
  removed or unmounted ends the watch without a word. The interval is a constant until the viewer has settings
  (a `viewer.*` key).
- **A PDF scrolls by a thousandth of a page.** `PageView::offset` is `Permille` of the page's height, so at a
  high zoom one step is several pixels. The view keeps the exact position itself (`steer.rs`'s `Cursor`) and
  tells the machine only when the page or its offset changes. Ends if the machine takes a finer offset.
- **PDF thumbnails are a fixed width, and the outline's fold is not kept.** The panel's lists are windowed
  (the toolkit's `VirtualList`), which needs every row's height up front; a thumbnail's height at the panel's own
  width is not known until the panel is measured, so a thumbnail is drawn 140 logical pixels wide in the
  middle of its row, not filled to the panel's width as the design standard says. Ends when the toolkit has
  measured row heights (`RowHeight::Measured`). Which bookmarks are folded lives in `OutlineFold` on the PDF
  shelf, so it holds while the tab is changed and is dropped with the document: it is not kept for next
  time. Textures of thumbnails already drawn stay on the shelf when their rows scroll away.
- **A password-protected PDF is `LoadFailure::Unsupported`.** The viewer has no way to ask for a password;
  `PdfDocument::open_with_password` is there for the sheet that will. Ends with that sheet.
- **Legacy and unusual types fall to `Other`.** RAR, JPEG 2000, DjVu, JPEG XR, executables and
  the other types `infer` knows but no family holds are `Other` with `infer`'s media type, shown as
  facts. Ends per type when a family holds it.
- **`anyview-platform`'s dependencies sit below the pinned block.** `md-5`, `percent-encoding`, `png` and
  `futures-util` are in no pinned list; `zbus` (with `tokio`), `dirs`, `memfd` and `freedesktop-desktop-entry`
  are. Ends at the next change to the toolkit's `docs/workspace-deps.toml`: add the four and copy the block here.
  `ashpd` is not used: the print portal is called through `zbus` as `ui-blitz`'s `print` does, so the portal
  code exists twice (the toolkit's blocking one and this async one). Ends if `ui-blitz` exposes its portal call or
  the viewer prints through it.
- **No clipboard in `Share`.** The plan's "copy" is the window's clipboard, which must outlive the call and
  belongs to the UI crate; `ShareTarget` has only `Mail` (`xdg-email --attach`). Ends when a freedesktop share
  portal exists, or when the window's clipboard is reached through the platform edge.
- **`WindowStacking` has no Linux protocol.** `NoStacking` answers `Unsupported` for `KeepAbove`: Wayland
  clients cannot place themselves, and no compositor protocol for it is bound. Ends when `anyview-platform` binds a
  compositor protocol (the shell's layer or a toplevel-management request) and the binary passes a
  window handle to `request`. The mini window asks for it and reports the refusal.
- **MPRIS `Position` is not announced.** The spec says clients poll it, so `publish` emits no `Seeked`; a
  position jump is visible only on the next read. Ends if a client (the shell's now-playing) needs `Seeked`:
  `MediaState` then carries a position-jump marker.
- **The thumbnail cache has no `fail/` directory and no `xx-large`.** A file that cannot be thumbnailed is
  retried every time, and the 1024-pixel size of spec 1.0 is not offered. Ends when the launcher's pane
  measures that retry cost or asks for the size.
- **`file_uri` on Windows goes through `to_string_lossy`.** A Unix path is encoded as raw bytes, so a name
  that is not UTF-8 survives; a Windows path is `C:\a b` written `file:///C:/a%20b`, with a lossy conversion of
  an unpaired surrogate. A UNC path is not special-cased.
- **The bus tests need `dbus-daemon`.** The bus tests start one with a private configuration and skip
  with a message on stderr when the program is missing, so a machine without it passes without running them.
  Ends when CI is known to have `dbus-daemon`: make a missing one a failure.
- **Page size is truncated twice.** The rasterizer truncates a page's device size from a float product;
  the scheduler holds sizes in thousandths of a point and plans from one pixel more than it computes, so it
  never leaves a tile out. The render cuts each tile to the real size and leaves out one that starts past
  it, and the scheduler cuts a tile's area to the page as laid out so the spare pixel never makes a tile
  look visible. A scheduled tile that does not exist is therefore silently absent from its batch's result.
- **A PDF's kept search text is per scratch worker.** `PdfWorker::texts` holds the search text of the pages a worker has
  searched (4 Mi characters, oldest let go first), and a document's scratch workers (`PdfDoc::with_scratch`) are a
  pool, so a repeat search that is handed another worker extracts again. A phrase across a page break marks only the part on
  the page it begins on. Ends if a document keeps one cache for all its workers.
- **A PDF's outline and links keep only pages of the document.** A link to a web address is `Uri`; a named
  action, a script, another file or a page the document lacks is `Other`; a bookmark that leads to none
  of this document's pages has `page: None`. Nothing in the crate opens a URI.
- **Rotating a page adds to the turn it has.** `PageOp::Rotate` is relative, as `Edit::Rotate` is; the
  file stores the sum as `/Rotate`. A flip is not an edit a PDF takes (`edits_for(Pdf)` omits it), and
  `page_op` refuses it.
- **Deleting a page drops what points at it.** pdfrum's `delete_pages` removes the page objects with the
  next full save's garbage collection; an outline entry or link that led to a deleted page then leads
  nowhere (`OutlineEntry::page` is `None`, a link is `Other`).

- **The media thread is proven headless, and the window's texture is fed by it.** `crates/anyview-app/tests/media_thread.rs`
  runs the real `anyview_media::Driver` on an actor thread of the runtime, builds a device with no
  surface and samples the picture on the test thread in its own render pass (11 frames, 9 distinct, none
  black, every poll on one thread that is not the UI thread). `crates/anyview-app/tests/anyview/media_hub.rs` runs
  `PlayerHost` against a `Gpu` made on such a device: the media thread's sink calls
  `TextureHandle::replace_view` and `redraw`, and the handle's size becomes the player's slot. The window
  itself (`TextureLayer` of that handle) is drawn in the real binary (the `ANYVIEW_SHOTS` pictures of
  the media window were made under the harness with a scripted player; the real binary was run by hand on
  Wayland, see the report of the change that landed it).
- **`Player` hands out a `TextureView`, and its texture is replaced when the slot changes size.**
  `Picture::Shown` is the only way to the picture, so the window's handle shows it with
  `TextureHandle::replace_view`, and every `set_slot` to a new size makes a new texture that must be
  shown again. The driver announces the texture to its `FrameSink` once, and again after each slot
  change. A window that is dragged larger makes a texture for each size it passes through. Ends if
  `mpv-wgpu-player` offers a stable texture or a texture-changed event.
- **`mpv-wgpu-player` and `pollster` sit below the pinned block.** They are `anyview-media`'s, the player at
  mpv-wgpu `d017756` (master) with only its `subprocess` feature (the person's `mpv` as a child process: no
  `rsmpv`, no libmpv), which resolves the one `wgpu` 29.0.4 the tree already has, and neither is shared with the toolkit,
  layer-shell-host or the shell, so they stay outside the block like `jxl-oxide` (the block is for
  what the repos share). Ends if another repo links either: they then move into the toolkit's `docs/workspace-deps.toml`
  first.
- **The media crate carries its own fixtures.** `crates/anyview-media/tests/fixtures/` holds `clip.mkv`
  (3 s, mpeg4 64 by 48, two Vorbis tracks, a subtitle track, chapters), `tone.flac` (2 s) and
  `cover.mp3` (2 s with an attached PNG), each under 20 KB, copied from the sibling `mpv-wgpu` checkout's
  player tests. The peek, UI and binary tests reach them by path.
- **cargo-deny sees crates, not programs.** `deny.toml` holds no exception: no crate of the tree binds a codec
  library. Distribution builds of libav and libmpv are GPL (Fedora: `libavcodec-free` GPL-3.0-or-later, `mpv-libs`
  GPL-2.0-or-later), which is why nothing links them: `check-boundary.sh` forbids `rsmpv`, `rsmpv-sys`,
  `ffmpeg-next` and `ffmpeg-sys-next` in every crate and in `Cargo.lock`, and `dev/no-linked-codecs.sh` reads
  `ldd` of the built binary. What the person runs is theirs: mpv, ffmpeg and ffprobe.
- **Which encoders this machine has is the plugin's greeting.** The FFmpeg plugin asks its `ffmpeg -encoders`
  (AAC for M4A, libmp3lame for MP3, FLAC, 16-bit PCM for WAV, libopus or the native Opus for Opus) and lists the
  targets it can write in `hello`; `MediaPlugins::offer` keeps those of the manifest's targets and of the file's
  kind, so the sheet never offers MP3 on a machine with no LAME. Copying a track needs no encoder. Each offer
  starts the plugin once (about 65 ms of `ffmpeg -version` and `-encoders`).
- **A trim is a copy cut at the keyframe at or before its start.** The part kept begins at that keyframe, not
  at the mark (clip.mkv's keyframes are at 0.03, 1.23 and 2.43 s, so a cut from 1.5 s starts at 1.23 s and
  is about 1.27 s long for a mark at 2.5 s), and ends at the first packet past the end mark. It is written
  beside the source as `<name> trimmed.<ext>`; saving a trim in place waits for the save pipeline
  (PLAN phase E).
- **The end of a file mpv holds open is read from the position.** With `keep-open` mpv pauses at the last
  frame and says nothing but `Playback(Paused)`, so the driver calls it ended when the player is paused within a
  quarter second of the length. The child process reports that last position after the pause, so the driver
  looks once a poll's events are all in, and again at the next poll. A pause in the last quarter second is
  therefore read as the end, and Play from there starts again from the start. Ends if the player reports
  `eof-reached`.
- **The child process reports the length and the chapters after the file is loaded.** `Loaded` may carry no
  length; the driver then says `MediaEvent::Length` when mpv does, and the stage takes it (`PlayerEvent::LengthKnown`),
  so for a moment the seek bar has no length. The chapter list arrives the same way: a `GoToChapter` sent
  before it is known is refused. Both are mpv's property events arriving after `file-loaded`; a synchronous read
  would remove the gap and `mpv-wgpu-player` offers none for them. Ends if it does.
- **No position is reported while a seek is in flight.** The position mpv reports between a seek and its
  `playback-restart` is where it was, so the driver holds its reports until `SeekDone` (or `Ended`). It
  is what lets a restored place be applied without the start of the file being reported, and kept, in
  front of it.
- **A recording's place is kept once it has moved a second or changed a setting, and never while opening.**
  `views/arrive/` compares what the player reports with what was last kept, and keeps nothing until the
  stage has left `Opening`, so a player's first report cannot overwrite the place a file was left at.
  A place is put back with instructions sent at once, which the driver holds until the file opens.
- **A recording left behind is released, and one ahead is never played.** `StageView::LEAVING` is `Release`
  for the media view: the document the window leaves is dropped (so its player ends) rather than stashed
  for a quick return, and a preload carries no player, so a neighbour recording does not open.
- **A frame is saved only by the window that plays the file.** The sheet lists a frame only for a video with a
  player, but a background session has no window to ask, and a video with no picture track still lists one:
  the player's message is the failure. Ends when a frame is taken from the file without a window (a decode
  plugin).
- **A media export shows no progress and the window cannot stop one.** `ExportRequest::progress` and
  `ExportHandle::stop` exist and are tested, but no view shows a progress or offers Stop, so the desktop task
  reports only how it ended. Ends with the export pipeline's progress sheet (PLAN phase E).
- **The desktop has one now-playing entry for every player.** It shows the session that last started playing,
  and its controls act on that one. Two windows playing at once share it. Next and Previous are not
  offered (`skip` is `Cannot`): walking the sequence is a window's. `Raise` does nothing; `Quit` ends
  the viewer.
- **The volume slider is scaled to 150 percent.** The recording's own level (100) sits at two thirds of the
  slider, since mpv amplifies to 150.
- **The audio driver is `ANYVIEW_AUDIO_OUTPUT`.** `auto` (the default), `pulse`, `pipewire`, `alsa` or `null`,
  read once into `Env`; a name that is none of them is said and ignored. `null` plays nothing: it is how the
  tests and a run on a machine with a person asleep nearby are made quiet.
- **A process that plays with no window stays up.** `Play` (the command line or the bus) starts a player with
  no window, held by `ui_blitz::AppHandle::hold`; stopping it from the now-playing entry (or its recording
  ending) lets the hold go, and the process exits one `WARM_FOR` later if no window opened.
- **A pool shared by several back ends has one worker scratch per back end per thread.** A back end whose
  scratch is large (pdfrum's `RenderSession` caches) is held by every worker that ran one of its jobs, up
  to the pool size. Ends if memory shows it: give that back end its own smaller `Pool`.
- **A bus activation starts the viewer with no window.** `dist/org.bardo.Anyview1.service` runs `anyview` with no
  arguments (its `Exec=/usr/bin/anyview` assumes that install path), and the call that caused it arrives once the
  name is owned. A bus-claiming process with no file now starts its event loop at once with no window
  (`launch_idle`, `LastWindowClosed::StayFor(WARM_FOR)` counting from the start) and each request opens a window
  through the `AppHandle`; a launch with no files and no bus is still a usage error, answered before the loop
  starts. The windows carry the desktop
  application id `org.bardo.Anyview`, for which no `.desktop` file is shipped yet: add a `org.bardo.Anyview.desktop` entry
  (with `MimeType=` for the families and `Exec=anyview %F`) with the package.
- **Requests the host does not carry out.** The few `HostRequest`s and file actions with no effect are logged as
  "not carried out" (`host::Declined`) and, where a person should hear of it, told too (`feedback`): `Present` of a
  quick look or a background session (a window becomes a window or the mini window, nothing offers the others),
  `Run(CopyFile)` (the clipboard of `ui-blitz` holds text only, so the palette hides Copy File until it can hold a
  `text/uri-list`; a patch for the toolkit's `Clipboard` is the way), `Run(Print)` of anything that does not print and the
  edits of a kind that has none. Each ends with the feature it waits for.
- **A renamed file keeps its window and its place.** The host tells the window (`Edge::moved`) and the window opens
  the file again under its new name, where the person is; the folder's list the arrows walk still holds the old
  name until the next listing. After `Trash` the window still shows the file.
- **Share is mail only and print is a PDF.** `Task::Share` uses the first `ShareTarget` (`Mail`); `Task::Print` hands the
  PDF file's bytes to the portal.
- **The thumbnail cache does not paint first.** The platform's `ThumbnailCache` is not looked up at launch: the
  load machine has a `Peeking` state and a `PeekFrame`, and nothing in the window or the binary feeds it. Ends with
  a probe job that answers the cached thumbnail before the open (the views' load flow), and the launch budget's
  first-content time then counts it.
- **The first folder is listed before the first window.** `Opening::around` reads the whole directory (and sorts
  it) of the first file before the window can be built, because `Launch` carries the sequence; on a folder of
  tens of thousands of files that is felt. Ends if `Launch` takes the sequence late (a `Start` input after the
  window is up), as the arrow keys already take it.
- **Appearance, window size, history cap and the store folder are constants.** `Appearance::default()`, 1000 by
  700, `HistoryCap::DEFAULT` and `anyview_store::STORE_FOLDER` (`<data>/anyview`, which the launcher reads by the
  same constant) are not settings. Ends with the toolkit's `22-SETTINGS` keys.
- **`anyview-fs` stats a path before it opens it.** `open_regular` refuses a FIFO by `stat` first, so a path swapped
  for a FIFO between the `stat` and the `open` still blocks the reader's thread, and `ReadAt::len` (infallible in
  `anyview-core`) reads 0 when the open file's metadata fails. Opening with `O_NONBLOCK` closes the first and needs
  a platform flag the crate cannot name without `libc` or `unsafe`; a fallible `len` is a core trait change. Ends
  when either is wanted.
- **The trash is not behind `anyview-platform`.** `Trash` and `SystemTrash` (the `trash` crate, pure Rust on
  Linux, no bus) live in the binary because the crate is cross-platform. Ends if a platform needs its own: the trait
  then moves to `anyview-platform` beside the others.
- **`trash` is below the pinned block.** It is `anyview`'s alone, MIT: it joins the toolkit's
  `docs/workspace-deps.toml` when the shell needs to trash a file.
- **The cold launch is over its budget, and the GPU stack is the reason.** PLAN section 7 sets 150 ms from the
  process starting to the first content of a JPEG cold, and 50 ms warm. Measured 2026-10-03 on the release binary
  with a real window (KWin on Wayland, a 1058 x 618 JPEG, no bus, 8 runs, a machine other builds were also using,
  so +-10 ms; method and the step table in the toolkit's FINDINGS, "Cold start of the first window"): the first frame is
  painted 190 to 200 ms after the process starts, of which `wgpu::Instance::new` (77 ms) and the adapter probe
  across every backend (60 to 68 ms, the GL one can never succeed under the renderer's `display: None`) are 140. The
  picture is ready about 8 ms after the first frame (`tests/launch.rs` below), so first content is near 210 ms.
  With `WGPU_BACKEND=vulkan` in the environment the first frame is at 127 to 150 ms, first content at about
  140 to 160 ms: near the budget, not yet under it every run. the toolkit could not cut it (no `set_var`, the renderer
  reads the backends from the environment only; a thread loading fonts, a GPU warm-up thread and building the
  renderer last were each tried and gained nothing beyond noise). Since the toolkit 120f2341 (its 3c1ccd81, on the
  blitz fork's 063ff2b6 and the anyrender fork's d4ae3885) a window probes only the platform's primary backend
  (Vulkan on Linux, Metal on Apple, DX12 on Windows) and falls back once to wgpu's full set when that finds no
  adapter, so a GL-only machine still draws; `WGPU_BACKEND` still wins. That is the `WGPU_BACKEND=vulkan` case
  above without the environment, so first content is expected near 140 to 160 ms. Not yet measured on the
  owner's session: in the virtual KWin the tests use, every variant takes about 290 ms to the first buffer, so
  the gain does not show there. The launcher sets no `WGPU_BACKEND`.
  Warm: a request forwarded to a viewer with no window open has its window created 30 ms after the
  second launch started (`anyview file` to the compositor's map, 5 ms of it the forwarding), 33 ms with the first frame,
  inside 50 ms; a viewer with a window open and the arrow key to the next picture's first frame is 4.5 to 4.8 ms.
  The bare process (`anyview --help`, exec to exit) is a median 1.1 to 1.4 ms. `crates/anyview-app/tests/launch.rs`
  (ignored; `cargo test --release -p anyview-app --test launch -- --ignored --nocapture --test-threads=1`) runs under
  `ui_harness` (no window, no compositor) and holds the ratchet: 300 ms cold, 15 ms warm and 5 ms for the bare
  process, to be lowered whenever a run beats them and never raised. Two more are in the same file, with ratchets
  whose first run is still to be set from a quiet machine: a one-page PDF's cold peek (500 ms, the launcher's own
  time budget) and the first frame a seeded thumbnail cache paints for a 3000 by 2000 noise PNG (300 ms, printed
  beside the decode's own time). Their numbers go here once they have been run.

- **Only the viewer asks the plugins, and the launcher never says `Needs`.** The viewer builds `Plugins` once from
  `Env` and uses them for playing, the facts of a recording and its exports; a recording nothing plays opens as
  its facts with the `Needs: anyview-mpv` row. The launcher's pane (`anyview-peek`) still names its built-in
  readers only, so a kind that will need a plugin (HEIC, RAW) shows its type, size and date there without the
  row. Ends when the peek registry takes the registry and a kind with no back end shows the row.
- **A recording's facts cost a plugin start each time it opens.** `MediaPlugins::reading` runs the FFmpeg plugin's
  probe (about 130 ms of its own and then `ffprobe`) before the player starts, and `offer` starts it again for its
  greeting; opening the same file twice pays both twice. Ends with a cache of the greeting per run, and of the facts
  per file version, if it is measured to matter (it is not yet). Without the plugin the pure-Rust header
  reader answers in a few milliseconds.
- **The viewer's facts for a recording have no length for the seek bar.** `MediaStarted::length` is `None`: the
  plugin's duration is text, and the player says the length itself a moment after the file loads.
- **The FFmpeg plugin was built and tested against FFmpeg 8.1 only** (Fedora's `ffmpeg-free` 8.1.x: aac, libmp3lame, flac,
  pcm, libopus and the experimental native opus are present; no libx264). Plan P3 says FFmpeg 5 to 8: the
  options it passes (`-progress`, `-copypriorss`, `-map 0:V`, `-read_intervals`, the JSON `ffprobe`) exist
  from 4, but no other FFmpeg is installed here to prove it, and the plugin refuses a release older than 4.
  Ends when it runs under a 5 and a 6 or 7 image.
- **A plugin that is killed with SIGKILL leaves its children unless the host kills the group.** Measured:
  ffmpeg keeps running after its `-progress` pipe is closed. `PluginProcess` now starts a plugin in its own
  process group and kills the group on drop; a host that spawns plugins some other way has to do the same.
- **A plugin start costs about 130 ms of its own, then the work.** Measured with this machine's FFmpeg 8.1: `ffmpeg
  -version` and `-encoders` together about 65 ms (ffprobe's own version is not asked), `ffprobe` of a 3 s clip about
  90 ms, one scaled frame about 70 ms. A thumbnail is a start, a probe and a frame: about 280 ms. The thumbnail
  cache hides it for a folder seen before; a first look at 500 recordings would pay 500 starts. This is the measurement the item below waits for:
  if it matters, the session mode (protocol version 2) is the fix, and a cache of the `-encoders` answer is the
  cheaper first step.
- **Trim with several video streams, or a recording whose first keyframe is after the start, aligns to the first
  video stream only.** The keyframe is looked up on the first moving picture; other pictures are copied from the
  same point. A cover or a subtitle that began before the keyframe is dropped.
- **A plugin is started for each request.** Right for the probe, thumbnail and decode of one file and for an
  export, but a folder of 500 recordings pays 500 process starts for its thumbnails. Ends if P3's measurements
  show it: a session mode (kept alive, with request ids announced in `Hello`) is then protocol version 2, and
  version 1 plugins keep working beside it.
- **A decoded picture is one 4-byte-a-pixel copy through a pipe, and one more in the host.** A 24-megapixel
  decode is 96 MB written by the plugin, read in 256 KiB chunks and cut out of the frame buffer (one memmove).
  Measured in the test it is a fraction of a second even in a debug build, so nothing is done about it. Ends if
  a real plugin's decode shows it matters: a memfd handed over a Unix socket (`SCM_RIGHTS`) removes both copies
  and is a new protocol version.
- **The manifest's programs are absolute paths.** The environment has no `PATH` (it comes in through `Env`), so
  a manifest that says `ffmpeg` would be resolved by the process's own, which is the ambient lookup the rules
  forbid. A distribution's package writes its real path. Ends if packaging wants relative names: `Dirs` gains a
  search path and `discover` resolves against it.
- **Only `FactLabel` slugs come back from a probe.** A plugin that knows more than the closed labels (an
  HDR flag, a chapter count) cannot show it; unknown labels are dropped, which is silent: the slugs are kebab-case
  (`audio-codec`, `sample-rate`), and the FFmpeg plugin's tests check that every row it sends parses as a label.
  Ends if a plugin needs a row the labels lack: the label is added to `FactLabel` first, and the plugin sends its slug.
- **The package table is static and names no distribution.** `suggested_package` maps a capability and kind to
  `anyview-ffmpeg` or `anyview-mpv`; Fedora, Debian and Flathub spell them differently or ship them as extensions.
  Ends when packaging exists to say how each names them: the table then takes a distribution from `Env`.
- **Plugin export requests carry a range and a stream and nothing else.** Fields for what P3's exports need
  (a target's bitrate or quality, subtitles, metadata) are added to `ExportRequest` as optional fields, which a
  version 1 plugin ignores. `Plugins` keeps no per-target options either: the manifest lists names only.
- **Playing needs an mpv that loads C plugins, and has run against two: Fedora's 0.41 and Ubuntu's.** The player starts
  `mpv --script=<mpv-wgpu-cplugin.so>`; Fedora builds `-Dcplugins=enabled`, and CI's `player` job runs the player's
  tests (anyview-media's driver and session, the program's `media_hub` and `mpris_bus`, the pane's) with the stock mpv
  of `ubuntu-latest` (24.04, the apt package; the job prints its version) and the plugin built at the rev
  `Cargo.toml` pins, on lavapipe, with `ANYVIEW_REQUIRE_PLAYER` making a skip a failure. Debian 13 (0.40) and 12 (0.35)
  export the render API the plugin needs (mpv-wgpu's spike) but none was run for this, and no CI job runs a real
  output, Wayland or a hardware GPU. An mpv without C plugin support fails to start (`PlayerStart`) and the stage says
  the recording cannot be played; the reason is logged and not shown to the person. Ends when CI has a Debian image,
  and when the stage shows what was missing.
- **The installer writes the path of the mpv it found.** `install.sh` puts the `mpv` on the search
  path (or `--mpv`) into `mpv.toml`, so the viewer never searches the person's `PATH` when it runs; an mpv that
  moves, or is installed later, needs the manifest edited or the installer run again. A packaged `anyview-mpv`
  writes its distribution's path.
- **`dev/media-acceptance.sh` was not run for this change.** It starts the real binary, whose event loop needs
  a display, and the plugins now have to be installed in the scratch data directory (the script writes the mpv
  manifest from `MPV_WGPU_MPV` and `MPV_WGPU_CPLUGIN`). The same checks run against a private bus in
  `crates/anyview-app/tests/anyview/mpris_bus.rs`.
- **The viewer links `anyview-peek` for header facts.** The binary's tree is now the launcher's plus the window:
  667 packages against a budget of 667 (660 before the built-in audio player and 664 before single instance over a socket: `service-locator`, interprocess and its proc macro doctest-file), with no libmpv or libav in it. Ends if the header readers move to a crate
  of their own that the binary and the peek both link.
- **Audio plays with no mpv, in a built-in player; video and Opus still need mpv.** `anyview-media`'s `audio`
  feature (on for the binary through its own `audio` feature) decodes with symphonia 0.6 and plays through cpal,
  and the binary's `media/engine.rs` picks per recording: mpv when a plugin has it (the built-in player is then
  never asked), else the built-in player when the file is audio, `playable` says its codec has a decoder and its
  first buffer decodes, and the machine has a sound output, else the facts card with `Needs: anyview-mpv (to play
  it)` as before. A machine that could play the file but has no sound output gets `Needs: a sound output (to play
  it)`. It plays MP3, AAC (ADTS, and in M4A), ALAC, FLAC, Ogg Vorbis, and WAV and AIFF PCM. symphonia 0.6.1 has no
  Opus decoder (its codecs are AAC, ADPCM, ALAC, FLAC, MP1/2/3, PCM and Vorbis), so Opus, and any file whose
  picture track makes it a video, stay mpv's. Ends if symphonia gains an Opus decoder: its feature is then added
  to the workspace dependency and `playable` passes it.
- **The built-in player is two threads and one queue.** The media thread (the actor's) decodes, converts and
  pushes into `anyview_media::Pipe`; the sound card's callback drains it, applies the volume and counts the frames
  it took, and wakes the actor as the queue runs low or a twentieth of a second has played. Position is those
  frames, so it is the card's clock: a pause, an underrun and the end are exact whatever the decoder is doing. The
  queue is a `Mutex<VecDeque<f32>>` held for one copy per callback; a lock-free ring would add a package for a
  contention that is a few hundred microseconds a second. `SoundOutput` is the seam: the card is `CardOutput`, the
  tests drain a fake by hand, and `ANYVIEW_AUDIO_OUTPUT=null` is `SilentOutput`, a thread that drains the pipe at
  the recording's pace (the only thread of ours in the crate; every window and hub test plays through it, so no
  test opens a device).
- **cpal 0.17 with no features is four packages.** `cpal`, `alsa`, `alsa-sys` and `dasp_sample` (libc, bitflags and
  cfg-if are already in the tree); 0.18 brings `mach2` 0.6 on other targets and more. The viewer's budget rose from
  660 to 664 for them; `anyview-peek` stays at 590 and the boundary script now forbids `cpal`, `alsa` and
  `alsa-sys` in its tree and `cpal` and `symphonia` in the binary's own manifest. cpal is Apache-2.0, `alsa`
  MIT OR Apache-2.0, `alsa-sys` MIT, `dasp_sample` MIT OR Apache-2.0; `cargo deny check licenses` passes with no
  exception. `alsa-sys` needs libasound's headers to build (Debian `libasound2-dev`, Fedora `alsa-lib-devel`; the CI
  list has it) and the binary links libasound at run time: an audio device library, no codec (`dev/no-linked-codecs.sh`
  passes). PipeWire and PulseAudio answer through libasound's `default` device. `ANYVIEW_AUDIO_OUTPUT` names no
  other host: every name but `null` is the card.
- **What the built-in player does not do.** It plays at the recording's speed (a speed instruction is answered with
  1x), has one track and no chapters, shows no cover (the card is the title and tags), saves no frame, and does
  not step frames. AAC is the low-complexity profile only; a file symphonia marks HE-AAC or USAC is mpv's (untested:
  no encoder here writes one). The sound is converted to the card's format only when the card has no stream at the
  recording's own rate and channels (it asks for those first): a linear resampler and a plain channel mix, which is
  enough for a card that does not follow the file and no substitute for mpv's. Ends if a resampling crate is accepted
  into the budget.
- **Seeking is accurate, and slow where the container cannot seek.** Every seek is symphonia's accurate mode: it
  lands at or before the target and the decoded frames before the target are thrown away, so the first sample after
  a seek is the one asked for (tested on the counter in WAV, AIFF and FLAC to the sample). A container that answers
  with a seek error (ADTS has no index) is read again from its start and decoded up to the target; for an hour-long
  ADTS file that is seconds on the media thread, never on the UI's. Lossy codecs land within a frame of the target.
- **Lengths are the container's.** ADTS AAC and AAC in M4A written without gapless information run the encoder's
  priming and padding long (2.176 s and 2.128 s for 2 s of the fixtures); MP3 with a Xing header and FLAC, WAV, AIFF
  and ALAC are exact. A recording with no stated length plays, says its length when it ends, and has no seek bar
  until then.
- **A decode error stops the recording with "The player stopped", a damaged packet does not.** One packet that fails
  to decode is skipped, as symphonia advises; sixty-four in a row, a read error or a card that fails (unplugged) is
  `MediaEvent::Failed`, which the stage shows as "The player stopped", and nothing more plays. A panic in either
  player is caught at `media/guard.rs` and is the same failure, so it never ends the thread silently.
- **Not checked in tests: the real card.** No test opens a device. What was not seen: sound on real speakers,
  PipeWire's and PulseAudio's behaviour through libasound under a seek or a pause, the media keys and the desktop's
  now-playing widget with the built-in player (the window test presses `MediaControl`s on the fake entry), and a
  card unplugged while playing. Ends with a run by hand on a desktop.
- **A plugin is not sandboxed.** A plugin runs with the person's own rights, as the program
  they installed. The viewer bounds what it will accept (1 MiB of JSON, 512 MiB of pixels, a time limit on
  silence) and nothing else. Ends if plugins come from outside the distribution: a sandbox (bubblewrap, or
  Flatpak's) wraps the spawn.
- **The install of a missing tool has only run against the toolkit's fake installer.** `HelperHost::provide` is tested through
  `Installer::Fake`; no test and no author has yet run `Installer::PackageKit` against a real PackageKit and polkit
  (a real install is a change to the person's system, and tests never touch it). Ends when it has been tried once on
  Fedora, and on Debian or Ubuntu and Arch: open a HEIC with `heif-dec` and `heif-convert` absent, press Install…, and
  the password prompt, the install and the reopened picture are the whole of it.
- **Some package names in `dist/helpers/anyview.toml` are unverified.** The Fedora names were looked up with
  `dnf repoquery --whatprovides`; the `apt`, `pacman` and `zypper` names are written from memory of the distributions'
  package lists, each marked in the file. A wrong name is `NotFound` in the sheet, which names the package to look for,
  and installs nothing. Ends when each is checked on its distribution (README's table says "check" for the same ones).
- **A tool outside the folders of `PATH` is not found, and an mpv outside `/usr/bin` is not used.** The probe is
  the toolkit's: an executable of the declared name in a folder of `PATH`. The mpv plugin's manifest names one absolute mpv,
  the one on the search path when `install.sh` ran, else `/usr/bin/mpv`; an mpv installed elsewhere afterwards
  leaves the row and Install… in place. Ends when the manifest may name `mpv` for the viewer to resolve, or the
  viewer rewrites it when a tool appears.
- **Installing FFmpeg reopens the recording, and a playing one starts again.** The export sheet's "nothing to export
  yet" offers Install… for FFmpeg; the exports on offer are read when the recording opens, so the install reopens it
  (`ViewerIn::Reload`, with the recording's place not kept). Ends when `MediaOffer` can be read again without
  restarting the player.

- **A text is edited whole, up to 8 MiB.** `EditText::read` holds the file in memory as a piece table's original,
  so editing never reads the file again and a save of the file under it cannot change what the pieces point at.
  A larger file is not offered for editing (no technical reason is shown). Ends if a file people edit is larger,
  which wants the table over a ranged source and a streamed save.
- **Wrapping is remembered for the window, not across launches.** The last choice for plain text, Markdown and
  code is kept by the window and used for the next file of the kind; no `viewer.*` setting stores it yet.
  Ends with the desktop settings keys.
- **A selection across lines draws no box over the line numbers only because the editor drops them.** The edit
  surface boxes every run of text between a selection's ends, the gutter's included; `families/text/edit`
  drops the boxes left of the text. the toolkit's `edit_tree` can leave unmarked text out itself (a small patch to
  `ui-blitz`'s `edit_tree.rs`, not in v0.3.1); nothing here waits for it.
- **Find in a pane is the host's palette, fed through the handle.** A pane draws no palette and lists no Find command
  (the host owns ⌘F), and its capsule has no Find button. The host opens its palette in a find mode, feeds each query
  to `PaneHandle::find` (the link sends the stage's own `find_input`, as the window's palette does through
  `find_synced`), lists `PaneHandle::hits` (`Command::FindHit` rows from the family's `hit_lines`, a few and then
  "Show All", which the host answers with `HitList::Whole`), runs a picked row with `run`, and calls `end_find`
  (the stage's `dismissal`) when it closes the mode. Picking a hit leaves the find up with its marks, so the host
  must end it; Esc in the pane ends it too. The hit rows are kept as the stage's find has them, so a document
  that changes under a find needs `find` sent again (see "Find hits are addressed by index").
- **The palette's scope is not in the toolkit's machine.** `PaletteState` holds the query and the highlight only, and names a row by index;
  whether the palette lists commands or a find's hits is `Viewer::palette_scope`, stepped with it by `step_with_scope`,
  which handles the three inputs that change the scope (opening as a find, the Find row, "Show All") and hands the rest
  to the toolkit. A second host with a scope of its own (a bar with tabs) will want the same, and then the scope belongs in
  the toolkit's machine as a type parameter; until a second one does, it stays here.
- **A pane's activity is its own only under a `look` feed.** Without a feed the pane takes the host's tokens and draws
  in the host's `Ds` root, whose `HostSignals.activity` is the host's window, so the pane cannot mark its selection
  and caret at rest without marking the whole window. With a feed the pane is a `Ds` root of its own and provides
  `HostSignals` with its own `activity` (the host's modality and scale shared), set from `focused`. Ends if the toolkit
  scopes activity to a subtree.
- **A pane's focus loss is read from `focusout` and `focusin`.** The root asks to give the keyboard back when its
  `focusout` was not followed by a `focusin` (focus moving to one of its own parts), checked after the event pass; blitz
  has no related target to read. The pane's own menu and palette are drawn in a layer outside the root, so focus going
  into one, or dropped when one closes, does not count. Tab leaving the pane is caught the same way only if the pane
  lets Tab move the focus.
- **Two panes on one GPU device are tested on lavapipe and a harness window only.** `TextureLayer` and `use_gpu` use
  the the toolkit window's device, which the host's renderer shares. `tests/pane/playback.rs` hosts two panes in one hybrid
  harness window (one offscreen wgpu device, the harness's own, which `use_gpu` returns to both), plays a video in each
  with the real mpv and checks both pictures reach their textures on that device. What is still unmeasured is a real
  output: a compositor's surface, a hardware driver, the host's terminal drawing beside the panes, and whether one queue
  holds under a long play. Ends with a run on a real output.

- **A recording plays in a pane only where a host gave the pane a player, and no host has played one yet.**
  `PaneEdge::with_player` (feature `player`) and `Seams::with_media` start the player of `anyview-media-host`, and the pane then
  stops handing recordings to its host as `OpenElsewhere`. The tests cover the hub's choice of whom to pause (the table
  in `focus.rs`), the boundary and the manifests, that a pane with a (scripted) player shows the media stage and hands
  nothing to its host while one without hands the file over, and, with the real mpv (CI's `player` job; skipped
  elsewhere), two panes in one window each drawing a video into its own texture and the hub pausing the first when the
  second plays (`tests/pane/playback.rs`). That test sends play and pause to the players' lines as the stage's controls
  do, not by clicking the pane's capsule, and runs sound off (`AudioDriver::Null`). A pane has no desktop now-playing
  entry (`MediaHub::standalone` shows none), no facts of its own for a recording (`FixedMpv` reads none, so the info panel
  shows what the file says of itself) and no built-in audio player (a sound card is not in the pane's tree): with no mpv a
  recording shows the row that names it. Ends when temor has played a video and two panes in one window, and the facts and
  the entry are wanted.

- **Turn On… exists only where Settings answers.** The button opens `extension:<id>` through Settings'
  `org.freedesktop.Application` action `open-target` (the call the launcher makes), offered only when the platform
  has a session bus (`DesktopService::Settings`). A third-party plugin that is off and has no package in
  `missing.rs` reads as unserved in the viewer's engines (the player, the writer), because those carry a
  `MissingPlugin`; pictures say "turned off" for any plugin. Ends when `MissingPlugin` is not what the engines carry.
- **The old flat plugin manifests are read for one release.** `anyview/plugins/*.toml` is read, with the four shipped
  ids mapped to their Extension ids (`discover.rs`, `legacy`). Ends in the release after this one: delete `legacy`,
  `shipped_extension_id`'s use in `anyview-platform`, and `remove_legacy_manifests` in `dist/uninstall.sh`.

## Standing facts

- **A capsule thins itself to the stage's width, and the toolkit's capsule has no overflow of its own.** the toolkit's capsule is as
  wide as its slots (the media one is `calc(100% - 32px)` up to 640, its progress bar at least 120), so each family ranks
  its slots and `families/capsule_fit.rs` drops the least important rank at a time until the rest fits
  `StageCx::area` (the widths are the toolkit's tokens: a Large button 32, a gap 4, padding 8, a readout 36 at least, a divider
  9, a level 96). The media capsule loses the export, the speed, the length, the level and then the clock, in that
  order; the PDF's, the find, the fits and the zoom; a picture's, the rotate buttons and the zoom. The whole video capsule is 640 with the toolkit's 120 px bar (v0.2.21) and the widest a capsule goes is 640, so the export
  comes back on a stage of 672 and up and goes first below that; `SCRUB_LEAST` follows the toolkit's bar. There is no mute button, so a stage
  under about 490 px (a window at its least width, or a wider one with a panel open) has no volume control in the
  capsule; the system's volume is still there.
- **The missing-tool sheet is the toolkit's, and its pieces are not where the guide says.** `HelperSheet` and `HelperBody` are
  exported by `ui_shell::prelude`, not by `ui_shell::helpers` (which holds `model::HelperPhase`). The sheet's one rule,
  `.ds-helper-progress`, is in the shell's stylesheet, so the viewer's `Ds` root is given `ui_shell::stylesheet()` as
  its `sheet`. `ui-helpers` names zbus with no runtime feature; in the viewer the tokio feature `anyview-platform`
  enables is unified in, so `Helpers::provide` must run on the platform's tokio runtime, as `Task::Provide` does
  (`subscribe` is runtime-free).
- **`Availability` is only as live as someone's `refresh`.** `ui-helpers` announces a change only when `Helpers::refresh`
  (or `provide`) is called; nothing watches. The viewer watches the folders of `PATH` with `notify` (`host::PathWatch`,
  a burst settling for 750 ms) and calls `look_again` after each, and records what is there once at start so only changes
  are news.
- **Spreadsheet and office peeks add `calamine` and `quick-xml`, and the budgets moved for them.** `anyview-text` reads
  XLSX, ODS and XLS through `calamine` (MIT) and `anyview-archive` reads office metadata through `quick-xml`; both are
  outside the toolkit's pinned block. On top of the 600 and 670 the other readers left, they take `anyview-peek` to 605 packages and `anyview` to 675 in
  `scripts/check-boundary.sh`: calamine and quick-xml for XLSX and ODS, with the crates they pull in. A workbook larger than the viewer opens, and a JSON file larger than the peek budget,
  are `Unsupported`, not damaged.
- **The `[patch]` sections are the toolkit's, copied.** The root `Cargo.toml` carries the toolkit's `[patch.crates-io]` (the
  vello and anyrender forks) and its `[patch]` path entry for `blitz-embed`, because a
  patch applies only at a workspace root and `anyview-ui` now names the render stack through `ui-blitz`. A
  change to either block in the toolkit's root is made here in the same change.

- **`redb` cannot be shared between the viewer and the launcher.** It takes `flock(LOCK_EX)` on
  open and has no shared-reader mode, so the launcher could not read while the viewer ran. The
  store is JSON files replaced by rename instead.
- **A path that is not valid UTF-8 is not remembered.** `StoreWriter::record_view` returns
  `StoreError::PathNotUtf8` before writing anything, because `FilePath` stores through `PathBuf`'s
  serde, which refuses such a path.
- **One writer per store root.** The history is read, changed and rewritten; two writers would
  lose an update and share the `.tmp` name. The viewer is a single instance.

- **The pane and `wgpu`.** The plan says `anyview-peek` reaches none of `wgpu`, but the two things it needs from
  the toolkit, `TextureLayer` (`use_gpu`) and the PDF thumbnail cache (`pdf` feature), both live in `ui-blitz`,
  which depends on `wgpu`, the renderer and pdfrum unconditionally or by feature. So they are in
  `cargo tree -p anyview-peek` and cannot be forbidden there. The boundary is kept where it protects the
  launcher: its tree has no `mpv-wgpu-player`, `rsmpv`, `zbus` or `ashpd` (the script's RULES), its own
  manifest names none of `wgpu`, pdfrum, `tokio`, `anyrender` or the `blitz-*` and `vello` crates (the
  script's DIRECT table), and the pane gets the device only from `ui_blitz::use_gpu`, calling
  `Gpu::device().is_some()` without naming a `wgpu` type. The launcher is a Blitz window on the hybrid
  renderer, so it links all of it already. The dependency budget (`BUDGETS`) is 605 distinct packages (raised from 590 for the PSD,
  ICNS and OpenEXR/HDR still formats in `anyview-image`, which the peek links: `psd`, `icns`, `exr` and the
  inflate and SIMD crates `exr` needs, and one more for `roxmltree`, the EPUB package reader, and five more for `calamine` and `quick-xml`, which read XLSX and ODS);
  `anyview-peek` is 605 today, of which `ds` and `ui-blitz` are about 530 and the container codecs of
  `anyview-archive`, `skrifa` and the media parsers the rest.
- **The `[patch]` sections are copied from the UI kit's and the shell's root manifests.** `blitz-embed` points at the
  sibling checkout and the vello and anyrender crates at the UI kit's filter forks, at the revs those
  manifests name; they apply only at a workspace root, so they live in this root. They were added with
  `anyview-peek`, the first crate here that names the renderer, since cargo warns about every unused patch.
- **`Light` is `Peek` plus two conversions.** The plan writes `visit<F: Peek>`; the visitor here takes `P: Light`,
  a supertrait of `Peek` that bounds `Peeked: Into<Body>` and `Error: Into<PeekError>` (associated type
  bounds), so a generic body can turn any peek's result into the one value the pane draws without a
  second match over kinds. Every peek in this crate and in `anyview-image` and `anyview-text` qualifies by
  a blanket impl; a peek that does not has no arm in the registry.
- **`peek` and `look` never fail.** A peek that errors is `Body::Unavailable(reason)` (an `Unavailable`:
  `Missing`, `Unreadable`, `TooBig` or `Damaged(why)`) with the file's kind, size and
  date, so the launcher always has something to draw; `JsonOverBudget`, an undecodable image and an
  unreadable folder are shown that way. A PDF that pdfrum cannot read is not an error: ui-blitz answers
  with a page that says so (`PdfPage::Failed`), and `PdfThumb` draws the glyph plate.
- **A path is opened in `anyview-fs`, not in `anyview-core` or `anyview-store`.** Core does no I/O, so
  `Input::from(&FilePath)` is `FilePath::on_disk()` (the `OnDisk` trait). The adapter is its own crate because
  `anyview-store` reads extended attributes (its Windows half is the standard library's) and the headless peek must build everywhere without it; and a
  module of `anyview-peek` would be out of reach of `anyview-text`, which opens a window of lines by offset.
- **The launcher and the viewer sniff a zip with one window.** The peek's probe reads 8 MiB of a zip's central
  directory (it read 256 KiB, the viewer's own 8 MiB), so a comic or a book with many thousands of entries is
  a comic or a book in both, and the viewer's `io::probe` is `anyview_peek::probe`.
- **`TooBig`'s words name the byte counts.** The pane says "the file is 621 bytes and the preview may read
  100", the wording the golden `unavailable.html` holds. Ends when the owner words it without the limit (UX
  follows mature apps: no technical limits shown).
- **`FormatKind`'s labels are variant names** (`Pdf`, `PlainText` reads `Plain text`), so a folder's kinds read
  `2 plain text, 1 raster` and a facts-only kind with no format shows its media type, not a word. Ends if
  `FormatKind` gets `#[word(label = ..)]` attributes.
- **What the shell consumes in phase C.** `anyview_peek::look` on a worker (`PeekWorker::looking`; it probes the file and peeks at it as sniffed: the `Sniffed`
  replaces `Preview`'s `Image`, `TextFile`, `Pdf` and file-facts variants: a picture is `Body::Picture`, a text
  file `Body::Plain` or `Body::Code`, a PDF `Body::Page`, any other file or a folder `Body::FactsOnly` or
  `Body::Folder`), `anyview_peek::Card` to draw the `Arc<AnyPeeked>` it gets back, and `PeekBudget` from
  its settings. `App`, `Clipboard`, `Emoji` and `Web` stay the shell's own. The card replaces
  `use_pdf_page(path, PANE_MEDIA)` and the image `data:` URLs in
  `shell-launcher-ui/src/launcher/preview/`; see the open item on `PreviewPane` for the frame around it.

- **`infer` has no signature for** TTC fonts, MPEG transport streams, ICNS, TGA, QOI and HDR; the
  extension names them, and only when the head is binary. A text head is never reclassified by a
  binary extension, so an empty `.png` is plain text.
- **`infer`'s `webm` matcher accepts any EBML header**, and its `mkv` matcher (checked first)
  needs `matroska` in the doctype, so Matroska is recognised by magic and everything else EBML is
  WebM.
- **`infer` with default features pulls `cfb`** (legacy Office OLE containers), pure Rust and MIT,
  which is how `.doc`, `.xls` and `.ppt` are recognised by magic.
- **An iWork package and a plain zip look alike by entry names**; the application (Pages, Numbers,
  Keynote) comes from the file's extension, carried in `ZipProbe`. An iWork layout under a `.zip`
  name is an archive.
- **WebP export is lossless only** (`image` has no lossy encoder) and there is no HEIC or JPEG XL
  export: no pure-Rust encoder exists.
- **`Machine::wake` takes no params.** A machine whose timer length is a setting therefore stores
  the instant it waits for (`Shown { hide_at }`), computed with the setting current when the state
  was entered. A changed setting applies from the next step, which is what `Machine::Params`
  documents.
- **`Machine::In: From<Elapsed>` forces an `Elapsed` input on every machine.** The ones with no
  timer list it among their ignored inputs and return `None` from `wake`.
- **`PageCount::new` is not `const`**, so the PDF stage's tests build their params in a function
  rather than a `const`; every other machine's `CASES` is a `const`.

- **`kamadak-exif` reads EXIF but cannot patch it** (its writer builds a block from scratch and would
  drop the maker notes), so `anyview-image` writes the orientation entry itself: in place when the block
  has one, otherwise by copying IFD0 to the end of the block with the entry added, which moves no other
  offset.
- **`img-parts`' JPEG type stops at the end of image and moves the EXIF segment**, so it would drop the
  bytes some cameras append after the image. `rotate_jpeg` therefore scans the file's own markers and
  replaces one APP1 segment; `img-parts` is used only to splice metadata into a freshly encoded file.
- **Decoded pixels are upright, straight alpha.** Orientation is applied by the decoder (the JPEG XL
  decoder applies its own), so nothing downstream reads the tag, and an encode that carries EXIF resets
  its orientation to upright.
- **JPEG has no alpha.** An export to JPEG composites the picture onto white.
- **The image stack matches the UI kit's and the shell's locks.** `image` 0.25.10, `png`, `gif`, `zune-jpeg`,
  `weezl`, `image-webp`, `resvg` and `usvg` 0.48.1 and `tiny-skia` 0.12.0 resolve to the same versions;
  `thiserror` 2.0.21, `encoding_rs` 0.8.42 and a few others are patch releases newer in this lock. The
  crates added here introduce four duplicates inside this tree: `miniz_oxide` 0.8.9 (`img-parts`) beside
  0.9.1 (`flate2`), `hashbrown` 0.13.2 (`mp4parse`, reached only through the `avif` feature),
  `getrandom` 0.3 and 0.4 and `r-efi` 5 and 6 (`rand` under `rav1e` beside `tempfile`).
- **JPEG XL fixtures are made with ffmpeg's `libjxl`** (`-distance 0`, lossless); `cjxl` is not
  installed. The AVIF fixture exists but is decoded only under the `avif` feature.
- **pdfrum is pinned at 048515cd (PR #101), through the toolkit.** Its `thiserror` and `smallvec` are exact
  pins one patch ahead of the toolkit's older lock, so the toolkit's `Cargo.lock` moved with the pin. The facade is
  built without `edit` and `forms`: page edits and page-range writes go through `pdfrum-edit` directly,
  and the `markdown` feature (plain-layout text and Markdown) is added by `anyview-pdf`'s manifest.
- **Tiles equal the whole page.** At a zoom bucket's scale, a tile drawn with `Region::Rect` is byte for
  byte the same region of a whole-page render on the vello-cpu backend (the test compares them at 72 and
  144 dpi); pdfrum documents an occasional one-count difference on an antialiased edge, which these
  fixtures do not show. A page's device size is the truncated float product, as pdfrum computes it.
- **Page pixels are premultiplied and opaque.** pdfrum's `Pixmap` is premultiplied RGBA8, the form the
  texture layer uploads; a page is drawn on a white background, so alpha is 255 everywhere and straight
  equals premultiplied. `Raster::straight_rgba` is the form `anyview-image`'s encoders take.
- **Zoom buckets are four to the doubling.** Bucket 0 is 1000 permille, every fourth step doubles, the
  ladder runs from 11 to 64000 permille (the viewer's zoom limits), and a shown scale draws at the lowest
  bucket at or above it, so the compositor only scales down.
- **pdfrum's enums are non-exhaustive** (`LinkTarget`, `Error`), and the workspace denies wildcard arms.
  The crate matches the one or two cases it names with `matches!` and `if let` and sends the rest to
  `Other` or `PdfError::Pdf`, rather than writing a wildcard arm.
- **The test fixture is built in memory.** `crates/anyview-pdf/tests/pdf/support/mod.rs` writes a three-page PDF (text on each
  page, an outline of four entries, a link to a page and a link to a web address, a filled rectangle) with
  a correct cross-reference table, about 2.5 KB; no binary fixture is committed.
- **`Player::poll` works from a thread that does not present** (PLAN section 4b, "prove early").
  mpv-wgpu's docs say to call it "on the thread that presents"; the contract that matters is that it
  submits to the `Queue` and writes its own texture, and wgpu's `Device` and `Queue` are `Send + Sync`.
  Checked at mpv-wgpu `8880898` with libmpv 2.5.0 in the process, and again at `d017756` with the child-process
  host (Fedora's stock mpv 0.41 and mpv-wgpu's C plugin: the test passes), wgpu 29.0.4, on an
  NVIDIA RTX 5070 Ti (Vulkan): `cargo test -p anyview-app --test media_thread -- --ignored --nocapture`
  builds the `Device` and `Queue` on the test thread (the window's), builds and polls the `Player`
  only on an `anyview-media` actor thread whose wake is mpv's notify callback, posts each rewritten
  frame's view and a redraw request to the test thread, and samples it in a render pass of the test
  thread, reading it back. Result, five runs and one with `WGPU_ADAPTER_NAME=llvmpipe` (which still
  chose the NVIDIA adapter): 11 frames sampled, 9 distinct, none black, alpha 1 everywhere, every
  poll on one thread that was not the UI thread, a `Seek` sent from the UI thread reached the
  player and frames kept coming (`SeekDone`). So the media architecture of section 4b stands: one
  media thread owns the `Player`, polls it when mpv wakes it, and asks for a redraw; no frame goes
  through the UI thread. The player is built on the actor thread, so it never has to be moved.
- **The runtime adds no dependency.** The pool is `std::thread`, a `Mutex` with a `Condvar` and two
  queues; the mailbox and the actor are a `Mutex` and `std::sync::mpsc`. `crossbeam` and `flume` are in
  the lock only through other crates, and a pool with two lanes and one shared queue needs neither.
- **A raised `Stop` is the flag pdfrum polls.** `Halt` hands pdfrum `Deadline::from_flag(stop.flag())`
  (`Stop::flag` shares the core `Stop`'s own `Arc<AtomicBool>`), with `.with_budget(..)` when the `Stop`
  has a deadline. A raise from any thread ends a draw between the drawn objects of a tile, and pdfrum
  answers `LimitExceeded::Stopped` (or `Time` for the budget), which is `End::Stopped`, never `Failed`.
  pdfrum never lowers a flag, so a `Stop` is one job's: a worker makes a `Halt` per job. Reading a page
  (preparing it) is not interruptible by the session's deadline, so a stop that lands there is noticed
  when the read ends, and a page read cut short is not kept.
- **A worker reads a page once per zoom.** `PdfWorker` keeps the `OwnedPreparedPage` of its last tile
  batch, keyed by (document, page, zoom bucket), and reads again only when that key changes. It holds the
  document's `Arc` through the page; the cache is dropped when the worker is given another document.
  `PdfWorker::pages_prepared` counts the readings, which is how a test sees the reuse.
- **A `TextureLayer` swallows a click.** Blitz hands the pointer to the `<object>` a layer is and goes no
  further up, so a button or row around a picture never hears its click (a press, a move and a drag do reach
  an ancestor). The PDF panel's thumbnails lay a transparent cover over their layer for the click to land on;
  the page tiles need none, because nothing clicks them (a link is an element above them).
- **A scroll gesture carries the modifiers held** (`Gesture::Scroll::held`, the toolkit), which is how the wheel
  under Control zooms the PDF and the wheel alone scrolls it; a pinch zooms about the pointer.
- **A PDF's scale is device pixels per point,** as an image's is device pixels per texel: `Actual` draws a
  point on one device pixel (72 dpi) whatever the screen's density. `Fit` is the whole of the largest page
  inside the room (kept 16 logical pixels from the edges), `Fill` is the widest page across the room's width
  (the capsule's Fit page and Fit width). A zoom between the ladder's steps draws at the next step up and the
  texture is sampled down to size.
- **A PDF's tiles are a bounded cache.** The window holds the textures the workers uploaded under 192 MiB
  (`families/pdf/cache.rs`), letting go first of the zooms farthest from the one on screen and then of the
  pages farthest from the reader, never of a tile the room or its preload margin wants. While a new zoom
  draws, tiles of the old one are drawn under the new ones wherever a new tile is missing (`scene::drawn`).
- **A PDF's jobs borrow renderer scratch from the document.** The job seam gives a worker no state of its
  own (`Work::run` has no worker argument), so `PdfDoc` keeps up to 16 `PdfWorker`s that a job takes and
  returns; the batch of a page that follows a batch of the same page and zoom tends to find the page the
  last one prepared. The binary's `Pool` has its own per-thread scratch for back ends that run through
  `Runner`; moving the PDF to it only changes where `with_scratch` gets its worker.
- **A link opens only what a PDF may ask for.** `HostRequest::OpenUri` is made for `http`, `https` and
  `mailto` addresses; a `file:` link, a script or a named action is ignored, and a link to a page is a jump.
- **PDF work runs in the lane the stage wants it in.** `Work::lane()` (`WorkLane::{Visible, Preload}`, from
  `anyview_pdf::Priority`) is mapped to the pool's `Lane` by `seam/workforce.rs`, so the tiles of the room run
  before the tiles read ahead, thumbnails and links; the stage also ends (`Stop`) the batches a scroll left
  behind.
- **The windows follow the desktop's appearance, but the Space look is the root's default.** `Look` carries
  theme, accent, motion, the system's scheme and contrast, and the material and typeface keys; `Ds { look }`
  (a `SpaceLook`) has no key in `appearance.toml`, so it stays the default. A change of the file or the portal
  reaches an open window through `Appearances` and `LookFeed`; the first read of the portal is awaited before
  the first window, so a dark desktop does not flash light.
- **`ui-settings` brings `zbus` to the binary only.** `anyview-ui` takes `Look` as data and does not name
  `ui-settings` (its rule forbids `zbus`); the binary converts `Environment` to `Look` (`host/appearance.rs`).
  `ui-settings`' `tokio` feature is on, matching the pinned `zbus`.
- **`the toolkit/docs/workspace-deps.toml` has drifted from the toolkit's `Cargo.toml`.** The doc still pins blitz-embed
  54b7908 and lacks the fork comment, `proc-macro-crate` and the zbus note; anyview took the doc and moved only
  the blitz-embed rev to the toolkit's 43a6030.
- **`install.sh --set-default` is not undone by `uninstall.sh`.** The default is a line in the person's
  mimeapps.list; a default naming a missing entry is ignored by the desktop. The default covers images, plain
  text, Markdown and PDF, never HTML, tables, audio or video.
- **`tar` is taken from the pinned block with its default features.** A workspace dependency cannot switch
  them off for one member, so `anyview-archive` now also builds `tar`'s `xattr` support (one more package, `xattr`).

- **Books show one section at a time, in a sealed frame.** An EPUB chapter is rebuilt from an allowlist and
  drawn like a Markdown page; a comic page is a `data:` image fitted to the room. Not supported: fixed-layout
  EPUB (it reads as reflowable text), EPUB scripts, audio and video, embedded fonts (`@font-face` is dropped,
  so the system's faces draw), links between chapters (they are inert), CBR (RAR has no permissive decoder),
  encrypted books, and in a comic anything but PNG, JPEG, GIF, WebP and BMP pages. A page is decoded by the
  renderer on the UI thread, so a very large page can hitch a turn. The reading position is the chapter, not
  the scroll inside it. Ends when a section can be scrolled and zoomed by its own machine.

- **Feedback is a toast and a log line, from one seam.** `host/feedback.rs` words every outcome from the task that
  ran (`Doing`) and how it ended (`Outcome`); the window's end of the task asks it. The wording is the host's, the
  drawing the window's (`Done::Notice` to the toolkit's `Toast`), and what the system said stays in the log. An export, a
  duplicate and a copy say the name they took and offer Show in Folder.
- **A launch with no file waits 400 ms for the bus.** A process the bus starts has no file of its own and the
  request that started it arrives just after, so the welcome window opens after `WELCOME_AFTER` unless another window
  has by then; a second launch with no file opens the welcome window at once. Ends when the bus says which kind of
  start it was (`DBUS_STARTER_ADDRESS`, read through `Env`).
- **A row picked in a table or a tree keeps Left and Right.** The arrow keys, Page Up and Down, Home and End move
  the cursor (`RowStep`); while a row is picked Left and Right walk nothing, and Esc puts the cursor away so they
  walk the folder again.
## One home for the player (anyview-media-host)

- **The player is two crates and a thread rule.** `anyview-media` is the session and the driver over the person's mpv
  (child process; a memfd ring on Linux through `mpv-wgpu-protocol`); `anyview-media-host` runs it for the views
  (`PlayerHost`, `MediaHub`, the media thread), and is the only library that starts a thread, through
  `anyview-runtime`'s `Actor`. It was `anyview/src/media` until a pane needed it: a library cannot depend on the
  binary, and `anyview-media` cannot hold it (that crate names neither the views nor the platform crate nor tokio).
- **One source of sound is the hub's policy, and the viewer's windows do not use it.** `AudioFocus::Exclusive` pauses
  every other session when one starts playing; a window of the viewer is `Shared`, as Preview and QuickTime windows
  are. A pane hub (`MediaHub::standalone`) is `Exclusive`. A session paused this way is ignored if it reports
  `Playing` once more before it reports the pause (`focus.rs`).
- **Licences.** The crates are MIT OR Apache-2.0 and link neither libmpv nor libav: mpv runs as a child process, so
  its GPL is the person's own program's and not the crates'. `deny.toml` needs no change (no GPL crate enters the
  tree; `symphonia` and `cpal`, behind `audio`, are MPL-2.0 and Apache-2.0). What is not a crate's concern is
  shipping mpv's C plugin (`mpv-wgpu-cplugin`, MIT OR Apache-2.0), which is loaded into the person's mpv: a package
  that ships it beside mpv is the packager's to review.

## Tables

- **A `VirtualTable` has no scroll-edge of its own.** Its header sits above its `Scroller`, so it stays put, but the
  hairline under it once the rows scroll is the consumer's: the table view reads `scroller.scroll().offset` through a
  `use_memo` (so only the flip from zero re-renders it) and sets `data-scrolled` on its root, which `data.css` styles.
- **A component that returns early must have made its hooks first.** `TableContent` returns the "no rows" empty state
  for an empty sheet; a workbook can have an empty sheet 0 and a full sheet 1, so `use_scroller`, the order's
  `use_memo` and the scroll-to-top effect all come before that return, or the next sheet would find fewer hooks.
- **Sorting is a permutation made on a worker.** A header press sets the sort in the stage machine, so the header
  shows its arrow at once; the view submits `Job::Sort`, which reads the column window by window (`Table::column`),
  keeps a key and a row number for every row (`sorted_rows`: numbers as `f64`, text lower-cased and cut to 64
  characters, blanks last whichever way it runs) and answers `Done::Sorted`. The rows stay in their order until it
  arrives, then swap. `arrive` keeps an answer only while the file is the one shown and the stage is still sorted by
  that sheet and column, so a press that replaced it drops it; a sort the load's `Stop` cut short answers nothing.
  The view shows no busy cue while it waits.

## Saves, versions and the install receipt

- **Editing text keeps the file as it was, apart from the edits.** The text is read as UTF-8 (a UTF-16 or
  Windows-1252 file is refused in words, and so is a file with bytes that are no text), its byte-order mark and its
  line endings are written back as they were (a line break the person types follows the first break of the file,
  and pasted text is brought to it), and the write is the store's: the original is kept as a version first, so
  Revert To undoes a save that was a mistake. A file that another program changed while it is edited is told to the
  person; with no changes of their own it is read again, with some, Save asks before replacing what the other
  program wrote. A save of the text moves the stamp the window knows the file by, so the window's own write never
  reads as another program's (`Settle` in `views/shelf.rs`).

- **Save and store limits that stand.** A save keeps the mode, owner (where the process may chown), extended
  attributes and ACLs, and writes a file with other hard links in place so the links stay one file; that write is
  not atomic (the original is kept first). A directory fsync that fails after the rename is
  `Durability::Unconfirmed`, logged by the host. Version listing skips a damaged sidecar silently. The store is
  capped at `DEFAULT_CAP` (2 GiB), pruned oldest first and never a file's newest version; no version is
  pruned by age when the clock is over a year past the newest one. A kept version is not made again when it is
  identical to the file's latest. A save refused for a read-only file is `Io { op: Permissions, kind:
  PermissionDenied }`; `anyview_store::is_read_only` is the query a window uses to disable edits. Rename's no-replace
  falls back to a look-then-rename for a folder on a file system without `RENAME_NOREPLACE` (the one window left).
- **The resume store has several writers, so writes lock.** The viewer and a program embedding it (temor's
  pane) may both record a view. `StoreWriter::record_view` and `save_resume` take an exclusive `flock(2)` on
  `<root>/.lock` through `rustix::fs::flock` (already a dependency, so no new crate), read the history or record
  now on disk, merge only their own entry, and replace the file by write-to-temp, fsync, rename. The last writer
  wins per file entry, never per store. The lock belongs to the open file, so the system drops it when the
  holder dies (a crashed writer cannot wedge the store), and it also excludes a second writer in the same
  process. Readers (`read_history`, `load_resume`) take no lock: a rename is atomic. A temporary file a crashed
  writer left is `<name>.tmp`, never listed (only `.json` is) and truncated by the next write. Platforms: Linux
  and macOS use `flock`, which both have; `flock` can be unreliable on NFS, where a store would not normally be.
  `anyview-store` names `rustix` and `std::os::unix` only in `src/sys/unix.rs`; `src/sys/windows.rs` does the
  same with the standard library: the lock is `File::lock` (`LockFileEx`), the mode is the read-only flag, a
  save is always by replacement (a file's other names are not counted), a no-replace rename is a hard link,
  the origin of a download is the `Zone.Identifier` stream, and a leftover temporary file is never swept
  (a process's life is not asked).
- **`dist/install.sh` writes a receipt** (`<prefix>/share/anyview/install-receipt`) naming the files it wrote and
  the directories it made; `uninstall.sh` removes exactly those, directories only when empty. An install from
  before the receipt is removed by file names, as it was.

## The agent layer (the intents router)

- **The intents router's crates are taken from bardo.** `action-*`, `provenance` and `account-core` come at bardo's
  one tag (before the monorepo they were git dependencies at pinned revs, 30aa26b8 and 260a14d), so Cargo keeps one copy
  of each, and the memory and model crates they pull in come through them. Bardo is public, so a plain checkout of
  anyview builds. Owner: the intents router.
- **The action is `anyview.file.open`, not `file.open`.** The router's `validate` (in `action-manifest`) requires the action name to start with the
  app's last element lowercased (`ActionOutsideApp`).
- **The manifest TOML is read by the router's registry, which brings cedar.** anyview reads it with `toml` and
  `action_manifest::validate` (what the registry's parse does) and the test checks the shipped file that way;
  `agent-eval --check-skills` is the check with the router's own code.
- **Only one intent.** `Request::Peek` (quick look) would fit a Read action but `Target::Files` cannot say "exactly
  one", so it is left out; revealing or focusing a document has no request today. Open with no files is not
  declared: the router refuses an empty `Files` target.
- **Not offered yet:** the window context (what is open, the page) is reported private; a real snapshot waits for a
  ds context model.

- **The viewer's package budget is 682 (was 670).** the router's app side brings twelve packages, all behind
  `desktop`: action-client, action-core, action-dbus, account-core, account-dbus, provenance, memory-core, computer-use-action,
  model-provider, model-genai-names, model-vision-prep and base64 0.22.1. Most are vocabulary crates action-core names in its
  signatures, not code the viewer runs. `anyview-peek` stays at 590. Ends when `action-core` splits the app-facing
  types from the planner and reader vocabulary.

- **The viewer's package budget is 683 (was 682).** `plugin-host`, the plugin library, is one package. The plugin
  machinery it took over (the frames, the manifest envelope, discovery, the process handling) was already in the
  tree as the code of `anyview-plugin`, `anyview-plugin-protocol` and `anyview-platform`, and its dependencies
  (`toml`, `rustix`, `serde`, `serde_json`, `thiserror`) were already there, so nothing else is added.
  `anyview-peek` stays at 591: it does not reach the plugin crates. The plugin programs take `plugin-host` without
  its `host` feature, so `toml` stays out of their trees. Ends never: this is a package moved out of the
  workspace into its own repo.

- **A drag of files Viewer cannot show is not refused at the cursor.** The protocol allows it: the toolkit's drop board
  already tells the platform `set_valid_dnd_actions(&[])` for a drag that is not over a target, and the paths of a
  drag are known before the release (the `Offered` input). What is missing is a way for a target to say no to
  these paths. the UI kit's patch adds `use_file_drop_if(accepts, ondrop)`; with it the window would refuse a drag
  whose files none of the stages can show. Until then a dropped file Viewer cannot show opens its card or its
  failure screen, as Preview shows its alert. Ends when the toolkit takes the patch and the window passes the predicate.
- **The file dialog hides what it does not offer.** The FileChooser portal's `filters` hide non-matching files; a
  portal has no way to grey them out. The dialog starts on "Supported files" (`claimed_mimes` and `opened_globs`,
  the same list as the desktop entry's `MimeType`) and keeps "All files" beside it so a card for an archive or a font
  can still be opened. Ends when a portal can disable files.
- **Four types the viewer sniffs have no row in shared-mime-info under that name.** `claimed_mimes` renames them
  (`audio/wav` is `audio/vnd.wave`, `image/heic` is `image/heif`, `video/x-msvideo` is `video/vnd.avi`,
  `image/x-qoi` is `image/qoi`, and so on) and leaves `.jsonl`/`.ndjson` to a file name pattern, since the registry
  has no type for them. `crates/anyview-core/tests/anyview-core/dist.rs` checks the line against the registry where it is installed.
- **Revert To is listed for a picture or a PDF that has no kept version.** Its sheet says there is nothing to go back
  to. Ends when the window knows the kept versions of the file before it is asked.
- **`PagePoint` and `PageRect` have public fields, so a value outside 0 to 1000 can be built.** Every producer clamps
  (`PagePoint::at`, `PageRect::moved`, the PDF crate's `displayed`), and `PageRect::near` saturates, so a stray value
  cannot panic, only hit-test oddly. Ends when the fields go private behind a clamping constructor (about 50 literal
  sites across the pdf, machines and ui crates).
- **Core reads the monotonic clock and the system time zone in three places.** `Interrupt` for `Deadline` and `Stop`,
  `PeekBudget::deadline_from_now`, and `LocalZone::system` (used by `FactValue::date`); the crate docs name them. Ends
  when the deadline and zone are passed in by the host, which touches every back end that takes an `Interrupt`.
