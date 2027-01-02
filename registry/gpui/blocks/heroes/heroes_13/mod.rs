pub mod abilities;
pub mod ability_draft;
pub mod ability_notes;
pub mod ability_plan;
pub mod chat;
pub mod chat_parts;
pub mod chat_session;
pub mod data;
pub mod hero;
pub mod point_backdrop;
pub mod point_field;
pub mod point_shapes;
pub mod point_stops;
pub mod use_resting_state;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use self::abilities::Abilities;
use self::chat::Chat;
use self::hero::Hero;
use self::point_backdrop::PointBackdrop;
use self::point_stops::use_anchors;

pub struct Heroes13 {
    key: Key,
}

component!(Heroes13);
ndekoui_gpui::default_new!(Heroes13);

impl Heroes13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let anchors = use_anchors(window, cx);
        let page = Look::new().relative().flex().min_h(vh(100.0)).flex_col();
        div().look(page).child(PointBackdrop::new(anchors)).child(
            div()
                .look(Look::new().relative().z(10).flex_1())
                .role(Role::Main)
                .child(Hero::new(anchors.hero))
                .child(Chat::new(anchors.chat, anchors.chat_card))
                .child(Abilities::new(anchors.abilities)),
        )
    }
}
