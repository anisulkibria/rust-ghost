#!/bin/sh
# Install the Vuuut binary on Linux or macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/anisulkibria/vuuut/main/install.sh | sh
#
# Downloads the release archive for this machine from GitHub, checks its
# SHA-256 against the published one, and puts `vuuut` in /usr/local/bin
# (or ~/.local/bin when /usr/local/bin is not writable and sudo is absent).
#
# Optional environment:
#   VUUUT_INSTALL_VERSION  a tag such as v7.0.0 (default: the latest release)
#   VUUUT_INSTALL_DIR      where to put the binary
#   VUUUT_INSTALL_REPO     owner/repo on GitHub (default: anisulkibria/vuuut)
set -eu

repo="${VUUUT_INSTALL_REPO:-anisulkibria/vuuut}"
version="${VUUUT_INSTALL_VERSION:-}"

say() { printf '%s\n' "$*" >&2; }
die() { say "vuuut install: $*"; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "needs $1"; }

need uname
need tar
if command -v curl >/dev/null 2>&1; then
  fetch() { curl -fsSL "$1" -o "$2"; }
  final_url() { curl -fsSLI -o /dev/null -w '%{url_effective}' "$1"; }
elif command -v wget >/dev/null 2>&1; then
  fetch() { wget -qO "$2" "$1"; }
  final_url() { wget -S --spider "$1" 2>&1 | awk '/^  Location: /{u=$2} END{print u}'; }
else
  die "needs curl or wget"
fi
if command -v sha256sum >/dev/null 2>&1; then
  sha() { sha256sum "$1" | cut -d' ' -f1; }
elif command -v shasum >/dev/null 2>&1; then
  sha() { shasum -a 256 "$1" | cut -d' ' -f1; }
else
  die "needs sha256sum or shasum"
fi

os="$(uname -s)"
arch="$(uname -m)"
case "$os/$arch" in
  Linux/x86_64 | Linux/amd64) target="x86_64-unknown-linux-musl" ;;
  Linux/aarch64 | Linux/arm64) target="aarch64-unknown-linux-gnu" ;;
  Darwin/x86_64) target="x86_64-apple-darwin" ;;
  Darwin/arm64) target="aarch64-apple-darwin" ;;
  *) die "no release build for $os $arch; build from source (see README.md)" ;;
esac

if [ -z "$version" ]; then
  latest="$(final_url "https://github.com/$repo/releases/latest")" || die "could not reach GitHub"
  version="${latest##*/}"
  case "$version" in v*) ;; *) die "could not find the latest release of $repo" ;; esac
fi

name="vuuut-$version-$target"
base="https://github.com/$repo/releases/download/$version"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

say "Downloading Vuuut $version for $target"
fetch "$base/$name.tar.gz" "$tmp/$name.tar.gz" || die "download failed: $base/$name.tar.gz"
fetch "$base/$name.tar.gz.sha256" "$tmp/$name.tar.gz.sha256" || die "checksum download failed"
want="$(cut -d' ' -f1 "$tmp/$name.tar.gz.sha256")"
got="$(sha "$tmp/$name.tar.gz")"
[ "$want" = "$got" ] || die "checksum mismatch (expected $want, got $got)"

tar xzf "$tmp/$name.tar.gz" -C "$tmp"
bin="$tmp/$name/vuuut"
[ -f "$bin" ] || die "the archive has no vuuut binary"
chmod 755 "$bin"

dir="${VUUUT_INSTALL_DIR:-}"
sudo=""
if [ -z "$dir" ]; then
  dir="/usr/local/bin"
  if [ ! -w "$dir" ]; then
    if command -v sudo >/dev/null 2>&1; then
      sudo="sudo"
    else
      dir="$HOME/.local/bin"
    fi
  fi
fi
$sudo mkdir -p "$dir"
$sudo mv "$bin" "$dir/vuuut"

say "Installed $("$dir/vuuut" --version 2>/dev/null || echo vuuut) to $dir/vuuut"
case ":$PATH:" in *":$dir:"*) ;; *) say "Add $dir to your PATH to run it as 'vuuut'." ;; esac
say "Next: make a folder for your site, cd into it and run 'vuuut setup' (docs/install.md)."
