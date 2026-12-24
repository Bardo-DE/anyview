#!/usr/bin/env bash
# The portable build (the desktop's check-portable convention, in this repo's terms):
#   (a) the whole workspace compiles with every default feature off, so without `desktop`, the
#       Linux desktop's services; anyview-system's own tree has no zbus. The desktop's crates
#       (ui-settings, ui-helpers) still bring zbus and wayland-client (ui-blitz) into the dependency
#       graph until their own portable lane lands; this checks anyview's code, not the final graph.
#   (b) no module outside a `desktop/` directory or a file named `desktop.rs` names `crate::desktop`
#       or zbus: the core never reaches the desktop modules or a D-Bus crate. Tests and the system crate's `testing` support are exempt.
#       ui-desktop is not a leak: it is the toolkit's probe, and without its `dbus` feature it has no bus.
#   (c) anyview-store-writer, the write half of the viewer's memory, compiles on its own and reaches no bus.
#   (d) anyview-pane, the viewer as a pane another app hosts, compiles on its own and reaches no bus
#       and no action or account crates: it asks the OS for nothing (abilities arrive as `PlatformAbilities`).
#       The same with its `player` feature, which adds the player host over the person's own mpv.
#
#   scripts/check-portable.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# Whether the tree `cargo tree <args...>` prints holds a package called `$1`, in any version. The listing
# is read whole: `-i <dep>` fails when two versions of a name are there, which reads as "absent".
reaches() {
  local dep="$1"
  shift
  cargo tree "$@" --prefix none --format '{p}' 2>/dev/null \
    | awk -v dep="$dep" '$1 == dep { found = 1 } END { exit !found }'
}
cargo check --workspace --no-default-features --locked
# (c) The store's writer alone, and its tree holds no bus.
cargo check -p anyview-store-writer --no-default-features --locked
if reaches zbus -p anyview-store-writer -e normal,build; then
  echo "check-portable: anyview-store-writer reaches zbus" >&2
  exit 1
fi
# (d) The pane alone, as temor takes it, and its tree holds none of the desktop's crates.
cargo check -p anyview-pane --no-default-features --locked
for dep in zbus ashpd action-provider action-core account-core; do
  if reaches "$dep" -p anyview-pane -e normal,build; then
    echo "check-portable: anyview-pane reaches $dep" >&2
    exit 1
  fi
done
# With its `player` feature the pane plays recordings through anyview-media-host (the person's own mpv, run
# as a child process): it compiles alone and still reaches no bus, no action or account crates.
cargo check -p anyview-pane --features player --locked
for dep in zbus ashpd action-provider action-core account-core; do
  if reaches "$dep" -p anyview-pane --features player -e normal,build; then
    echo "check-portable: anyview-pane --features player reaches $dep" >&2
    exit 1
  fi
done
if reaches zbus -p anyview-system --no-default-features -e normal,build; then
  echo "check-portable: anyview-system reaches zbus without desktop" >&2
  exit 1
fi
leaks=$(find . -path ./target -prune -o -name '*.rs' -print \
  | grep -vE '(^|/)(target|desktop|\.git)/|(^|/)desktop\.rs$|/tests/|/testing/|/benches/' \
  | xargs -r grep -nE 'crate::desktop\b|\bzbus::|\buse zbus\b|\bextern crate zbus' 2>/dev/null \
  | grep -vE '^[^:]+:[0-9]+:\s*//' || true)
if [ -n "$leaks" ]; then
  echo "check-portable: core modules name crate::desktop or zbus:" >&2
  echo "$leaks" | head -50 >&2
  exit 1
fi
echo "check-portable: the workspace builds without desktop, anyview-store-writer builds alone and reaches no bus, anyview-pane builds alone and reaches no bus, anyview-system has no zbus and no core module names crate::desktop or zbus"
