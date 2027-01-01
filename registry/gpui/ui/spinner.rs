use gpui::Role;
use ndekoui_gpui::icons::LoaderIcon;
use ndekoui_gpui::prelude::*;

fn spinner() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .text_color(theme().muted_foreground)
}

pub struct Spinner {
    key: Key,
    label: SharedString,
    look: Look,
}

component!(Spinner);
ndekoui_gpui::default_new!(Spinner);

impl Spinner {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::new_static("Loading"),
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let turning = Look::new().size_4().animate(Animation::Spin);
        div()
            .id("spinner")
            .look(cn([spinner(), self.look]))
            .role(Role::Status)
            .aria_label(self.label)
            .child(LoaderIcon::new().look(turning))
    }
}
