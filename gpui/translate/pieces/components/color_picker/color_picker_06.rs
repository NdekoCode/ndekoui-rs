/// The colours of the preview, in the order of `TOKENS`.
const PREVIEW_NAMES: [&str; 6] = [
    "t-background",
    "t-card",
    "t-foreground",
    "t-muted",
    "t-primary",
    "t-on-primary",
];

fn preview_style_of(theme: &Theme) -> Look {
    let mut look = Look::new();
    for (name, color) in PREVIEW_NAMES.into_iter().zip(theme) {
        look = look.var(name, css_color(&color.css()));
    }
    look
}
