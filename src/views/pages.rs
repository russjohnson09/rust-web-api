use std::collections::HashMap;

use include_dir::{include_dir, Dir};
use pulldown_cmark::{html, Options, Parser};

/// Markdown pages under `content/pages/`, embedded at compile time so the
/// distroless image needs no runtime files. `index.md` is the splash at
/// `/`; any other `<name>.md` is served at `/<name>`.
static PAGES: Dir<'_> = include_dir!("content/pages");
static SHELL: &str = include_str!("pages/shell.html");

/// Render `content/pages/<slug>.md` into a full HTML document, or `None`
/// when no page with that slug exists.
pub fn render(slug: &str) -> Option<String> {
    let name = format!("{slug}.md");
    let source = PAGES
        .files()
        .find(|f| f.path().file_name().and_then(|n| n.to_str()) == Some(name.as_str()))?
        .contents_utf8()?;
    let (meta, markdown) = split_front_matter(source);

    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut body = String::new();
    html::push_html(&mut body, Parser::new_ext(markdown, options));

    let mut tera = tera::Tera::default();
    tera.add_raw_template("shell", SHELL).ok()?;
    let mut ctx = tera::Context::new();
    ctx.insert("title", &meta.get("title").copied());
    ctx.insert("tagline", &meta.get("tagline").copied());
    ctx.insert("body", &body);
    ctx.insert("app", env!("CARGO_PKG_NAME"));
    tera.render("shell", &ctx).ok()
}

/// Jekyll-style front matter: `key: value` lines between `---` fences at
/// the top of the file. Returns the fields and the remaining markdown.
/// Files without a leading fence pass through untouched.
fn split_front_matter(source: &str) -> (HashMap<&str, &str>, &str) {
    let mut fields = HashMap::new();
    let Some(rest) = source.strip_prefix("---") else {
        return (fields, source);
    };
    if !(rest.starts_with('\n') || rest.starts_with("\r\n")) {
        return (fields, source);
    }
    for (idx, _) in rest.match_indices("\n---") {
        let after = &rest[idx + 4..];
        if after.is_empty() || after.starts_with('\n') || after.starts_with('\r') {
            for line in rest[..idx].lines() {
                if let Some((key, value)) = line.split_once(':') {
                    fields.insert(key.trim(), value.trim());
                }
            }
            let body = after
                .strip_prefix("\r\n")
                .or_else(|| after.strip_prefix('\n'))
                .unwrap_or_default();
            return (fields, body);
        }
    }
    (fields, source)
}
