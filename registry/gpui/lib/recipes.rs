#![allow(dead_code, reason = "a project uses only some of the recipes")]

use ndekoui_gpui::prelude::*;

const SHADOW_STRENGTH: f32 = 0.05;

pub fn popup_transition() -> Look {
    popup_moves(Look::new())
}

fn popup_moves(look: Look) -> Look {
    look.transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .starting(|look| look.scale(0.95).opacity(0.0))
        .ending(|look| look.transition_duration(100).scale(0.95).opacity(0.0))
}

fn focus_line(look: Look) -> Look {
    let color = theme().ring.opacity(0.25);
    look.focus_visible(move |look| look.ring(px(3.0), color))
}

pub fn focus_ring() -> Look {
    focus_line(Look::new())
}

fn invalid_line(look: Look, state: &'static str) -> Look {
    let destructive = theme().destructive;
    look.when_data(state, move |look| {
        look.border_color(destructive.opacity(0.6))
            .ring_color(destructive.opacity(0.2))
            .dark(move |look| look.ring_color(destructive.opacity(0.4)))
    })
}

pub fn control_recipe() -> Look {
    let theme = theme();
    let foreground = theme.foreground;
    let shadow = BoxShadow::new(px(0.0), px(1.0), black().opacity(SHADOW_STRENGTH));
    let resting = Look::new()
        .w_full()
        .min_w_0()
        .rounded(theme.radius_md)
        .border_1()
        .border_color(transparent_black())
        .bg(theme.card)
        .text_size(rems(1.0))
        .line_height(relative(1.5))
        .text_color(foreground)
        .shadow_css(&[shadow.blur_radius(px(2.0))])
        .ring(theme.hairline, foreground.opacity(0.12))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .selection(move |look| look.bg(theme.primary).text_color(theme.primary_foreground))
        .placeholder(move |look| look.text_color(theme.muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
        .dark(move |look| {
            look.bg(foreground.opacity(0.04))
                .ring_color(foreground.opacity(0.15))
        })
        .focus_visible(move |look| {
            look.border_color(foreground.opacity(0.3))
                .dark(move |look| look.border_color(foreground.opacity(0.25)))
        })
        .disabled(|look| look.cursor_not_allowed().opacity(0.5));
    let focused = focus_line(resting);
    let described = invalid_line(focused, "aria-invalid");
    invalid_line(described, "invalid")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl ControlSize {
    pub fn look(self) -> Look {
        match self {
            Self::Sm => Look::new()
                .h_7()
                .px_2()
                .text_size(rems(0.75))
                .line_height(relative(4.0 / 3.0))
                .md(|look| look.text_size(rems(0.75))),
            Self::Default => Look::new().h_8().px_2p5(),
            Self::Lg => Look::new().h_9().px_3(),
        }
    }
}

pub fn popup_motion() -> Look {
    popup_moves(Look::new())
}

pub fn menu_popup() -> Look {
    let popup = Look::new()
        .surface_raised()
        .using(|look, vars| look.max_h(vars.px("available-height")))
        .min_w_48()
        .overflow_y_scroll()
        .rounded(theme().radius_xl)
        .p_1();
    popup_moves(popup)
}

pub fn menu_item() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .h_8()
        .w_full()
        .cursor_default()
        .select_none()
        .items_center()
        .gap_2p5()
        .rounded(theme.radius_md)
        .px_2()
        .text_size(px(13.0))
        .text_color(theme.foreground)
        .when_data("highlighted", move |look| {
            look.bg(theme.foreground.opacity(0.05))
        })
        .when_data("disabled", |look| look.opacity(0.5))
        .svg_default(move |look| look.size_4().text_color(theme.muted_foreground))
}

pub fn menu_item_destructive() -> Look {
    let theme = theme();
    Look::new()
        .text_color(theme.destructive_ink)
        .when_data("highlighted", move |look| {
            look.bg(theme.destructive.opacity(0.1))
        })
        .svg_default(move |look| look.text_color(theme.destructive_ink))
}

pub fn menu_label() -> Look {
    Look::new()
        .px_2()
        .py_1p5()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
}

pub fn menu_separator() -> Look {
    let theme = theme();
    Look::new()
        .mx(px(-4.0))
        .my_1()
        .h(theme.hairline)
        .bg(theme.border)
}

pub fn menu_shortcut() -> Look {
    Look::new()
        .ml_auto()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .tabular()
        .tracking(0.0)
        .text_color(theme().muted_foreground)
}

pub fn overlay_backdrop() -> Look {
    Look::new()
        .fixed()
        .inset_0()
        .z(50)
        .bg(black().opacity(0.4))
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
        .ending(|look| look.opacity(0.0))
}
