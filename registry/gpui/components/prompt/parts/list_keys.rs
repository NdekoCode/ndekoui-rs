use ndekoui_gpui::prelude::*;

use crate::components::ui::kbd::{Kbd, KbdGroup};

#[derive(Clone, Copy, PartialEq)]
pub enum ListKey {
    Move,
    Enter,
    Tab,
    Escape,
}

fn key_motion_look() -> Look {
    Look::new().transition(Moves::MOVE | Moves::COLORS, 150, Curve::Default)
}

fn pressed_look() -> Look {
    Look::new()
        .scale(0.9)
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().primary_ink)
}

fn keys_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_1()
        .text_xs()
        .line_height(rems(1.0))
}

fn pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return pressed_look();
    }
    Look::new()
}

fn key_look_of(pressed: Option<ListKey>, key: ListKey) -> Look {
    let is_pressed = pressed == Some(key);
    cn([key_motion_look(), pressed_of(is_pressed)])
}

pub struct ListKeys {
    key: Key,
    pressed: Option<ListKey>,
    has_groups: bool,
    enter_label: &'static str,
    look: Look,
}

component!(ListKeys);
ndekoui_gpui::default_new!(ListKeys);

#[allow(dead_code)]
impl ListKeys {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pressed: None,
            has_groups: false,
            enter_label: "picks",
            look: Look::new(),
        }
    }

    pub fn pressed(mut self, pressed: ListKey) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn has_groups(mut self, has_groups: bool) -> Self {
        self.has_groups = has_groups;
        self
    }

    pub fn enter_label(mut self, enter_label: &'static str) -> Self {
        self.enter_label = enter_label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ListKeys {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            pressed,
            has_groups,
            enter_label,
            look,
            ..
        } = self;

        let move_look = key_look_of(pressed, ListKey::Move);
        let enter_look = key_look_of(pressed, ListKey::Enter);
        let tab_look = key_look_of(pressed, ListKey::Tab);
        let escape_look = key_look_of(pressed, ListKey::Escape);
        let looks = cn([keys_look(), look]);
        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(
                        KbdGroup::new()
                            .data("aria-hidden", true)
                            .child(Kbd::new().look(move_look.clone()).child("↑"))
                            .child(Kbd::new().look(move_look).child("↓")),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child("Up and Down arrows"),
                    )
                    .child("move"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(Kbd::new().look(enter_look).child("Enter"))
                    .child(format!(" {enter_label}")),
            )
            .when(has_groups, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_1())
                        .child(Kbd::new().look(tab_look).child("Tab"))
                        .child(" next group"),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(Kbd::new().look(escape_look).child("Esc"))
                    .child(" closes"),
            )
    }
}
