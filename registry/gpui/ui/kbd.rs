#![allow(dead_code, reason = "a project uses only some of the parts")]

use ndekoui_gpui::prelude::*;

fn kbd() -> Look {
    let theme = theme();
    Look::new()
        .keycap_3d()
        .flex()
        .flex_shrink_0()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(px(5.0))
        .px_1()
        .font_family(FONT)
        .text_size(px(11.0))
        .text_color(theme.muted_foreground)
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .select_none()
        .svg_default(|look| look.size_3())
}

fn kbd_group() -> Look {
    Look::new().flex().items_center().gap_1()
}

pub struct Kbd {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Kbd);
ndekoui_gpui::default_new!(Kbd);

impl Kbd {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Kbd {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().look(cn([kbd(), self.look])).children(self.children)
    }
}

pub struct KbdGroup {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(KbdGroup);
ndekoui_gpui::default_new!(KbdGroup);

impl KbdGroup {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for KbdGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for KbdGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .look(cn([kbd_group(), self.look]))
            .children(self.children)
    }
}
