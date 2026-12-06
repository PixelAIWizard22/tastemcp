#!/bin/sh
# tastemcp installer — one line, zero dependencies (no Rust/Node/Python/brew).
#
#   curl -fsSL https://raw.githubusercontent.com/PixelAIWizard22/tastemcp/main/install.sh | sh
#
# Downloads the static binary for your platform from GitHub Releases into
# ~/.local/bin (override with PREFIX=/usr/local/bin). Then:  tastemcp mcp-install opencode
set -eu

REPO="${REPO:-PixelAIWizard22/tastemcp}"
PREFIX="${PREFIX:-$HOME/.local/bin}"
BIN="tastemcp"

os="$(uname -s | tr '[:upper:]' '[:lower:]')"
arch="$(uname -m)"
case "$os-$arch" in
  darwin-arm64)  target="aarch64-apple-darwin" ;;
  darwin-x86_64) target="x86_64-apple-darwin" ;;
  linux-x86_64)  target="x86_64-unknown-linux-musl" ;;
  linux-aarch64) target="aarch64-unknown-linux-musl" ;;
  *) echo "unsupported platform: $os-$arch (open an issue?)" >&2; exit 1 ;;
esac

base="https://github.com/$REPO/releases/latest/download"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "→ tastemcp for $target"
# releases ship <name>-<target>.tar.gz (+ .zip on windows) with per-asset .sha256
asset="$BIN-$target"
if ! curl -fsSL -o "$tmp/$BIN" "$base/$asset"; then
  curl -fsSL -o "$tmp/$asset.tar.gz" "$base/$asset.tar.gz" || {
    echo "download failed: $base/$asset(.tar.gz)" >&2; exit 1;
  }
  # verify the archive against its published sha256 before trusting it
  if curl -fsSL -o "$tmp/$asset.sha256" "$base/$asset.sha256"; then
    expected="$(cut -d' ' -f1 < "$tmp/$asset.sha256" | tr -d ' \r\n')"
    if command -v sha256sum >/dev/null 2>&1; then
      actual="$(sha256sum "$tmp/$asset.tar.gz" | cut -d' ' -f1)"
    else
      actual="$(shasum -a 256 "$tmp/$asset.tar.gz" | cut -d' ' -f1)"
    fi
    if [ "$expected" != "$actual" ]; then
      echo "checksum mismatch for $asset — aborting (expected $expected, got $actual)" >&2
      exit 1
    fi
    echo "✓ checksum verified ($asset.sha256)"
  fi
  tar -xzf "$tmp/$asset.tar.gz" -C "$tmp"
fi

mkdir -p "$PREFIX"
install -m 755 "$tmp/$BIN" "$PREFIX/$BIN"
echo "✓ installed $PREFIX/$BIN"

case ":$PATH:" in
  *":$PREFIX:"*) ;;
  *) echo "  add to PATH:  export PATH=\"\$PATH:$PREFIX\"" ;;
esac

echo
echo "next:"
echo "  tastemcp mcp-install opencode    # or claude | cursor | zed  (writes the config for you)"
echo "  tastemcp scan src/               # vet third-party skills/prompts"
echo "  tastemcp film init               # optional: code-made films"
