use ndekoui_gpui::prelude::*;

use super::diff::Kind;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn head_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .flex()
        .min_h_12()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .px_4()
        .py_2()
}

pub fn number_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .w_10()
        .flex_shrink_0()
        .pr_2()
        .text_right()
        .tabular()
        .select_none()
}

pub fn code_look() -> Look {
    Look::new()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.5))
}

pub fn row_look_of(kind: Kind) -> Look {
    match kind {
        Kind::Same => Look::new(),
        Kind::Removed => Look::new().bg(theme().destructive.opacity(0.08)),
        Kind::Added => Look::new().bg(theme().success.opacity(0.1)),
    }
}

pub fn mark_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Same => " ",
        Kind::Removed => "-",
        Kind::Added => "+",
    }
}

pub fn mark_look_of(kind: Kind) -> Look {
    match kind {
        Kind::Same => Look::new()
            .w_5()
            .flex_shrink_0()
            .text_center()
            .select_none(),
        Kind::Removed => Look::new()
            .text_color(theme().destructive_ink)
            .w_5()
            .flex_shrink_0()
            .text_center()
            .select_none(),
        Kind::Added => Look::new()
            .text_color(theme().success_foreground)
            .w_5()
            .flex_shrink_0()
            .text_center()
            .select_none(),
    }
}

pub fn piece_look_of(kind: Kind) -> Look {
    match kind {
        Kind::Same => Look::new(),
        Kind::Removed => Look::new()
            .bg(theme().destructive.opacity(0.2))
            .rounded_xs(),
        Kind::Added => Look::new().bg(theme().success.opacity(0.25)).rounded_xs(),
    }
}

pub fn number_text_of(number: Option<usize>) -> String {
    number.map(|number| number.to_string()).unwrap_or_default()
}

pub struct Counts {
    key: Key,
    added: usize,
    removed: usize,
}

component!(Counts);
ndekoui_gpui::default_new!(Counts);

#[allow(dead_code)]
impl Counts {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            added: 0,
            removed: 0,
        }
    }

    pub fn added(mut self, added: usize) -> Self {
        self.added = added;
        self
    }

    pub fn removed(mut self, removed: usize) -> Self {
        self.removed = removed;
        self
    }
}

impl RenderOnce for Counts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { added, removed, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .gap_2()
                    .text_xs()
                    .line_height(rems(1.0))
                    .font_weight(FontWeight::MEDIUM)
                    .tabular(),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().success_foreground))
                    .child(div().look(Look::new().sr_only()).child("Lines added: "))
                    .child(format!("+{added}")),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().destructive_ink))
                    .child(div().look(Look::new().sr_only()).child("Lines removed: "))
                    .child(format!("-{removed}")),
            )
    }
}
