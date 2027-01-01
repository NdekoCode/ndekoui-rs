use ndekoui_gpui::labels::press_control;
use ndekoui_gpui::prelude::*;

#[allow(unused_imports, reason = "only a control that a label names needs it")]
pub use ndekoui_gpui::labels::use_labelled;

pub fn label_recipe() -> Look {
    Look::new()
        .flex()
        .select_none()
        .items_center()
        .gap_2()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.0))
        .text_color(theme().foreground)
        .peer_data("peer", "disabled", |look| {
            look.cursor_not_allowed().opacity(0.5)
        })
        .group_data("group", "disabled", |look| look.opacity(0.5))
}

pub struct Label {
    key: Key,
    id: SharedString,
    r#for: Option<SharedString>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Label);
ndekoui_gpui::default_new!(Label);

impl Label {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: SharedString::new_static("label"),
            r#for: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    pub fn r#for(mut self, r#for: impl Into<SharedString>) -> Self {
        self.r#for = Some(r#for.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Label {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Label {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .look(cn([label_recipe(), self.look]))
            .when_some(self.r#for, |label, control| {
                label.on_click(move |_, window, cx| {
                    press_control(&control, window, cx);
                })
            })
            .children(self.children)
    }
}
