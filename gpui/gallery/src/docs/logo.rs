use gpui::Role;
use ndekoui_gpui::paint::picture;
use ndekoui_gpui::prelude::*;

const LOGO: &str = include_str!("../../../../gallery/dioxus/icon.svg");

/// The mark of the site.
pub struct NdekoUiLogo {
    key: Key,
    look: Look,
}

component!(NdekoUiLogo);
ndekoui_gpui::default_new!(NdekoUiLogo);

impl NdekoUiLogo {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for NdekoUiLogo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = Look::new().size(px(92.0)).flex_shrink_0();
        div()
            .look(cn([look, self.look]))
            .role(Role::Image)
            .aria_label("ndekoui")
            .child(picture(|_, _| LOGO.to_string()))
    }
}
