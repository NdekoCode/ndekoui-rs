use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use super::motion::{SwapKind, swap_variants_of};

fn swap_look() -> Look {
    Look::new().relative().flex().items_center()
}

fn content_look() -> Look {
    Look::new().flex().items_center().whitespace_nowrap()
}

#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Drawing,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

pub struct Swap {
    key: Key,
    swap_key: String,
    kind: SwapKind,
    look: Option<Look>,
    content_look: Option<Look>,
    content: Drawing,
}

component!(Swap);
ndekoui_gpui::default_new!(Swap);

#[allow(dead_code)]
impl Swap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            swap_key: String::new(),
            kind: Default::default(),
            look: None,
            content_look: None,
            content: Drawing::default(),
        }
    }

    pub fn swap_key(mut self, swap_key: impl Into<String>) -> Self {
        self.swap_key = swap_key.into();
        self
    }

    pub fn kind(mut self, kind: SwapKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn content_look(mut self, content_look: Look) -> Self {
        self.content_look = Some(content_look);
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderOnce for Swap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            swap_key,
            kind,
            look,
            content_look: own_content_look,
            content,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion(), kind);
        let content = SwapContent {
            key: swap_key,
            element: content,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows();
        let caller_looks = look.unwrap_or_default();
        let own_swap_look = cn([swap_look(), caller_looks]);
        let content_looks = own_content_look.unwrap_or_default();
        let row_look = cn([content_look(), content_looks]);
        div()
            .look(own_swap_look)
            .children(rows.into_iter().map(|row| {
                SwapRow::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .look(row_look.clone())
            }))
    }
}

struct SwapRow {
    key: Key,
    content: SwapContent,
    presence: PresenceRow,
    motion: PresenceMotion,
    look: Look,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(content: SwapContent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            content,
            presence,
            motion,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content,
            presence,
            motion,
            look,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .child(content.element)
            .carried(presence)
    }
}
