use gpui::Role;
use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

fn separator(orientation: Orientation) -> Look {
    let theme = theme();
    let line = Look::new().flex_shrink_0().bg(theme.border);
    match orientation {
        Orientation::Horizontal => line.h(theme.hairline).w_full(),
        Orientation::Vertical => line.w(theme.hairline).self_stretch(),
    }
}

fn spoken_of(orientation: Orientation) -> gpui::Orientation {
    match orientation {
        Orientation::Horizontal => gpui::Orientation::Horizontal,
        Orientation::Vertical => gpui::Orientation::Vertical,
    }
}

pub struct Separator {
    key: Key,
    orientation: Orientation,
    look: Look,
}

component!(Separator);
ndekoui_gpui::default_new!(Separator);

impl Separator {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            orientation: Orientation::default(),
            look: Look::new(),
        }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Separator {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("separator")
            .look(cn([separator(self.orientation), self.look]))
            .role(Role::Splitter)
            .aria_orientation(spoken_of(self.orientation))
    }
}
