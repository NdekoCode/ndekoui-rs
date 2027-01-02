const RUST_THEME: &str = include_str!("theme-rust.css");

const DARK_BLOCK: &str = "\n.dark {\n";

const BLOCK_END: &str = "}\n";

/// Corrected for contrast in every theme: a preset inherits it instead of taking ndekoui's value back.
const SHARED_TOKENS: [&str; 1] = ["destructive"];

pub const RUST_STYLESHEET_NAME: &str = "theme-rust.css";

pub fn rust_stylesheet() -> &'static str {
    RUST_THEME
}

pub fn with_rust_colours(stylesheet: &str) -> Result<String, String> {
    let (light, dark) = blocks_of(stylesheet)?;
    let (rust_light, rust_dark) = blocks_of(RUST_THEME)?;
    let light = recoloured(light, rust_light)?;
    let dark = recoloured(dark, rust_dark)?;
    Ok(format!("{light}{DARK_BLOCK}{dark}"))
}

// NOTE: a preset inherits the tokens it leaves out, so each token Rust recolours needs ndekoui's value.
pub fn with_upstream_colours(preset: &str, upstream: &str) -> Result<String, String> {
    let (light, dark) = blocks_of(preset)?;
    let (upstream_light, upstream_dark) = blocks_of(upstream)?;
    let (rust_light, rust_dark) = blocks_of(RUST_THEME)?;
    let light = completed(light, upstream_light, rust_light)?;
    let dark = completed(dark, upstream_dark, rust_dark)?;
    Ok(format!("{light}{DARK_BLOCK}{dark}"))
}

fn blocks_of(stylesheet: &str) -> Result<(&str, &str), String> {
    let blocks = stylesheet.split_once(DARK_BLOCK);
    blocks.ok_or_else(|| "A theme has no .dark block".to_string())
}

fn token_of(line: &str) -> Option<&str> {
    let declaration = line.strip_prefix("  --")?;
    let (name, _) = declaration.split_once(": ")?;
    Some(name)
}

fn line_of<'a>(block: &'a str, token: &str) -> Option<&'a str> {
    block.lines().find(|line| token_of(line) == Some(token))
}

fn recoloured(block: &str, rust_block: &str) -> Result<String, String> {
    let mut changed = block.to_string();
    for rust_line in rust_block.lines() {
        let Some(token) = token_of(rust_line) else {
            continue;
        };
        let line = line_of(block, token)
            .ok_or_else(|| format!("ndekoui's theme no longer sets --{token}"))?;
        changed = changed.replacen(line, rust_line, 1);
    }
    Ok(changed)
}

fn completed(block: &str, upstream: &str, rust_block: &str) -> Result<String, String> {
    let mut missing = String::new();
    for rust_line in rust_block.lines() {
        let Some(token) = token_of(rust_line) else {
            continue;
        };
        let is_set = line_of(block, token).is_some();
        let is_shared = SHARED_TOKENS.contains(&token);
        if is_set || is_shared {
            continue;
        }
        let line = line_of(upstream, token)
            .ok_or_else(|| format!("ndekoui's theme no longer sets --{token}"))?;
        missing.push_str(line);
        missing.push('\n');
    }
    let declarations = block
        .trim_end()
        .strip_suffix('}')
        .ok_or("A preset block is not closed")?;
    Ok(format!("{declarations}{missing}{BLOCK_END}"))
}
