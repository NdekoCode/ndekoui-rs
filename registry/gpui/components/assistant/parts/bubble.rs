use gpui::Role;
use ndekoui_gpui::prelude::*;

use super::panel::enter_look;

fn mine_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .ml_auto()
        .w_fit()
        .max_w(relative(0.85))
        .rounded(theme().radius_xl)
        .rounded_br(theme().radius_sm)
        .px_3()
        .py_2()
        .text_size(px(13.0))
}

fn theirs_look() -> Look {
    Look::new()
        .mr_auto()
        .w_fit()
        .max_w(relative(0.92))
        .text_size(px(13.0))
        .line_height(relative(1.625))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.4))
        .size_1p5()
        .animate(Animation::Pulse)
        .rounded_full()
}

fn bubble_look_of(is_mine: bool) -> Look {
    if is_mine {
        return cn([enter_look(), mine_look()]);
    }
    cn([enter_look(), theirs_look()])
}

pub struct Bubble {
    key: Key,
    is_mine: bool,
    children: Vec<AnyElement>,
}

component!(Bubble);
ndekoui_gpui::default_new!(Bubble);

#[allow(dead_code)]
impl Bubble {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_mine: false,
            children: Vec::new(),
        }
    }

    pub fn is_mine(mut self, is_mine: bool) -> Self {
        self.is_mine = is_mine;
        self
    }
}

impl ParentElement for Bubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Bubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_mine, children, ..
        } = self;

        div().look(bubble_look_of(is_mine)).children(children)
    }
}

pub struct Thinking {
    key: Key,
    label: String,
}

component!(Thinking);
ndekoui_gpui::default_new!(Thinking);

#[allow(dead_code)]
impl Thinking {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for Thinking {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, .. } = self;

        div()
            .look(cn([
                enter_look(),
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            ]))
            .role(Role::Status)
            .child(
                div()
                    .look(Look::new().flex().gap_1())
                    .data("aria-hidden", true)
                    .child(div().look(dot_look()))
                    .child(div().look(cn([dot_look(), Look::new().animation_delay(150)])))
                    .child(div().look(cn([dot_look(), Look::new().animation_delay(300)]))),
            )
            .child(label)
    }
}
