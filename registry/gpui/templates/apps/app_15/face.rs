use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::model::Status;

fn dot_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().card)
        .absolute()
        .right_0()
        .bottom_0()
        .size_2p5()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

pub struct Face {
    key: Key,
    name: &'static str,
    status: Status,
    look: Look,
}

component!(Face);

#[allow(dead_code)]
impl Face {
    #[track_caller]
    pub fn new(status: Status) -> Self {
        Self {
            key: Key::here(),
            name: "",
            status,
            look: Look::new().size_8(),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Face {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name, status, look, ..
        } = self;

        div()
            .look(Look::new().relative().flex().flex_shrink_0())
            .child(Avatar::new().look(look).seed(name))
            .child(div().look(cn([dot_look(), status.dot()])))
    }
}
