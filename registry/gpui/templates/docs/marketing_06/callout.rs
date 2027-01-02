use ndekoui_gpui::icons::{Icon, InfoIcon, LightbulbIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

use super::pages::Tone;

fn tray_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_xl)
        .px_4()
        .py_3()
        .text_size(px(13.0))
        .line_height(rems(1.25))
}

fn glyph_look() -> Look {
    Look::new().mt_px().size_4().flex_shrink_0()
}

fn tray_of(tone: Tone) -> Look {
    match tone {
        Tone::Info => Look::new().bg(theme().info.opacity(0.1)),
        Tone::Warning => Look::new().bg(theme().warning.opacity(0.1)),
        Tone::Tip => Look::new().bg(theme().success.opacity(0.1)),
    }
}

fn glyph_tone_of(tone: Tone) -> Look {
    match tone {
        Tone::Info => Look::new().text_color(theme().info_foreground),
        Tone::Warning => Look::new().text_color(theme().warning_foreground),
        Tone::Tip => Look::new().text_color(theme().success_foreground),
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

pub struct Callout {
    key: Key,
    tone: Tone,
    children: Vec<AnyElement>,
}

component!(Callout);

#[allow(dead_code)]
impl Callout {
    #[track_caller]
    pub fn new(tone: Tone) -> Self {
        Self {
            key: Key::here(),
            tone,
            children: Vec::new(),
        }
    }
}

impl ParentElement for Callout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Callout {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tone, children, .. } = self;

        let tray = tray_of(tone);
        let look = cn([tray_look(), tray]);
        let glyph_tone = glyph_tone_of(tone);
        let own_glyph_look = cn([glyph_look(), glyph_tone]);
        let glyph = glyph_of(tone);
        let word = word_of(tone);
        div()
            .look(look)
            .child(glyph.draw().look(own_glyph_look).into_any_element())
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(div().look(Look::new().sr_only()).child(format!("{word}: ")))
                    .children(children),
            )
    }
}
