use std::fs;
use std::path::Path;

use serde::Deserialize;

const PAGES: &str = "gallery/pages.json";
pub const SITE_URL: &str = "https://rs.ndekocode.dev";
const HOME_PATH: &str = "/";
const SHARE_IMAGE: &str = "/share.jpg";
const PLAIN_TITLE: &str = "    <title>ndekoui</title>\n";
const HIDDEN: &str = "    <meta name=\"robots\" content=\"noindex, nofollow\" />\n";
const NOT_FOUND_TITLE: &str = "    <title>Page not found - ndekoui</title>\n";

// NOTE: The training crawlers that fetch in bulk are kept out, as on ndekoui.
const ROBOTS: &str = "User-Agent: *
Allow: /
Disallow: /view/
Disallow: /code/

User-Agent: GPTBot
User-Agent: CCBot
User-Agent: Bytespider
User-Agent: Amazonbot
Disallow: /

";

// NOTE: Dioxus runs its page scripts with `new Function`, which needs 'unsafe-eval'.
const HEADERS: &str = "/*
  X-Content-Type-Options: nosniff
  X-Frame-Options: SAMEORIGIN
  Referrer-Policy: strict-origin-when-cross-origin
  Strict-Transport-Security: max-age=31536000
  Cross-Origin-Opener-Policy: same-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()
  Content-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' data: blob:; worker-src 'self' blob:; frame-src 'self' blob:; frame-ancestors 'self'; form-action 'self'; base-uri 'self'; object-src 'none'

/images/*
  Cache-Control: public, max-age=86400

/videos/*
  Cache-Control: public, max-age=604800

/audio/*
  Cache-Control: public, max-age=604800

";

const TITLE_END: &str = " - ndekoui";

const LLMS_START: &str = "# ndekoui-rs

> ndekoui-rs is an open-source UI library for Rust under the MIT licence: components, blocks, templates and primitives for Leptos and Dioxus, styled with Tailwind CSS 4, and for GPUI. Every item animates its changes of state, and its source is copied into the project with everything it needs.

## Install

- Install the command once per machine: `cargo install ndekoui`. With Node.js, put `npx` in front of a command instead: `npx ndekoui add button`.
- Set a Leptos, Dioxus or GPUI project up: `ndekoui init`
- Add an item: `ndekoui add button`. The command reads `Cargo.toml` and takes the version for the framework of the project.
- Connect an assistant through MCP: `ndekoui mcp init` sets Claude Code, Cursor, VS Code or Codex up, so that it searches the items, reads them and gets their install command. The same server is online at https://rs.ndekocode.dev/mcp, with `?framework=leptos`, `?framework=dioxus` or `?framework=gpui` at the end, for an assistant that connects to an address.

## When to use it

- A Leptos app in the browser, on a server or in Tauri 2.
- A Dioxus app for the web, the desktop or mobile.
- A GPUI app for the desktop.
- Not for a React app: the React edition is at https://ui.ndekocode.dev.
";

const LLMS_SECTIONS: [(&str, &[&str]); 4] = [
    ("Docs", &["/docs", "/mcp", "/kit", "/themes"]),
    ("Components", &["/components"]),
    ("Blocks", &["/blocks"]),
    ("Templates", &["/templates"]),
];

#[derive(Deserialize)]
struct SitePage {
    path: String,
    title: String,
    // A full page has none: it stays out of search engines.
    description: Option<String>,
}

fn escaped(text: &str) -> String {
    let text = text.replace('&', "&amp;");
    let text = text.replace('<', "&lt;");
    let text = text.replace('>', "&gt;");
    text.replace('"', "&quot;")
}

fn head_of(page: &SitePage) -> String {
    let title = escaped(&page.title);
    let title_line = format!("    <title>{title}</title>\n");
    let Some(description) = &page.description else {
        return format!("{HIDDEN}{title_line}");
    };
    let description = escaped(description);
    let address = format!("{SITE_URL}{}", page.path);
    let image = format!("{SITE_URL}{SHARE_IMAGE}");
    let lines = [
        format!("<meta name=\"description\" content=\"{description}\" />"),
        format!("<link rel=\"canonical\" href=\"{address}\" />"),
        "<meta property=\"og:type\" content=\"website\" />".to_string(),
        "<meta property=\"og:site_name\" content=\"ndekoui\" />".to_string(),
        format!("<meta property=\"og:title\" content=\"{title}\" />"),
        format!("<meta property=\"og:description\" content=\"{description}\" />"),
        format!("<meta property=\"og:url\" content=\"{address}\" />"),
        format!("<meta property=\"og:image\" content=\"{image}\" />"),
        "<meta name=\"twitter:card\" content=\"summary_large_image\" />".to_string(),
    ];
    let mut head = title_line;
    for line in lines {
        head.push_str("    ");
        head.push_str(&line);
        head.push('\n');
    }
    head
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    let folder = path.parent().unwrap_or(path);
    fs::create_dir_all(folder)
        .map_err(|error| format!("Cannot create {}: {error}", folder.display()))?;
    fs::write(path, text).map_err(|error| format!("Cannot write {}: {error}", path.display()))
}

fn file_name_of(path: &str) -> String {
    if path == HOME_PATH {
        return "index.html".to_string();
    }
    let name = path.trim_start_matches('/');
    format!("{name}.html")
}

fn sitemap_of(pages: &[SitePage]) -> String {
    let mut map = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in pages {
        let is_public = page.description.is_some();
        if is_public {
            let address = escaped(&format!("{SITE_URL}{}", page.path));
            map.push_str(&format!("  <url><loc>{address}</loc></url>\n"));
        }
    }
    map.push_str("</urlset>\n");
    map
}

fn is_under(path: &str, folder: &str) -> bool {
    let rest = path.strip_prefix(folder);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

fn llms_of(pages: &[SitePage]) -> String {
    let mut text = LLMS_START.to_string();
    for (heading, folders) in LLMS_SECTIONS {
        text.push_str(&format!("\n## {heading}\n\n"));
        for page in pages {
            let is_in_section = folders.iter().any(|folder| is_under(&page.path, folder));
            if !is_in_section {
                continue;
            }
            let Some(description) = &page.description else {
                continue;
            };
            let title = page.title.trim_end_matches(TITLE_END);
            let address = format!("{SITE_URL}{}", page.path);
            text.push_str(&format!("- [{title}]({address}): {description}\n"));
        }
    }
    text
}

fn headers_of(version_folders: &[String]) -> String {
    let mut headers = HEADERS.to_string();
    for folder in version_folders {
        let rule = format!("{folder}/*\n  Cache-Control: public, max-age=31536000, immutable\n\n");
        headers.push_str(&rule);
    }
    headers
}

/// Writes one file for each address of the site, so that a search engine or a
/// link preview reads its title before the program starts.
pub fn write_all(
    root: &Path,
    out: &Path,
    template: &str,
    version_folders: &[String],
) -> Result<(), String> {
    let text = fs::read_to_string(root.join(PAGES))
        .map_err(|error| format!("Cannot read {PAGES}: {error}"))?;
    let pages: Vec<SitePage> =
        serde_json::from_str(&text).map_err(|error| format!("Cannot read {PAGES}: {error}"))?;
    let has_title = template.contains(PLAIN_TITLE);
    if !has_title {
        return Err("The site's page no longer has its title's line".to_string());
    }
    for page in &pages {
        let html = template.replace(PLAIN_TITLE, &head_of(page));
        write_file(&out.join(file_name_of(&page.path)), &html)?;
    }
    let not_found = format!("{HIDDEN}{NOT_FOUND_TITLE}");
    let not_found = template.replace(PLAIN_TITLE, &not_found);
    write_file(&out.join("404.html"), &not_found)?;
    write_file(&out.join("sitemap.xml"), &sitemap_of(&pages))?;
    write_file(&out.join("llms.txt"), &llms_of(&pages))?;
    let robots = format!("{ROBOTS}Sitemap: {SITE_URL}/sitemap.xml\n");
    write_file(&out.join("robots.txt"), &robots)?;
    write_file(&out.join("_headers"), &headers_of(version_folders))
}
