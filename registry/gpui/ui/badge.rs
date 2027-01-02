use gpui::FontWeight;
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Success,
    Warning,
    Info,
    Destructive,
}

fn tinted(tint: Hsla, ink: Hsla) -> Look {
    Look::new().bg(tint.opacity(0.1)).text_color(ink)
}

impl BadgeVariant {
    pub fn look(self) -> Look {
        let theme = theme();
        let ink = theme.foreground;
        match self {
            Self::Default => tinted(theme.primary, theme.primary_ink),
            Self::Secondary => Look::new().bg(ink.opacity(0.06)).text_color(ink),
            Self::Outline => Look::new()
                .bg(theme.card)
                .text_color(ink)
                .ring(theme.hairline, theme.border),
            Self::Success => tinted(theme.success, theme.success_foreground),
            Self::Warning => tinted(theme.warning, theme.warning_foreground),
            Self::Info => tinted(theme.info, theme.info_foreground),
            Self::Destructive => tinted(theme.destructive, theme.destructive_ink),
        }
    }
}

fn badge_base() -> Look {
    Look::new()
        .flex()
        .h_5()
        .w_fit()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap_1()
        .whitespace_nowrap()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .svg_default(|look| look.size_3())
}

pub fn badge_variants(variant: BadgeVariant) -> Look {
    cn([badge_base(), variant.look()])
}

control! {
    Badge as "badge" {
        props { variant: BadgeVariant = BadgeVariant::default() }
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([badge_variants(self.variant), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}
