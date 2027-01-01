use pulldown_cmark::{html, Event, Options, Parser};
use std::{
    env,
    error::Error,
    ffi::OsString,
    fs,
    io::{ErrorKind, Write},
    os::unix::ffi::OsStrExt,
    path::Path,
    process::Command,
};
use tempfile::Builder;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CHROME: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const HEADER: &str = r#"<!doctype html><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src file: data:; style-src 'unsafe-inline'; base-uri 'none'">
<style>
@page { margin: 18mm } body { font: 11pt/1.5 -apple-system, sans-serif; color: #202124; overflow-wrap: anywhere }
h1,h2,h3 { break-after: avoid } pre,code { font: .9em Menlo, monospace } pre { white-space: pre-wrap; background: #f4f4f4; padding: 1em }
blockquote { margin-left: 0; border-left: 3px solid #bbb; padding-left: 1em } table { border-collapse: collapse } th,td { border: 1px solid #bbb; padding: .3em .6em } img { max-width: 100% }
</style>"#;

fn file_url(path: &Path) -> String {
    let mut url = String::from("file://");
    for &b in path.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

fn convert(path: &Path) -> Result<()> {
    let dir = path.parent().ok_or("Missing source folder")?;
    let markdown = fs::read_to_string(path)?;
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let events = Parser::new_ext(&markdown, opts).map(|event| match event {
        Event::Html(s) | Event::InlineHtml(s) => Event::Text(s),
        other => other,
    });
    let mut page = HEADER.to_owned();
    html::push_html(&mut page, events);
    // In the source folder so that relative image links continue to work.
    let mut input = Builder::new()
        .prefix(".md-print-")
        .suffix(".html")
        .tempfile_in(dir)?;
    input.write_all(page.as_bytes())?;
    let pdf = Builder::new()
        .prefix(".md-print-")
        .suffix(".pdf")
        .tempfile_in(dir)?;
    let profile = tempfile::tempdir()?;
    let output = Command::new(CHROME)
        .args([
            "--headless",
            "--disable-background-networking",
            "--disable-extensions",
            "--no-first-run",
            "--no-pdf-header-footer",
        ])
        .arg(format!("--user-data-dir={}", profile.path().display()))
        .arg(format!("--print-to-pdf={}", pdf.path().display()))
        .arg(file_url(input.path()))
        .output()
        .map_err(|e| format!("Cannot launch Google Chrome: {e}"))?;
    if !output.status.success() || fs::metadata(pdf.path())?.len() == 0 {
        return Err(format!(
            "Chrome did not produce a PDF. {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let mut pdf = pdf;
    for n in 1.. {
        let mut name = OsString::from(path.file_stem().ok_or("Missing file name")?);
        if n > 1 {
            name.push(format!(" {n}"));
        }
        name.push(".pdf");
        match pdf.persist_noclobber(dir.join(name)) {
            Ok(_) => return Ok(()),
            Err(e) if e.error.kind() == ErrorKind::AlreadyExists => pdf = e.file,
            Err(e) => return Err(e.error.into()),
        }
    }
    unreachable!()
}

fn main() {
    for arg in env::args_os().skip(1) {
        let path = env::current_dir().unwrap().join(arg);
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
        {
            if let Err(e) = convert(&path) {
                eprintln!("{}: {e}", path.display());
                std::process::exit(1);
            }
        }
    }
}
