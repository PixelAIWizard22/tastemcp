#!/bin/sh
# tastemcp installer — one line, zero dependencies (no Rust/Node/Python/brew).
#
#   curl -fsSL https://raw.githubusercontent.com/julian/tastemcp/main/install.sh | sh
#
# Downloads the static binary for your platform from GitHub Releases into
# ~/.local/bin (override with PREFIX=/usr/local/bin). Then:  tastemcp mcp-install opencode
set -eu

REPO="${REPO:-julian/tastemcp}"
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
# releases ship <name>-<target>[.tar.gz]; try bare binary then tarball
if ! curl -fsSL -o "$tmp/$BIN" "$base/$BIN-$target"; then
  curl -fsSL -o "$tmp/$BIN.tar.gz" "$base/$BIN-$target.tar.gz"
  tar -xzf "$tmp/$BIN.tar.gz" -C "$tmp"
fi

# checksum verification when the release provides one and the tool exists
if command -v sha256sum >/dev/null 2>&1 || command -v shasum >/dev/null 2>&1; then
  if curl -fsSL -o "$tmp/checksums.txt" "$base/checksums.txt"; then
    ( cd "$tmp" && grep "$BIN-$target" checksums.txt > sums.txt || true )
    if [ -s "$tmp/sums.txt" ]; then
      if command -v sha256sum >/dev/null 2>&1; then
        ( cd "$tmp" && sha256sum -c sums.txt --quiet ) || { echo "checksum mismatch — aborting" >&2; exit 1; }
      else
        ( cd "$tmp" && shasum -a 256 -c sums.txt --quiet ) || { echo "checksum mismatch — aborting" >&2; exit 1; }
      fi
      echo "✓ checksum verified"
    fi
  fi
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
