use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_motion::Fold;

fn inert_of(is_shown: bool) -> Option<bool> {
    if is_shown {
        return None;
    }
    Some(true)
}

pub struct Collapse {
    key: Key,
    is_shown: bool,
    children: Vec<AnyElement>,
}

component!(Collapse);
ndekoui_gpui::default_new!(Collapse);

#[allow(dead_code)]
impl Collapse {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            children: Vec::new(),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }
}

impl ParentElement for Collapse {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapse {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_shown, children, ..
        } = self;

        let row_inert = inert_of(is_shown);
        let content = html::tag().inert(row_inert.is_some()).children(children);
        Fold::new().open(is_shown).child(content)
    }
}
