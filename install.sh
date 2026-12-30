#!/bin/sh
# Installs ShoClip from GitHub Releases. Run it again to update.
#
#   curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
#
# It needs macOS 14 or later and Apple silicon. ShoClip.app goes to /Applications, or to ~/Applications
# if that is not writable, and ~/.local/bin/shoclip becomes a link to the command inside it.
# It never asks for a password, does not edit your shell's startup files, and does not quit ShoClip.
#
# To pass options, put them after `sh -s --`:
#   --version X.Y.Z    Install this version instead of the latest one
set -eu

RELEASES=https://github.com/hukusuke1007/shoclip/releases
BIN="$HOME/.local/bin"
# Where the command is inside the app.
INSIDE=ShoClip.app/Contents/MacOS/shoclip

say() { printf '%s\n' "$*"; }
fail() {
  printf 'ShoClip was not installed: %s\n' "$*" >&2
  exit 1
}

check_system() {
  [ "$(uname -s)" = Darwin ] || fail 'it only runs on macOS.'
  # A shell running under Rosetta reports x86_64 on Apple silicon.
  [ "$(uname -m)" = arm64 ] || [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] ||
    fail 'it needs a Mac with Apple silicon.'
  system=$(sw_vers -productVersion)
  [ "${system%%.*}" -ge 14 ] || fail "it needs macOS 14 or later, and this Mac has $system."
}

fetch() {
  curl -fsSL --proto '=https' --retry 3 -o "$work/$1" "$from/$1" ||
    fail "could not download $from/$1"
}

# Downloads the app and checks that it arrived intact, and that it was signed by ShoClip's developer and
# notarized by Apple.
prepare() {
  fetch SHA256SUMS
  say 'Downloading ShoClip.app.tar.gz'
  fetch ShoClip.app.tar.gz
  expected=$(awk '$2 == "ShoClip.app.tar.gz" { print $1 }' "$work/SHA256SUMS")
  actual=$(shasum -a 256 "$work/ShoClip.app.tar.gz")
  [ -n "$expected" ] && [ "$expected" = "${actual%% *}" ] ||
    fail 'ShoClip.app.tar.gz does not match its checksum. Run the command again.'
  tar -xzf "$work/ShoClip.app.tar.gz" -C "$work"
  codesign --verify --deep --strict --check-notarization \
    -R='identifier "app.product.shoclip" and anchor apple generic and certificate leaf[subject.OU] = "4AS3CXE83Y" and notarized' \
    "$work/ShoClip.app" 2>/dev/null ||
    fail "Apple's signature on ShoClip.app could not be confirmed."
  version=$("$work/$INSIDE" --version) || fail 'it does not run on this Mac.'
}

install_app() {
  folder=/Applications
  if [ ! -w "$folder" ]; then
    folder="$HOME/Applications"
    mkdir -p "$folder"
  fi
  app="$folder/ShoClip.app"
  # macOS does not let us write into an installed app, but it can be renamed and removed. Copy the new
  # app next to the old one first, so that switching takes only two renames.
  rm -rf "$folder/.ShoClip.app.new" "$folder/.ShoClip.app.old"
  ditto "$work/ShoClip.app" "$folder/.ShoClip.app.new"
  if [ -e "$app" ]; then
    mv "$app" "$folder/.ShoClip.app.old" || {
      rm -rf "$folder/.ShoClip.app.new"
      fail "the previous version could not be replaced. Move $app to the Trash and run the command again."
    }
  fi
  mv "$folder/.ShoClip.app.new" "$app"
  rm -rf "$folder/.ShoClip.app.old" || say "Could not remove $folder/.ShoClip.app.old"
  say "Installed $app (${version#shoclip })"
}

link_command() {
  if [ -e "$BIN/shoclip" ] || [ -L "$BIN/shoclip" ]; then
    case "$(readlink "$BIN/shoclip")" in
      */"$INSIDE") ;;
      *)
        say "$BIN/shoclip is something else, so it was left alone. The command is at $folder/$INSIDE"
        return
        ;;
    esac
  fi
  mkdir -p "$BIN"
  ln -sf "$folder/$INSIDE" "$BIN/shoclip"
  say "Installed $BIN/shoclip"
  case ":$PATH:" in
    *":$BIN:"*) ;;
    *)
      say "To run it as \"shoclip\", add this line to your shell's startup file (such as ~/.zshrc):"
      say "  export PATH=\"\$HOME/.local/bin:\$PATH\""
      ;;
  esac
}

say_next() {
  # Quitting it here would lose a recording in progress.
  if pgrep -f "^$folder/$INSIDE\$" >/dev/null; then
    say 'ShoClip is running. Quit it from the menu bar and open it again to use this version.'
  else
    say 'Open it with: open -a ShoClip'
    say 'macOS asks for permission to record the screen the first time you capture.'
  fi
}

main() {
  from="$RELEASES/latest/download"
  while [ $# -gt 0 ]; do
    case "$1" in
      --version)
        [ $# -gt 1 ] || fail '--version needs a number, such as 0.1.0.'
        shift
        from="$RELEASES/download/v${1#v}"
        ;;
      *) fail "unknown option: $1" ;;
    esac
    shift
  done
  check_system
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  trap 'exit 1' HUP INT TERM

  # Download and check everything before changing anything.
  prepare
  install_app
  link_command
  say_next
}

# Everything runs from here, so that a script cut off while downloading does nothing.
main "$@"
