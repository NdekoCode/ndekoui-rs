use gpui::Role;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

fn selected_mark() -> Look {
    Look::new()
        .chip_3d(theme().primary)
        .flex()
        .size(px(18.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
}

pub struct SelectedMark {
    key: Key,
    label: Option<SharedString>,
    look: Look,
}

component!(SelectedMark);
ndekoui_gpui::default_new!(SelectedMark);

impl SelectedMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: None,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SelectedMark {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let label = self.label.filter(|label| !label.is_empty());
        let check = CheckIcon::new()
            .stroke_width(2.5)
            .look(Look::new().size_3());
        div()
            .id("selected-mark")
            .look(cn([selected_mark(), self.look]))
            .when_some(label, |mark, label| {
                mark.role(Role::Image).aria_label(label)
            })
            .child(check)
    }
}
