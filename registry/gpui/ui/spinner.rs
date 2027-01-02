use gpui::Role;
use ndekoui_gpui::control::Attributes;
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
    look: Look,
    attributes: Attributes,
}

component!(Spinner);
ndekoui_gpui::default_new!(Spinner);
ndekoui_gpui::attributes!(Spinner);

impl Spinner {
    #[track_caller]
    pub fn new() -> Self {
        let spinner = Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("spinner"),
        };
        spinner.role(Role::Status).aria_label("Loading")
    }

    pub fn label(self, label: impl Into<SharedString>) -> Self {
        self.aria_label(label)
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let turning = Look::new().size_4().animate(Animation::Spin);
        self.attributes
            .draw(cn([spinner(), self.look]))
            .child(LoaderIcon::new().look(turning))
    }
}
