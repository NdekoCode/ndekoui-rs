use ndekoui_gpui::motion::{InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;

use crate::components::ui::settle::Settle;

pub struct Reveal {
    key: Key,
    look: Look,
    group_look: Look,
    children: Vec<AnyElement>,
}

component!(Reveal);
ndekoui_gpui::default_new!(Reveal);

#[allow(dead_code)]
impl Reveal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            group_look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn group_look(mut self, group_look: Look) -> Self {
        self.group_look = group_look;
        self
    }
}

impl ParentElement for Reveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Reveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            look,
            group_look,
            children,
            ..
        } = self;

        let options = InViewOptions {
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        div().look(look).child(view.probe()).child(
            Settle::new()
                .look(group_look)
                .is_shown(view.is_in_view())
                .children(children),
        )
    }
}
