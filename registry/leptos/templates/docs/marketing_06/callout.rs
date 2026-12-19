use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Icon, IconProps, InfoIcon, LightbulbIcon, TriangleAlertIcon};

use super::pages::Tone;

const TRAY: &str = "flex items-start gap-3 rounded-xl px-4 py-3 text-[13px] leading-5";

const GLYPH: &str = "mt-px size-4 shrink-0";

fn tray_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Info => "bg-info/10",
        Tone::Warning => "bg-warning/10",
        Tone::Tip => "bg-success/10",
    }
}

fn glyph_tone_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Info => "text-info-foreground",
        Tone::Warning => "text-warning-foreground",
        Tone::Tip => "text-success-foreground",
    }
}

fn glyph_of(tone: Tone) -> Icon {
    match tone {
        Tone::Info => InfoIcon,
        Tone::Warning => TriangleAlertIcon,
        Tone::Tip => LightbulbIcon,
    }
}

fn word_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Info => "Note",
        Tone::Warning => "Warning",
        Tone::Tip => "Tip",
    }
}

/// A note beside the text, tinted by its tone, which screen readers hear named first.
#[component]
pub fn Callout(tone: Tone, children: Children) -> impl IntoView {
    let tray = tray_of(tone);
    let class = cn(&[TRAY, tray]);
    let glyph_tone = glyph_tone_of(tone);
    let glyph_class = cn(&[GLYPH, glyph_tone]);
    let props = IconProps::builder().class(glyph_class).build();
    let glyph = glyph_of(tone);
    let glyph_view = glyph(props);
    let word = word_of(tone);
    view! {
        <div class=class>
            {glyph_view}
            <p class="min-w-0 text-pretty">
                <span class="sr-only">{word}": "</span>
                {children()}
            </p>
        </div>
    }
}
