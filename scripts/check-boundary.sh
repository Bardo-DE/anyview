#!/usr/bin/env bash
# Crate boundaries, mechanically enforced.
#
# A crate's whole tree is listed and searched for each name (`reaches`).
#
# Each rule is "<crate>: <forbidden deps...>". Forbidden names are exact package names; a
# family such as blitz-* is spelled out member by member.
set -uo pipefail
# Plain text from cargo whatever the caller asks for: a coloured `(*)` slips past the dedup below and
# CI (CARGO_TERM_COLOR=always) counted 800 packages where there are 590.
export CARGO_TERM_COLOR=never
cd "$(dirname "$0")/.."

# Whether the tree `cargo tree <args...>` prints holds a package called `$1`, in any version. The listing
# is read whole: `-i <dep>` fails when two versions of a name are there, which reads as "absent".
reaches() {
  local dep="$1"
  shift
  cargo tree "$@" --prefix none --format '{p}' 2>/dev/null \
    | awk -v dep="$dep" '$1 == dep { found = 1 } END { exit !found }'
}

# anyview-core is values and the decisions over them: no UI, GPU, decoder, highlighter or JSON.
# anyview-image, anyview-text, anyview-archive, anyview-book and anyview-font are blocking readers: none
# reaches a runtime, a bus, the window or another family's codecs. anyview-peek's default features are
# the headless peek a mail client or a terminal links: no dioxus, no window, no GPU. anyview-platform is
# the OS traits and their portable halves, with the D-Bus single instance behind `desktop`.
# anyview-store-writer is the write half of the viewer's memory: blocking file I/O and nothing else (the
# history, the per-file view memory, kept versions and safe saving): no runtime, no UI, no decoder, no bus.
# anyview-system is the viewer's own edge: it alone names the bus and the freedesktop formats (but for the
# binary's two questions, below; checked for
# every other crate further down, behind its `desktop` feature), and it reaches no UI, GPU, decoder,
# player or highlighter. It runs on the binary's tokio runtime and spawns nothing itself.
# anyview-machines holds the viewer's pure state machines (chrome, panel, palette, sheet, navigation,
# presentation, loading, the stages, key routing, the root) over anyview-core, ui-core and keymap alone:
# no dioxus, no ui-components, no ui-blitz, no ui-shell, no runtime, no GPU, no decoder, no bus, no player. A host that
# is not the viewer's window (temor, a terminal) drives the same machines without compiling a window.
# anyview-ui holds the views that draw those machines and the effects that feed them. The crate itself may name the
# window (ui-blitz, which brings tokio and wgpu) and the three back ends (which bring image and
# pdfrum); it never names a bus, a PDF library itself (the DIRECT table) or a player. The machines are
# in anyview-machines, whose source is checked file by file below.
# anyview-pane is the viewer as a pane another desktop app hosts in its own process (temor, the terminal): a thin
# crate over anyview-ui, so it carries the window's tree (the renderer, wgpu, pdfrum, tokio) and nothing more. It
# never asks the OS for anything, so it reaches no bus (zbus, ashpd), no player (by default), no libav and no
# sound card; abilities arrive as data (`PlatformAbilities`). Like anyview-ui it does not name wgpu, tokio or a PDF
# library itself (the DIRECT table below). Only the host links it; the viewer and the peek do not.
# With its `player` feature (off by default, so the default tree above has no player in it) the pane also links
# anyview-media-host: the player host and the hub of sessions, over the person's own mpv run as a child process
# (mpv-wgpu-player's `subprocess` host). It still reaches no bus, no libmpv, no libav and no
# sound card (the media host's `audio` feature, which brings cpal and the symphonia decoders, is not the pane's
# `player`); PANE_PLAYER_FORBIDDEN below checks that tree and PANE_PLAYER_BUDGET sizes it.
# anyview-media-host is the host side of the player, shared by the viewer and the pane: PlayerHost (the MediaHost
# the views are lent), MediaHub (the sessions, the desktop's now-playing entry through anyview-system's
# `MediaSession` trait, one audio source at a time) and the thread each player runs on. It names the views'
# seam (anyview-ui), the system crate WITHOUT `desktop`, the plugin vocabulary and anyview-runtime, and
# reaches no bus, no libmpv or libav and (with its default features) no sound card. The
# MPRIS entry is a session the binary passes in.
# anyview-runtime is the program's threads (the pool, the runner, the actors): anyview-core and thiserror, and
# no UI, no GPU, no bus, no player, no runtime of tokio's.
# anyview-pdf is the same kind of blocking back end, and the one crate that may name pdfrum. It draws
# to CPU pixels and never encodes them: page images are encoded by anyview-image, so `image` and the
# other codecs stay out (as does the GPU rasterizer, which would bring wgpu), and `rayon` stays out
# because the binary owns every thread.
# anyview-app (the binary) owns every thread and joins the crates: the window (anyview-ui, ui-components, ui-blitz),
# the system edge, the plugin registry, the media crate, the readers, the store and the core. Everything they bring comes along (the renderer, `wgpu`, the decoders, D-Bus), so it has no rule
# of what it may reach; what it may not NAME in its own manifest is the DIRECT table below: the binary
# asks for the renderer, a decoder, the player, a codec library or a PDF library only through the
# crate that owns it. It names zbus for one question of its own, whether PackageKit answers,
# in a file named desktop.rs. It does name `dioxus`, for the root component every window shares.
# No crate links libmpv or libav (codec and copyleft libraries run as separate processes, never linked): `rsmpv`, `rsmpv-sys`,
# `ffmpeg-next` and `ffmpeg-sys-next` are forbidden in every crate's tree by FORBIDDEN_EVERYWHERE
# below, and `dev/ldd-test.sh` checks that the built binary has no libmpv and no libav*. Playing is the
# person's own mpv run as a child process (anyview-media with its `player` feature, through
# `mpv-wgpu-player`'s `subprocess` host, which links no mpv), and probing and writing recordings is the
# FFmpeg plugin. The media crate itself spawns nothing, reads no clock and draws nothing: no runtime,
# no bus, no UI.
# anyview-plugin-protocol is what a plugin author depends on, so it is pure and small: the wire, over
# `serde`, `serde_json` and `thiserror`, and nothing of the viewer's (no anyview-core, no ui-core, no `toml`), and no runtime, bus, GPU,
# decoder or UI. anyview-plugin is the viewer's capabilities and the registry as values: it names
# anyview-core and the protocol, parses the manifest's TOML, and reaches no runtime, bus, GPU, decoder,
# player or UI. anyview-plugin-fake is a plugin like any other: the protocol crate and `serde` (its
# dev-dependencies, which the checks below do not look at, are the host's crates).
# anyview-ffmpeg (under plugins/, since it is a program shipped as its own package and no layer of
# the viewer) is a plugin like the fake one: the protocol crate, anyview-plugin-common (std only: how a
# picture is fitted and how a program is found, shared with anyview-tool-kit), `serde`, `serde_json` and
# `thiserror`, and nothing of the viewer's. It runs the person's ffprobe and ffmpeg, so it names no libav binding, no
# player, and not anyview-media, anyview-system, the core or the UI; `cargo tree` for it must show
# no `ffmpeg-next` and no `rsmpv` (its dev-dependencies, the host's crates for the tests, are not looked at).
# anyview-heif and anyview-raw are plugins too, over the shared `anyview-tool-kit` (the protocol crate,
# `image` to read the PNG, TIFF or PPM a tool wrote, `tempfile` and `thiserror`): they run libheif's and
# LibRaw's programs and name nothing of the viewer's.
# Forbidden in every crate's tree, whatever its row says: the bindings of libmpv and of libav, and so the
# libraries themselves. Codec and copyleft code lives in separate-process plugins
# that use the person's own distro tools.
# The same for the picture codecs: libheif's bindings, LibRaw's bindings and the raw decoders that are
# LGPL or link C (`rawloader`, `rawler`). Pure-Rust parsing of a container (the viewer reads a raw
# file's embedded JPEG itself) is fine; decoding HEIC or developing a raw file is a plugin that runs the
# person's own libheif or LibRaw tools (anyview-heif, anyview-raw).
FORBIDDEN_EVERYWHERE=(rsmpv rsmpv-sys ffmpeg-next ffmpeg-sys-next libheif-rs libheif-sys libheif-rs-sys libraw-rs libraw-sys rsraw rsraw-sys rawloader rawler)

RULES=(
  "anyview: dioxus dioxus-core blitz-dom blitz-paint anyrender_vello_gpu ui-core ui-components ui-blitz tokio zbus wgpu winit reqwest"
  # The card draws what it is handed: it opens no file and asks for no reader but the one for pictures.
  "anyview-ffmpeg: anyview-core anyview-media anyview-platform anyview-plugin anyview-ui anyview-peek ui-core ui-components ui-blitz toml dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom anyrender syntect anyview-system"
  "anyview-plugin-common: anyview-core anyview-media anyview-platform anyview-plugin anyview-ui anyview-peek ui-core ui-components ui-blitz toml dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image serde blitz-dom anyrender syntect anyview-system"
  "anyview-tool-kit: anyview-core anyview-media anyview-platform anyview-plugin anyview-ui anyview-peek ui-core ui-components ui-blitz toml dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom anyrender syntect anyview-system"
  "anyview-heif: anyview-core anyview-media anyview-platform anyview-plugin anyview-ui anyview-peek ui-core ui-components ui-blitz toml dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom anyrender syntect anyview-system"
  "anyview-raw: anyview-core anyview-media anyview-platform anyview-plugin anyview-ui anyview-peek ui-core ui-components ui-blitz toml dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom anyrender syntect anyview-system"
  "anyview-plugin-protocol: anyview-core ui-core toml dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom anyrender syntect"
  "anyview-plugin: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom blitz-paint anyrender syntect"
  "anyview-plugin-fake: anyview-core ui-core toml dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom anyrender syntect"
  "anyview-machines: dioxus ui-components ui-blitz ui-shell ui-motion ui-style tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender syntect"
  "anyview-store-writer: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom blitz-paint anyrender"
  "anyview-system: dioxus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender syntect pulldown-cmark resvg jxl-oxide"
  "anyview-ui: zbus mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next"
  "anyview-runtime: dioxus ui-components ui-blitz tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom blitz-paint anyrender syntect"
  "anyview-media-host: zbus ashpd rsmpv rsmpv-sys ffmpeg-next ffmpeg-sys-next cpal alsa alsa-sys symphonia"
  "anyview-pane: zbus ashpd mpv-wgpu-player rsmpv rsmpv-sys ffmpeg-next ffmpeg-sys-next cpal alsa alsa-sys"
  "anyview-export: zbus mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next"
  "anyview-core: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image syntect blitz-dom anyrender serde_json"
  "anyview-store: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom blitz-paint anyrender"
  "anyview-image: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender syntect pulldown-cmark"
  "anyview-platform: dioxus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next image blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender syntect pulldown-cmark resvg jxl-oxide"
  "anyview-text: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender image resvg jxl-oxide"
  "anyview-archive: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender image resvg jxl-oxide syntect pulldown-cmark skrifa"
  "anyview-book: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender image resvg jxl-oxide syntect pulldown-cmark skrifa"
  "anyview-font: dioxus tokio zbus wgpu pdfrum mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender image resvg jxl-oxide syntect pulldown-cmark zip tar sevenz-rust2 flate2 bzip2 ruzstd lzma-rs lzma-rust2"
  "anyview-peek: dioxus ui-components ui-blitz wgpu mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next zbus ashpd cpal alsa alsa-sys"
  "anyview-pdf: dioxus tokio zbus wgpu mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next blitz-dom blitz-paint blitz-traits blitz-html blitz-shell blitz-embed anyrender image resvg jxl-oxide syntect pulldown-cmark rayon"
  # blitz-embed without its default `blitz` feature is the GPU opening lock alone (std, wgpu, serde), which the player takes.
  "anyview-media: dioxus tokio zbus pdfrum image syntect pulldown-cmark resvg jxl-oxide blitz-dom blitz-paint blitz-traits blitz-html blitz-shell anyrender"
)

# Dependencies a crate may reach only THROUGH another, never name in its own manifest. anyview-ui and
# anyview-pane link `wgpu`, pdfrum and tokio because `ui-blitz` does; they must not depend on them
# themselves, so a texture is made through `ui-blitz`'s `TextureLayer`, a page through its
# `PdfFileThumb` cache, and nothing here spawns.
DIRECT=(
  "anyview-app: cpal symphonia ashpd freedesktop-desktop-entry service-locator interprocess wgpu pdfrum pdfrum-edit mpv-wgpu-player rsmpv rsmpv-sys ffmpeg-next ffmpeg-sys-next image anyrender anyrender_vello_gpu vello_gpu blitz-dom blitz-paint blitz-html blitz-shell dioxus-native"
  "anyview-ui: pdfrum pdfrum-anyrender pdfrum-edit"
  "anyview-pane: wgpu tokio pdfrum pdfrum-anyrender pdfrum-edit"
  "anyview-export: wgpu pdfrum pdfrum-anyrender pdfrum-edit image tokio mpv-wgpu-player rsmpv ffmpeg-next ffmpeg-sys-next anyrender anyrender_vello_gpu vello_gpu blitz-dom blitz-paint blitz-html blitz-shell dioxus-native"
)

# The most distinct packages (name and version) `cargo tree -p <crate>` may list, normal and build
# dependencies only: growth here is growth of the binary, so raise a budget in the change that adds the
# dependency, with the reason (FINDINGS). The viewer (anyview-app) carries the window (ui-components and
# ui-blitz, with Blitz, the renderer and wgpu), the system edge, the plugin registry and the readers; the
# pane the same without the bus. Measure again after a change of the UI kit.
# The machines count syn twice, 2 and 3, while the derive macros under them are on either.
BUDGETS=(
  "anyview-app: 763"
  "anyview-machines: 35"
  "anyview-pane: 617"
  "anyview-runtime: 35"
  "anyview-media-host: 646"
)
# The pane with its `player` feature: what a host that plays recordings in a pane links.
PANE_PLAYER_FORBIDDEN=(zbus ashpd rsmpv rsmpv-sys ffmpeg-next ffmpeg-sys-next cpal alsa alsa-sys symphonia)
PANE_PLAYER_BUDGET=647
fail=0

# The features that were on by default before a crate's default became empty (the viewer and the other
# embedders now ask for what they need). The checks below measure the same tree as ever by naming them:
# the media crate with its player and sound card, the export crate with its renderer, the system crate with
# the Linux desktop's services.
flags_of() {
  case "$1" in
    anyview-media) echo "--features player,audio" ;;
    anyview-export) echo "--features print" ;;
    anyview-system) echo "--features desktop" ;;
    *) echo "" ;;
  esac
}

for rule in "${RULES[@]}"; do
  crate="${rule%%:*}"
  read -r -a forbidden <<<"${rule#*:}"
  # A crate that cargo cannot find would make every check below pass vacuously.
  if ! cargo tree -p "$crate" --depth 0 >/dev/null 2>&1; then
    echo "ERROR: cargo tree cannot resolve $crate; the boundary was not checked"
    fail=1
    continue
  fi
  leaked=0
  read -r -a flags <<<"$(flags_of "$crate")"
  for dep in "${forbidden[@]}"; do
    if reaches "$dep" -p "$crate" ${flags[@]+"${flags[@]}"} -e normal,build; then
      echo "LEAK: $crate depends on $dep"
      cargo tree -p "$crate" ${flags[@]+"${flags[@]}"} -i "$dep" -e normal,build 2>/dev/null | head -20
      leaked=1
      fail=1
    fi
  done
  if [ "$leaked" -eq 0 ]; then
    echo "boundary holds: $crate reaches none of ${forbidden[*]}"
  fi
done

# No crate of the workspace reaches the bindings of libmpv or libav, and the lockfile does not hold
# them at all, so a dev-dependency cannot bring them back either.
for dir in crates/*/ plugins/*/; do
  crate="$(basename "$dir")"
  if ! cargo tree -p "$crate" --depth 0 >/dev/null 2>&1; then
    echo "ERROR: cargo tree cannot resolve $crate; the codec boundary was not checked"
    fail=1
    continue
  fi
  leaked=0
  read -r -a flags <<<"$(flags_of "$crate")"
  for dep in "${FORBIDDEN_EVERYWHERE[@]}"; do
    if reaches "$dep" -p "$crate" ${flags[@]+"${flags[@]}"} -e normal,build; then
      echo "LEAK: $crate depends on $dep: codecs are run as plugins, never linked"
      leaked=1
      fail=1
    fi
  done
  if [ "$leaked" -eq 0 ]; then
    echo "codec boundary holds: $crate reaches none of ${FORBIDDEN_EVERYWHERE[*]}"
  fi
done
for dep in "${FORBIDDEN_EVERYWHERE[@]}"; do
  if grep -qx "name = \"$dep\"" Cargo.lock; then
    echo "LEAK: Cargo.lock holds $dep"
    fail=1
  fi
done

for rule in "${DIRECT[@]}"; do
  crate="${rule%%:*}"
  read -r -a forbidden <<<"${rule#*:}"
  direct=$(cargo tree -p "$crate" --depth 1 -e normal,build --prefix none --all-features 2>/dev/null \
    | awk '{print $1}' | sort -u)
  named=0
  for dep in "${forbidden[@]}"; do
    if grep -qx "$dep" <<<"$direct"; then
      echo "DIRECT: $crate names $dep itself; reach it through ui-blitz"
      named=1
      fail=1
    fi
  done
  if [ "$named" -eq 0 ]; then
    echo "direct deps hold: $crate names none of ${forbidden[*]}"
  fi
done

for budget in "${BUDGETS[@]}"; do
  crate="${budget%%:*}"
  limit="${budget#*: }"
  read -r -a flags <<<"$(flags_of "$crate")"
  count=$(cargo tree -p "$crate" ${flags[@]+"${flags[@]}"} -e normal,build --prefix none --format '{p}' 2>/dev/null \
    | sed 's/ (\*)$//' | sort -u | grep -c .)
  if [ "$count" -gt "$limit" ]; then
    echo "BUDGET: $crate has $count packages, the budget is $limit"
    fail=1
  else
    echo "budget holds: $crate has $count packages of $limit"
  fi
done

# The pane with its `player` feature reaches no bus, no libmpv or libav and no sound card,
# and stays inside its own budget (the default pane, above, has no player at all).
for dep in "${PANE_PLAYER_FORBIDDEN[@]}"; do
  if reaches "$dep" -p anyview-pane --features player -e normal,build; then
    echo "LEAK: anyview-pane --features player depends on $dep"
    fail=1
  fi
done
pane_player=$(cargo tree -p anyview-pane --features player -e normal,build --prefix none --format '{p}' 2>/dev/null \
  | sed 's/ (\*)$//' | sort -u | grep -c .)
if [ "$pane_player" -gt "$PANE_PLAYER_BUDGET" ]; then
  echo "BUDGET: anyview-pane --features player has $pane_player packages, the budget is $PANE_PLAYER_BUDGET"
  fail=1
else
  echo "budget holds: anyview-pane --features player has $pane_player packages of $PANE_PLAYER_BUDGET"
fi

# The allowed edges between our own crates (ARCHITECTURE.md section 1): each crate's direct normal
# and build dependencies that live in a path (this workspace) or in the ui repository (a git
# dependency shows with its url, or with a path under a local checkout), and nothing else. A
# dependency on a crate not listed here is a leak; so is one the crate no longer has, so the table
# stays exact.
EDGES=(
  "anyview: anyview-psd"
  "anyview-psd: "
  "anyview-app: anyview-core anyview-export anyview-fs anyview-image anyview-machines anyview-media anyview-media-host anyview-pdf anyview-peek anyview-platform anyview-plugin anyview-plugin-protocol anyview-runtime anyview-store anyview-store-writer anyview-system anyview-ui base-fs ui-blitz ui-components ui-helpers ui-host-hooks"
  "anyview-core: base-words keymap ui-core"
  "anyview-store: anyview-core base-fs"
  "anyview-fs: anyview-core base-fs"
  "anyview-machines: anyview-core base-machine base-words keymap ui-core"
  "anyview-ui: anyview-archive anyview-book anyview-core anyview-font anyview-fs anyview-image anyview-machines anyview-pdf anyview-peek anyview-store-writer anyview-text base-ids base-machine base-words keymap ui-blitz ui-components ui-core ui-host-hooks ui-shell"
  "anyview-pane: anyview-core anyview-media anyview-media-host anyview-peek anyview-store anyview-store-writer anyview-ui base-machine ui-components"
  "anyview-image: anyview-core anyview-psd base-words"
  "anyview-text: anyview-core anyview-fs base-words ui-core"
  "anyview-platform: anyview-core base-fs base-words base-xdg"
  "anyview-peek: anyview-archive anyview-book anyview-core anyview-font anyview-fs anyview-image anyview-text base-words ui-blitz ui-components ui-core"
  "anyview-media: anyview-core base-words blitz-embed"
  "anyview-media-host: anyview-core anyview-media anyview-plugin anyview-runtime anyview-system anyview-ui ui-blitz ui-components"
  "anyview-runtime: anyview-core"
  "anyview-archive: anyview-core base-words"
  "anyview-book: anyview-archive anyview-core"
  "anyview-font: anyview-core"
  "anyview-pdf: anyview-core"
  "anyview-export: anyview-core anyview-image anyview-pdf anyview-store-writer anyview-text base-words ui-blitz"
  "anyview-store-writer: anyview-core anyview-store base-fs base-time"
  "anyview-system: anyview-core anyview-platform anyview-plugin anyview-plugin-protocol base-fs base-testkit base-words"
  "anyview-plugin: anyview-core anyview-plugin-protocol"
  "anyview-plugin-protocol: "
  "anyview-plugin-fake: anyview-plugin-protocol"
  "anyview-ffmpeg: anyview-plugin-common anyview-plugin-protocol"
  "anyview-heif: anyview-plugin-protocol anyview-tool-kit"
  "anyview-raw: anyview-plugin-protocol anyview-tool-kit"
  "anyview-tool-kit: anyview-plugin-common anyview-plugin-protocol"
  "anyview-plugin-common: "
)
for edge in "${EDGES[@]}"; do
  crate="${edge%%:*}"
  read -r -a allowed <<<"${edge#*:}"
  found=$(cargo tree -p "$crate" --depth 1 -e normal,build --prefix none --all-features 2>/dev/null \
    | grep -E '\((/|https://github.com/Bardo-DE/ui[?])' | awk '{print $1}' | grep -vx "$crate" | sort -u | tr '\n' ' ')
  want=$(printf '%s\n' "${allowed[@]}" | grep . | sort -u | tr '\n' ' ')
  if [ "$found" != "$want" ]; then
    echo "EDGE: $crate depends on [${found% }], the table allows [${want% }]"
    fail=1
  else
    echo "edges hold: $crate depends on [${found% }]"
  fi
done

# Only anyview-system names the bus or the freedesktop formats (ARCHITECTURE.md section 1): every
# other crate of this workspace must reach none of them, however indirectly. The binary links the system
# crate, so it reaches them through it, and asks the bus two questions of its own (the DIRECT table).
EDGE_ONLY=(zbus ashpd freedesktop-desktop-entry freedesktop-icons freedesktop-file-parser)
for dir in crates/*/ plugins/*/; do
  crate="$(basename "$dir")"
  [ "$crate" = "anyview-system" ] && continue
  [ "$crate" = "anyview-app" ] && continue
  if ! cargo tree -p "$crate" --depth 0 >/dev/null 2>&1; then
    echo "ERROR: cargo tree cannot resolve $crate; the platform-only names were not checked"
    fail=1
    continue
  fi
  leaked=0
  read -r -a flags <<<"$(flags_of "$crate")"
  for dep in "${EDGE_ONLY[@]}"; do
    if reaches "$dep" -p "$crate" ${flags[@]+"${flags[@]}"} -e normal,build; then
      echo "LEAK: $crate reaches $dep, which only anyview-system may name"
      leaked=1
      fail=1
    fi
  done
  if [ "$leaked" -eq 0 ]; then
    echo "platform-only names held: $crate reaches none of ${EDGE_ONLY[*]}"
  fi
done
# anyview-system reaches the bus and the freedesktop entry readers only through its opt-in `desktop`
# feature (ARCHITECTURE.md section 2e): with it off, none of them is in its tree.
for dep in zbus ashpd freedesktop-desktop-entry memfd; do
  if reaches "$dep" -p anyview-system --no-default-features -e normal,build; then
    echo "PORTABLE: anyview-system reaches $dep without desktop"
    fail=1
  fi
done
echo "portable build holds: anyview-system --no-default-features reaches none of zbus ashpd freedesktop-desktop-entry memfd"

# The machines are pure: their source names no view, no ui-components component, no decoder, no disk, no thread
# and no clock. The effects are carried out by anyview-ui's `io`, `families` and `views`. Every file of
# anyview-machines is held to it, and the crate's tree must hold no dioxus (the loop above says the same
# of the whole tree; this line names the one the audit asked for).
if reaches dioxus -p anyview-machines -e normal; then
  echo "LEAK: anyview-machines reaches dioxus"
  fail=1
else
  echo "machines hold: anyview-machines reaches no dioxus"
fi
hits=$(grep -rnE '\bdioxus\b|\bui_components\b|\bui_blitz\b|\bui_shell\b|\banyview_image\b|\banyview_pdf\b|\banyview_text\b|std::fs|std::thread|std::time::(Instant|SystemTime)|futures_|tokio' crates/anyview-machines/src || true)
if [ -n "$hits" ]; then
  echo "IMPURE: a machine names an effect or a view"
  echo "$hits" | head -10
  fail=1
fi
echo "machines hold: anyview-machines names no view, decoder, disk, thread or clock"

exit "$fail"
