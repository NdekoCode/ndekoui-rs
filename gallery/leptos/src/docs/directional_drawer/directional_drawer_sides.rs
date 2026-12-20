//! One drawer that opens from the side the reader picks.

use leptos::prelude::*;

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
pub fn DirectionalDrawerSides() -> impl IntoView {
    let side = RwSignal::new(DrawerSide::Right);
    let is_open = RwSignal::new(false);
    let open_from = move |next: DrawerSide| {
        side.set(next);
        is_open.set(true);
    };
    let buttons = SIDES.map(|option| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                attr:aria-haspopup="dialog"
                on_click=move |_| open_from(option)
            >
                {side_name_of(option)}
            </Button>
        }
    });

    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            {buttons}
            <DirectionalDrawer open=is_open on_open_change=move |open| is_open.set(open)>
                <DirectionalDrawerContent side=side>
                    <DirectionalDrawerHeader>
                        <DirectionalDrawerTitle>
                            {move || side_name_of(side.get())} " drawer"
                        </DirectionalDrawerTitle>
                        <DirectionalDrawerDescription>
                            "Drag it back toward its edge to close it. A quick flick is enough, and pulling the other way only gives a little."
                        </DirectionalDrawerDescription>
                    </DirectionalDrawerHeader>
                </DirectionalDrawerContent>
            </DirectionalDrawer>
        </div>
    }
}
