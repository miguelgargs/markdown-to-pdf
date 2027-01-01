# Markdown to PDF

Right-click a Markdown file in Finder and choose **Quick Actions → Markdown to PDF** (or look under **Services**). The PDF is saved beside the source. If that name is taken, the action uses `name 2.pdf`, `name 3.pdf`, and so on. Multiple selections work too.

The Automator action launches a Rust binary. It parses Markdown with `pulldown-cmark` and prints through the installed Google Chrome in headless mode, using a temporary profile. Local images are supported; remote images are blocked and raw HTML is shown as text.

To rebuild and install for the current macOS user, run `./install.sh` with Rust installed. Chrome must be in `/Applications/Google Chrome.app`. To uninstall, delete `~/Library/Services/Markdown to PDF.workflow`.

## Development with Nix

On macOS with Nix flakes enabled, run these commands from the repository root:

```sh
nix develop
cargo build --locked
```

The shell provides Cargo, rustc, rustfmt, and Clippy. To install your build as a Finder action, run `./install.sh` inside the shell. Chrome is only needed when converting a file.
