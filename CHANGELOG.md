# Changelog

All notable changes to anyview. The format follows Keep a Changelog; versions follow semantic
versioning, with pre-releases while the program is in beta.

## Unreleased

### Library

- Pictures: TGA, QOI, Radiance HDR, ICNS and Photoshop (flattened picture) with the `image` feature; OpenEXR with the new `exr` feature and JPEG XL with `jxl`, neither on by default. HDR and EXR are tone mapped (extended Reinhard, white at the brightest value and never below 1, then sRGB).
- Markdown is shown formatted (`markdown`, on by default): a `.md` file's page holds the text a reader sees, not its source.
- Source code has its syntax marked (`code`, not on by default).
- `Text` has `spans`, `lines` and `wraps`, with `Span` and `Role` to say what a part is, and the card draws them in colours that follow light and dark.

### Plugins

- The plugins are Extensions: each installs as a folder with one manifest under `share/anyview/extensions/` (`io.github.PoHsuanLai.anyview.Ffmpeg`, `.Heif`, `.Raw` and `.Mpv`). The old `share/anyview/plugins/*.toml` files are no longer read, so a plugin package of your own should install to `share/anyview/extensions/<id>/extension.toml`.

### Names

- The app id and the bus name are `io.github.PoHsuanLai.Anyview` and `io.github.PoHsuanLai.Anyview1`, and the desktop entry, icons and metainfo are named for the app id. Installing over an earlier install removes its old-named files. Plugins installed under the earlier folder and ids are still found. A default program set with `--set-default` names the old entry: run `dist/install.sh --set-default` again.
- anyview no longer offers its actions to an assistant: its second bus name, the intents manifest and the skill are gone.
- A plugin can no longer be turned off from a desktop's Settings window, and there is no Turn On… button. The switches in `bardo/extensions.toml` are not read, so a plugin you had switched off there runs again. To remove a plugin, delete its folder (`share/anyview/extensions/<id>/` under the prefix, or `share/bardo/extensions/<id>/` from an earlier install), and give `dist/install.sh --without-plugin ffmpeg|heif|mpv|raw` when you next install.
- Installing over an earlier install keeps an earlier plugin when it cannot install the new one (offline, a failed build, `--no-build`).
- While the sidebar has the keyboard, Home, End and the arrows move in its list only; they no longer turn the page as well. Press the page to give it the keyboard.
- The look follows what the system prefers (light or dark, contrast, reduced motion, accent colour), on Linux, macOS and Windows, and `~/.config/anyview/style.css`. A theme, accent or look set in a desktop's Settings is no longer read.

### Windows

- In a low window the Export dialog keeps Cancel and Export in view; its options scroll.
- Closing a menu or the search card with the mouse gives the keyboard back to the document, and a press let go somewhere else presses nothing.

### Recordings

- Trim… (⌘T, the palette and the right-click menu) trims a video or a song in place, as QuickTime Player does. A bar comes up over the player with two yellow handles on a track the length of the recording; drag them to choose the part to keep, Space plays just that part, Return (Trim) applies it and Esc leaves. The player then shows only the part kept, and ⌘S saves it over the file with the original kept as a version to go back to with Revert To. Leaving a trimmed recording asks Save or Don't Save, and ⌘Z takes the trim back before it is saved. A video is cut at the keyframe at or before the start; a song is cut to the sample, written again in its own format at the quality it had when it could not be copied exactly. Without the FFmpeg plugin, Trim… offers to install it. Save a Copy and Revert To are now in the menus of recordings too.
### PDF

- Fill in a PDF's form as Preview does. Text fields, check boxes, radio buttons and lists of choices are live on the page: press one to type or tick it, and Tab and Shift Tab go through the fields in the document's order. A form with no fields shows nothing extra. What you fill in is held like a picture's edits (the edited mark in the title bar, ⌘Z, Save and Don't Save on leaving) and ⌘S appends it to the file, so another viewer shows the values.
- Mark up a PDF: a Markup tool beside Select and Pan in the title bar. Highlight, underline and strike through the words you drag over (yellow first, and the colours Preview offers), leave a note, draw a rectangle, an oval, a line or an arrow, or add a text box; pick a mark to move it or delete it. Marks are saved as standard annotations other viewers show. A signed document asks before it is changed, and a document that does not let you mark it offers no Markup tool. Select now selects the words under a drag.
- The marks a PDF already holds (squares, circles, lines and arrows, ink, highlights, underlines, strike-throughs, notes and text boxes) can be picked, moved and deleted like the ones you make, as in Preview. A save changes only the ones you touched, and keeps everything else the file says about them.
- Sketch draws freehand on a page, as Preview's does; it is saved as an ink annotation other viewers show.

### Editing data

- The cells of a CSV or TSV file are typed into where they are, as a spreadsheet's are. Return, a double-click, or a key typed on a picked cell types into it; Return takes the text and goes down, Tab takes it and goes right, Esc lets it go, and Left and Right move the cell cursor along the row. Add Row Below (Option-Down, as in Numbers, or the context menu) and Delete (the Delete key or the menu) add and take away rows. A sort is only a way of looking: an edit under a sort is made to the row of the file, and adding or taking away rows puts the sort away.
- The values and keys of a JSON file are edited in its tree: Return types into a value (a string stays a string, a number must be a number), Shift-Return renames a key, Insert adds a node below the one picked, and Delete takes it away.
- Both save with Command-S, ask Save, Don't Save or Cancel before they are left, count in Undo and Redo, keep the original as a version to Revert To, and write the file back with every byte you did not touch as it was: a table keeps its separator, quoting, line endings and byte-order mark, and a JSON file keeps its indentation. Spreadsheets (XLSX, ODS) and files in another encoding than UTF-8 stay as they are to read.

### Palette

- Find has Match Case and Whole Words, listed as checked rows under "Options" beside a find's matches. They stay as you left them for the window, for text and PDF files alike, and switching one searches again with the palette still up.
- A PDF's matches in the find list show the words around them, as a text file's do, and a phrase that runs over a page break is found (it is listed under the page it begins on). Searching a PDF a second time reuses the text of the pages already read.
- The command palette runs on the machine the UI kit shares with other apps (Viewer, the terminal's tab bar and a Viewer pane in a host's window), so its keys, highlight and Enter behave as they do there. Nothing changes on screen: the same scopes, the same order and the same find rows.

- Stepping to a find match in a table that is wider than the window scrolls the columns sideways to its cell, as it already scrolled down to its row.
- Typing on while a find searches ends the search of the text before it, so a long file or sheet is read for the newest text only.

### Resume

- A viewer pane writes where you are in a file at most twice a second instead of after every gesture, the same as the viewer's own windows, a place held back is written when its half second ends even if you do nothing more, and the last place is written when the pane shows another file or goes away.
- Where you left off in a file is now safe when two programs that use Viewer run at once, such as Viewer and a terminal with a viewer pane in it: each remembers its own files without erasing the other's.

### Embedding

- The viewer can be hosted as a pane in another app's window (`anyview-pane`: `ViewerPane`). A pane draws the file, the bottom bar when the pointer is over it, the info panel (over the file when the pane is narrow) and the context menu; it draws no title bar, sheets or command palette, leaves every shortcut with a modifier to the app that hosts it, takes plain keys only while the app says it has the keyboard, and gives the keyboard back on Esc once there is nothing left to close. The app lists the pane's commands in its own palette. A recording in a pane opens in a viewer window of its own, unless the app hosting the pane gives it a player: then video and audio play in the pane, and when several panes share one player only the one that started last keeps playing. Given the viewer's store (`PaneEdge::with_store`), a pane remembers the files shown and where you left each one without bothering the app. It gives the keyboard back when you click or Tab away from it to another part of the app, once, and it draws its selection and caret at rest while the app has not given it the keyboard.
- A viewer pane can find in its file through the app's own palette. The app opens its palette in a find mode, passes each query typed to the pane (`PaneHandle::find`), lists the matches the pane gives back as rows (`PaneHandle::hits`: the words around each match, and its line or page, then a Show All row) and runs a picked row to go to it; `end_find` puts the find away. The pane marks the matches in the file as the viewer's window does.

- A host that embeds the viewer needs no async runtime's types for it. The desktop's look reaches a pane through `LookFeed::new(look)`, which gives a `LookSender` to change it and a `LookFeed` to hand to the pane (`ViewerPane`'s `look`), and `PeekBudget` and the viewer's `Launch` are built with `with_*` methods from `PeekBudget::default()` and `Launch::new(file)` instead of as struct literals, so a setting added later breaks no host.

- A viewer pane tells its host when a file could not be opened (`PaneRequest::NotOpened`, with the file and why: unreadable, damaged, locked, empty, too large or unsupported), once for each failed open, so the host can offer to open it in another app. The pane draws no button for it.

### Shortcuts

- Shortcuts follow your system's keyboard settings. Command on a Mac-style desktop and Ctrl on Windows and most Linux desktops now mean what that system says; change a shortcut in the system and Viewer follows it. Ctrl is no longer Command on a desktop where Command is its own key.
- Zoom uses ⌘+ and ⌘−, and the bare + and − keys still work. As in Preview, Actual Size is ⌘0 (or 0), Zoom to Fit is ⌘9 (or 9), and Fit Width is 2. Get Info is ⌘I.
- Get Info is ⌘I, as in Preview; the viewer never styles text, so it gives Italic's chord up. The next and previous sheet of a workbook are ⌘Page Down and ⌘Page Up, so ⌘[ and ⌘] only turn a picture.
- The command palette, Get Info, Copy Path, Duplicate, Move to Trash, Export, the page edits and the rest show the key the system gives them, in the palette and in the menus.

### Closing

- The window's close button, and the close the desktop asks for, now ask to save as Command W does when a text or a picture has changes you have not saved: Save, Don't Save or Cancel. A window with nothing to save closes at once.
- The buttons of the bottom bar show their key in the tooltip, after the name of the button.

### Text

- You can edit plain text, code and Markdown files. Press Return, or choose Edit from the command palette or the bottom bar, to type in the file where you are reading it; Done finishes. The usual things work: the caret and selection, arrows with Option or Control for words and Command for the line, Home and End, Select All, Cut, Copy and Paste, Undo and Redo, and typing with an input method (Chinese, Japanese, Korean). Typing a word, a run of Backspaces and a paste each undo as one step. A Markdown file is edited in its source.
- Command S saves. The original is kept first, so Revert To can bring it back; the file keeps its line endings and, if it had one, its byte-order mark. A file that is not UTF-8 text, or is too large, is not edited, and Viewer says why in words.
- The title bar shows a dot after the name while there are changes you have not saved. Closing with Command W, opening another file or finishing with Done asks "Do you want to save the changes made to “name”?" with Save, Don't Save and Cancel. If another program changes the file while you are editing, Viewer tells you; with no changes of yours it reads the file again, and with some, Save asks before replacing what the other program wrote.
- Find works on the text you are editing, and its matches follow as you type.
- Long lines wrap in plain text and Markdown and run on in code. The Toggle Wrap command in the palette (or the bottom bar's button) changes it, and Viewer remembers your choice for the next file of the same kind.
- A Markdown file has a Preview | Source control at the right end of the title bar, next to where a picture has Select | Pan, so the preview is easy to find; the V key still switches. Source is set in the code face with a line-number gutter and room at the sides, and the preview reads in the interface face at a comfortable width, with headings in the display face.

### Tables and JSON

- A CSV, TSV or spreadsheet sheet is a table as in Numbers: a row-number gutter, a header that stays put (a hairline appears under it once the rows scroll), hairline rules between the columns, numbers at the right edge of their columns, and columns you can drag wider or narrower. Click a header to sort by it, again to reverse, and once more to go back to the file's own order; sorting is only how you look at the sheet and never changes the file. A table of millions of rows costs a screenful: the file is indexed, not held, and only the rows on screen are read.
- A JSON file of any size opens: the tree lists the top level and reads a node's children when you open it, so a file larger than a peek's budget is no longer refused, and a number shows as it is written (`1.0` stays `1.0`). A JSON Lines file is indexed by line, not held.
- A JSON tree uses the same row height and face as a table: keys in the ordinary text colour, values tinted by what they are, and the counts of objects and arrays faint.
- A workbook's panel has a Sheets tab with a row for each sheet, beside Info. When a file is longer than what Viewer shows, the panel says "Showing the first 200000 rows" at its foot instead of putting a banner over the rows.

### Left panel

- The side panel is now a pane on the left of the window, as in Preview and Finder. It stays open from file to file on the tab it was on (or the first tab, when the next file has not got that one), you can drag its edge to make it wider or narrower or to fold it away, and opening it makes the picture smaller rather than the window bigger. Page thumbnails fill its width.
- Get Info is now a card: the file's icon or picture, its name, one line saying what it is, and a Details section that lists everything else with each caption above its value. A file Viewer cannot show uses the same card in the middle of the window.

- A PDF or a book opens with its pages beside it, as in Preview, until you open or close the panel yourself; after that it stays as you left it from file to file. A file Viewer can only describe, such as an archive or a font, has no panel to open, because the window already shows its card.

### Pictures

- A picture can be cut, resized, turned and mirrored, and the changes wait until you save them. Crop sits beside Select and Pan in the title bar (or press C): drag the corners and edges of the rectangle, choose Free, Original, Square, 4:3 or 16:9 (landscape or portrait), and press Return to cut or Esc to leave it. The title bar shows a dot while the picture has changes that are not saved.
- Adjust Size… (in the command palette) opens a dialog with the width and height in pixels or as a percent, kept in proportion unless you untick it.
- Rotate and flip no longer write the file at once: they turn what you see, and Command S saves the picture in its own format, keeping its details except the turn, which is now in the picture itself. Command Z and Shift-Command Z take back and redo the steps first. A picture Viewer cannot write offers Export… instead.
- Closing the window or opening another file asks whether to save the changes: Save, Don't Save or Cancel.

### Find

- Find is in the command palette. Command F opens it as a find, with the last find's text selected: what you type is searched for in the file, the matches are marked behind the palette, and the places are listed under "In This File" (with the line or page), followed by the commands that match. Moving through the list shows each match, Return goes to it and closes the palette, and Esc clears the marks. The bottom bar then reads "3 of 17" with Previous Match and Next Match buttons, and Command G and Shift-Command G step through the matches as before. The find bar is gone.

- Find works in tables and JSON. Command F in a CSV, TSV, spreadsheet, JSON or JSON Lines file searches the cells, or the keys and values, and lists the matches under "In This File" ("Row 12 · city: Lima"; a JSON match shows the keys above it). A table's cursor goes to the match and its cell is marked; in a JSON tree the nodes above a match open and the match is marked. The search runs while you type, even over millions of rows, and the bottom bar steps through every match with "3 of 17", Command G and Shift-Command G.
- Find in a Markdown file searches the page you are reading and marks the matches in it, instead of switching to the source. The Source view you chose stays the source.
- Command F pressed again over a find's text selects it, so the next key replaces it. The words of the query are no longer echoed as chips under the field, and two matches on one line are listed with their columns ("Line 3, column 17") so the rows tell apart.

### Zoom

- Command Plus, Command Minus and Command 0 zoom text, code, Markdown, tables and JSON: 50% to 300% in steps, the type and the rows growing together. Each window keeps the zoom of the file it shows.

### Tooltips

- Tooltips are short: a name in title case, then the key, as in "Pointer Tool  H". The buttons on the bottom bar now begin each word with a capital ("Zoom In", "Next Page"), and a PDF's page reads "3 of 12".

### Design system

- Viewer is built on the UI kit (then v0.3.1). The Select | Pan control is now part of the title bar, at its right end: clicking it never drags the window or zooms it, and it fades with the bar. A window that is snapped or tiled beside another is left at the size the desktop gave it when you open another file (this takes effect once the windowing layer reports tiling, which it does not yet on Linux). If the window system cannot start at all, Viewer now says so and exits with an error. Tooltips show as soon as the pointer is over a button. Shortcuts written with the command key now also answer to the Super key, as a window reports it. A right-click over a picture, a rendered Markdown page or a book now always opens the menu, and so does one where the hand moved slightly. Rotate Left and Rotate Right have a matching pair of icons. Copy Path reaches the clipboard on a Wayland desktop and stays there. The wheel speeds up when you spin it, the page moves in the same frame as the wheel, a menu or the palette taller than the window scrolls inside it, a long file name in the titlebar keeps its extension, and tooltips show in a real window.

### Menus

- The context menu, the command palette and the capsule list from one declaration. Each kind of file names the actions it has, each stage names what it can do to its file (a picture turns and flips, a PDF turns the page you are on, a recording plays), and a command is listed only where both say yes. Nothing is listed that would do nothing, and a read-only file loses its rotate buttons as well as its menu rows.
- Open With is gone from the menu, the palette, the keys and the screens of files that cannot be shown. Viewer is the viewer; a file it cannot show says so in words, with Show in Folder where there is a file manager.
- The Open… dialog starts on "Supported files", the types Viewer can show, with "All files" beside it. The desktop hides the other files rather than greying them out.
- The desktop entry names the types by the registry's own names (`audio/vnd.wave`, `image/heif`, `image/qoi`…), so file managers offer Viewer for them.

### Audio

- An audio file shows its cover art: ID3, FLAC, MP4 and Ogg pictures are all read. A file with no cover shows a plain music tile. Audio opens in a small window, and the side panel is never blank for it. Now Playing on the desktop shows the track with its cover, and the media keys skip between tracks.

### Books

- EPUB and CBZ open in the PDF view. A book's chapters are laid out on reading pages and bound into one PDF with the chapters as its outline, so a book scrolls, zooms, finds and prints as a PDF does. A book opens at reading width, as Books and Preview do, unless you left it somewhere else. Its pages cannot be edited, because they are not a file.

### Info panel

- The Info panel lists what a file says about itself, in sections: a picture's colour, density and (for a photo) camera, lens, exposure, flash, time and software, and where it was taken; a PDF's title, author, dates, producer, version, page size, protection and signatures; and for every file a General section, last: its kind in a person's words ("JPEG image", "Rust source"), its size with the exact bytes, when it was made and changed, the folder it is in, where it was downloaded from (host first, without the query) and its permissions. Where a photo was taken is shown here and nowhere else: the launcher's preview never lists it, and a camera's serial numbers are never read.

### Plugins

- The plugin machinery that has nothing to do with what a plugin offers is now `plugin-host`, a library of its own, so other apps can share it: the length-prefixed JSON frames, the manifest's shared fields, discovery in `anyview/plugins`, which plugin wins when manifests collide, the package suggestion, and starting a plugin with its timeouts, cancel and kill. anyview keeps its own capabilities (probe, peek, thumbnail, decode, export, play) and messages on top of it. Nothing changes for you: the manifests, the protocol, the `Needs:` lines and the way a crashed or silent plugin costs one request are as they were.

### Agents

- Viewer can be asked to open files by the desktop's agent layer (the intents router): `anyview.file.open` opens one or
  several files in the running window, or starts Viewer to show them. It only shows files; nothing an agent can
  ask edits or deletes one. A `files-viewer` skill tells the assistant how.

### Naming

- The program is called Viewer everywhere you see it: the welcome window, the helper sheet ("Viewer needs mpv to play videos."), the now-playing entry and the desktop entry. One constant, `anyview_core::APP_NAME`, holds the name; the binary, the app id and the bus names stay `anyview`, `io.github.PoHsuanLai.Anyview` and `io.github.PoHsuanLai.Anyview1`.

### Windows

- A window opens sized to its content, as Preview and QuickTime do: a picture with one image pixel to one
  screen pixel (on a 2x screen a 1200 by 800 picture opens in a 600 by 400 window), a video at its
  resolution, scaled down to fit when it is larger than 85% of the screen less the top bar (a 1920 by 1200
  screen is assumed before the screen is known) and never smaller than 480 by 320 (a small picture stays
  centred). The screen is the one the window is on, at its own scale, once the window is open. A PDF, and a picture the
  HEIC or RAW plugin decodes, take the window to their page or picture size as soon as they have loaded.
  Everything else, and a file that does not open, takes the usual size.
- Every different file starts fresh, as in Preview: the window takes the new file's size (a window you
  resized, or the last file's, does not hold; a maximized or fullscreen window is left as it is), and its zoom,
  pan, scroll, find, open menus and sheets are the file's own. Opening the same file again puts it back where you
  left it. The side panel stays open from file to file, on the same tab when the new file has it and on its first
  tab when not.
- Dragging a zoomed picture pans it, as in Preview, Photos and Loupe. Select | Pan, in the titlebar's trailing
  corner as in Preview, chooses between that and Select (H, or "Use Select" and "Use Pan" in the command palette);
  the choice stays as you go from file to file, and the picture's place does not. Holding Space pans for as
  long as it is down on a still picture (it plays an animation), and lets go when the window loses the keyboard.
- The mouse wheel scrolls PDFs, pictures and text smoothly: each notch eases over a fraction of a second
  instead of jumping, and notches in a burst add up.
- The UI kit (then v0.2.20): a touchpad scrolls the PDF, pictures and text with the fingers and carries on with the glide
  after a fast flick, as a native scroll does; Control with the wheel zooms one step a click.
- The playback bar thins itself to the window: in a narrow window it drops the export, the speed, the length, the
  volume and then the clock, in that order, and keeps play, the seek buttons and the progress bar. A PDF's
  and a picture's bars drop their least needed buttons the same way. The window's least size is still 480 by
  320, and what a narrow bar hides stays in the command palette and the right-click menu.

### Look

- The UI kit (then v0.2.23 to v0.2.30), with the intents router and the accounts service moved to the revs built on them: a titled button also carries its title as an accessible description when it says more than the button's name; nothing else visible changes in Viewer (the Spaces kit and the consent alert's session offer are not used).
- The UI kit (then v0.2.21): small icons are solid (filled) by default, a menu returns focus to what opened it, and the video controls' progress bar can be as narrow as 120 px, so the export button now shows on a window wide enough for the whole control bar (672 px and up).
- The UI kit's Tahoe sizes (then v0.2.19): controls are 20, 24, 28, 32 and 40 tall (the capsule's buttons are the 32 Large,
  with an 18 px glyph), windows are rounder, and table and tree rows are the UI kit's 32 px compact row.

### Platform

- What the platform cannot do is not offered. Open With, Share, Print, Open... and Show in Folder are left out
  of the palette, the right-click menu, the buttons on a card or a file that did not open, the welcome
  window and the keys (⌘O, ⌘P, ⌥⌘O, ⌘R) where the desktop service behind them is absent. The Install... of a
  missing tool is offered only where the system can install packages.
- The missing-tool sheet takes the package and program it names from the installer's own answer.

- The viewer's Linux desktop services are now an optional cargo feature, `desktop` (on by default). A
  build with `--no-default-features` has no D-Bus code of its own: single instance goes through a per-user
  socket (service-locator), links and Show in Folder through the platform's opener, and Open With, Share, Print, the
  file chooser and the now-playing entry are absent and say so. Builds with the default features behave as
  before.

### Install

- `dist/install.sh` installs the `ffmpeg`, `heif` and `raw` plugins with the viewer, and builds the `mpv`
  plugin too: from `--with-mpv-from DIR`, `MPV_WGPU_DIR` or `../mpv`, else from mpv-wgpu's pinned revision,
  fetched with git into the cache. A plugin whose tool is not installed yet still installs and starts working
  once the package is there. If there is no mpv, git, network or build for mpv, only that plugin is skipped,
  with a one-line warning.
- With no mpv on the search path the mpv plugin still installs, naming `/usr/bin/mpv`, instead of being
  skipped: it works once mpv is installed (Install… offers it).
- `--without-plugin NAME` and `--no-plugins` replace `--with-plugin NAME`, which is accepted and ignored.

### Added

- Viewer offers to install a missing tool, as Totem offers a codec. A recording with no mpv, a HEIC with no
  libheif tools and a camera raw file with no LibRaw tools keep the "Needs" line and gain an Install… button
  on it; it asks "Viewer needs libheif tools to open HEIC photos.", and on Install the system's package
  service (PackageKit) installs the package and asks for the password itself. When it is done the file opens
  again in the same window with no restart, and a tool installed in a terminal is noticed the same way. Not
  Now closes the question and asks nothing more until the button is pressed again; where the system cannot
  install (a Flatpak sandbox, no PackageKit) or has no such package, the sheet says what to install.
  `dist/helpers/anyview.toml` names the packages for Fedora, Debian and Ubuntu, Arch and openSUSE and is
  installed to `share/anyview/helpers/anyview.toml`.
- Audio plays without mpv. MP3, AAC (ADTS and M4A), ALAC, FLAC, WAV, AIFF and Ogg Vorbis are decoded in the
  viewer (pure Rust) and played through the sound card, with play and pause, seeking, volume, the resume
  position, the desktop's now-playing entry and media keys, and background playback. With the `mpv` plugin
  installed mpv still plays everything. Video and Opus audio still need mpv, and a machine with no sound
  output says so instead of playing.

### Changed

- The viewer's state machines (chrome, panel, palette, sheet, navigation, presentation, loading, the stages, key routing and the root) are a library of their own, `anyview-machines`, which depends on `anyview-core`, `ui-core` and `keymap` and not on Dioxus or the window, so another app can drive them without compiling a window. `anyview-ui` re-exports every name, so nothing changes for you or for a caller. The viewer's package budget is 694 (one package more, the new crate); `anyview-machines` is 34.
- The package budget of the viewer is 666 (the sound card library adds four packages and the missing-tool
  prompt two, ui-shell and ui-helpers; the launcher is unchanged). Building from source needs the ALSA development files (`libasound2-dev`, `alsa-lib-devel`).

## 0.1.0-beta.1 (2026-10-06)

The first beta.

### What it opens

- Images: PNG, JPEG, GIF, WebP, BMP, TIFF, ICO, TGA, QOI, SVG, JPEG XL, OpenEXR, Radiance HDR, PSD and
  ICNS, with animated pictures played by the clock. HEIC and AVIF through the `heif` plugin; camera raw
  files show their embedded preview, and are developed in full through the `raw` plugin.
- PDF documents, with page turning, zoom and printing.
- Text and source code with syntax highlighting, Markdown, CSV and TSV tables, spreadsheets (XLSX, ODS),
  JSON and JSONL as trees, and facts for office documents.
- EPUB books and CBZ comics, fonts (including WOFF), and archives (ZIP, tar, 7z and others) listed and
  read in place.
- Video and audio, played by your own mpv through the `mpv` plugin, with facts, pictures and
  conversion through the `ffmpeg` plugin.

### What it does

- One window for everything, and the same format library as the launcher's quick-look pane.
- Edits to pictures save in place with undo, redo, Revert To and Save a Copy; the original is kept first.
- Export and print for images, PDF and text; clips and audio extraction through the `ffmpeg` plugin.
- Follows the desktop's light and dark appearance, accent colour and reduced motion live.
- Opens files given as paths or `file://` URIs, forwards later opens to the running window through D-Bus,
  and stays warm for ten minutes after the last window closes.
- No codec library is linked: playback of video, conversion, HEIC and raw development run your own tools as separate programs.

### Release basics

- `anyview --version` and `--help`; the plugins answer `--version` too.
- A panic prints a short report (thread, message, location, version) and keeps the last ten under
  `$XDG_STATE_HOME/anyview/crash/`.
- `THIRD-PARTY-NOTICES.md` for every crate built in, installed under `share/doc/anyview`.
- AppStream metainfo and a corrected desktop entry category.
- `cargo deny` passes in full, with each accepted advisory explained in `deny.toml`.
- The `ui` and other repositories are pinned git dependencies: a fresh clone builds with
  `cargo build --locked`.
