//! One drawer that opens from the side the reader picks.

use dioxus::prelude::*;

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

#[component]
pub fn DirectionalDrawerSides() -> Element {
    let mut side = use_signal(|| DrawerSide::Right);
    let mut is_open = use_signal(|| false);
    let mut open_from = move |next: DrawerSide| {
        side.set(next);
        is_open.set(true);
    };

    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-2",
            for option in SIDES {
                Button {
                    key: "{side_name_of(option)}",
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    aria_haspopup: "dialog",
                    onclick: move |_| open_from(option),
                    {side_name_of(option)}
                }
            }
            DirectionalDrawer { open: is_open(), on_open_change: move |open| is_open.set(open),
                DirectionalDrawerContent { side: side(),
                    DirectionalDrawerHeader {
                        DirectionalDrawerTitle {
                            {side_name_of(side())}
                            " drawer"
                        }
                        DirectionalDrawerDescription {
                            "Drag it back toward its edge to close it. A quick flick is enough, and pulling the other way only gives a little."
                        }
                    }
                }
            }
        }
    }
}
