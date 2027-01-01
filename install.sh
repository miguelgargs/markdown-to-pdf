#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release
bundle='Markdown to PDF.workflow'
dest="$HOME/Library/Services/$bundle"
mkdir -p "$dest/Contents/Resources"
cp "$bundle/Contents/Info.plist" "$bundle/Contents/document.wflow" "$dest/Contents/"
install -m 755 target/release/markdown-to-pdf "$dest/Contents/Resources/markdown-to-pdf"
touch "$dest"
/System/Library/CoreServices/pbs -update
