#!/usr/bin/env bash
set -euo pipefail

BIN_DIR="${HOME}/.local/bin"
mkdir -p "$BIN_DIR"

echo "🐮 Building cowfetch..."
cargo build --release

install -m 755 target/release/cowfetch "$BIN_DIR/cowfetch"
echo "✅ Installed to $BIN_DIR/cowfetch"

case ":${PATH}:" in
  *":${BIN_DIR}:"*) ;;
  *)
    echo
    echo "⚠️  $BIN_DIR is not in your PATH."
    echo "    Add this line to ~/.bashrc or ~/.zshrc:"
    echo "      export PATH=\"\$HOME/.local/bin:\$PATH\""
    ;;
esac