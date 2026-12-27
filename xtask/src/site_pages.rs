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

const HEADERS: &str = "/*
  X-Content-Type-Options: nosniff
  X-Frame-Options: SAMEORIGIN
  Referrer-Policy: strict-origin-when-cross-origin
  Strict-Transport-Security: max-age=31536000

";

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
    let robots = format!("{ROBOTS}Sitemap: {SITE_URL}/sitemap.xml\n");
    write_file(&out.join("robots.txt"), &robots)?;
    write_file(&out.join("_headers"), &headers_of(version_folders))
}
