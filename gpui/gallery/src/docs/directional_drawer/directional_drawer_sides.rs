use ndekoui_gpui::prelude::*;

use crate::components::core::directional_drawer::{
    DirectionalDrawer, DirectionalDrawerContent, DirectionalDrawerDescription,
    DirectionalDrawerHeader, DirectionalDrawerTitle, DrawerSide,
};
use crate::components::ui::button::{Button, ButtonVariant};

const SIDES: [DrawerSide; 4] = [
    DrawerSide::Top,
    DrawerSide::Right,
    DrawerSide::Bottom,
    DrawerSide::Left,
];

fn side_name_of(side: DrawerSide) -> &'static str {
    match side {
        DrawerSide::Top => "Top",
        DrawerSide::Right => "Right",
        DrawerSide::Bottom => "Bottom",
        DrawerSide::Left => "Left",
    }
}

pub struct DirectionalDrawerSides {
    key: Key,
}

component!(DirectionalDrawerSides);
ndekoui_gpui::default_new!(DirectionalDrawerSides);

#[allow(dead_code)]
impl DirectionalDrawerSides {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DirectionalDrawerSides {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = use_signal(window, cx, || DrawerSide::Right);
        let is_open = use_signal(window, cx, || false);
        let open_from = move |next: DrawerSide| {
            side.set(next);
            is_open.set(true);
        };

        div()
            .look(Look::new().flex().flex_wrap().items_center().justify_center().gap_2())
            .children(
                SIDES
                    .into_iter()
                    .map(|option| {
                        Button::new()
                            .key(side_name_of(option))
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .aria_haspopup("dialog")
                            .on_click(move |_| open_from(option))
                            .child(side_name_of(option))
                    }),
            )
            .child(
                DirectionalDrawer::new()
                    .open(is_open())
                    .on_open_change(move |open| is_open.set(open))
                    .child(
                        DirectionalDrawerContent::new()
                            .side(side())
                            .child(
                                DirectionalDrawerHeader::new()
                                    .child(
                                        DirectionalDrawerTitle::new()
                                            .child(side_name_of(side()))
                                            .child(" drawer"),
                                    )
                                    .child(
                                        DirectionalDrawerDescription::new()
                                            .child(
                                                "Drag it back toward its edge to close it. A quick flick is enough, and pulling the other way only gives a little.",
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
