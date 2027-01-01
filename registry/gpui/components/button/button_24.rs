use ndekoui_gpui::icons::BookmarkIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle::{ToggleSize, ToggleVariant, toggle_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

fn bookmark_toggle_look() -> Look {
    Look::new()
        .size_8()
        .px_0()
        .hover(|look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
        .when_data("pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
}

fn bookmark_hint_of(is_bookmarked: bool) -> &'static str {
    if is_bookmarked {
        return "Remove bookmark";
    }
    "Bookmark this"
}

fn pressed_mark_of(is_pressed: bool) -> Option<&'static str> {
    is_pressed.then_some("")
}

pub struct Button24 {
    key: Key,
}

component!(Button24);
ndekoui_gpui::default_new!(Button24);

#[allow(dead_code)]
impl Button24 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button24 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_bookmarked = use_signal(window, cx, || false);
        let toggle_looks = toggle_variants(ToggleVariant::Default, ToggleSize::Default);
        let look = cn([toggle_looks, bookmark_toggle_look()]);
        let pressed_mark = pressed_mark_of(is_bookmarked());
        let hint = bookmark_hint_of(is_bookmarked());
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(look)
                    .on_click({
                        let is_bookmarked = is_bookmarked.clone();
                        move |_| is_bookmarked.toggle()
                    })
                    .aria_label("Bookmark this")
                    .aria_pressed(is_bookmarked())
                    .data("pressed", pressed_mark.is_some())
                    .child(BookmarkIcon::new()),
            )
            .child(TooltipContent::new().child(hint))
    }
}
