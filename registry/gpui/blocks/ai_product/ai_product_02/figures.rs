use gpui::Role;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

use super::data::TODAY;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

struct Figure {
    key: Key,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for Figure {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Figure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_xl)
                    .p_4(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .children(children),
            )
    }
}

pub struct Figures {
    key: Key,
    is_rolled: bool,
    waiting: f64,
}

component!(Figures);
ndekoui_gpui::default_new!(Figures);

#[allow(dead_code)]
impl Figures {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_rolled: false,
            waiting: 0.0,
        }
    }

    pub fn is_rolled(mut self, is_rolled: bool) -> Self {
        self.is_rolled = is_rolled;
        self
    }

    pub fn waiting(mut self, waiting: f64) -> Self {
        self.waiting = waiting;
        self
    }
}

impl RenderOnce for Figures {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_rolled, waiting, ..
        } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(2)
                    .gap_3()
                    .at_container(px(768.0), |look| look.grid_cols(4)),
            )
            .role(Role::List)
            .aria_label("Today")
            .child(
                Figure::new()
                    .label("Runs today")
                    .child(MotionNumber::new().value(shown_of(is_rolled, TODAY.runs))),
            )
            .child(
                Figure::new()
                    .label("Tasks finished")
                    .child(MotionNumber::new().value(shown_of(is_rolled, TODAY.finished))),
            )
            .child(
                Figure::new()
                    .label("Waiting on you")
                    .child(MotionNumber::new().value(waiting)),
            )
            .child(
                Figure::new().label("Spent today").child(
                    MotionNumber::new()
                        .value(shown_of(is_rolled, TODAY.spent_usd))
                        .prefix("$")
                        .format(MONEY),
                ),
            )
    }
}
