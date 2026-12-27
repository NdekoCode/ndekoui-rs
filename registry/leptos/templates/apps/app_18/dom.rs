use leptos::prelude::*;
use leptos::web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};

pub fn show_video() {
    let found = document().query_selector("[data-course-video]");
    let Ok(Some(video)) = found else {
        return;
    };
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    video.scroll_into_view_with_scroll_into_view_options(&options);
}
