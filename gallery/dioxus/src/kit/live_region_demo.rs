use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

const ANNOUNCEMENTS: [&str; 3] = [
    "Approved: send the credit request",
    "The run finished in 9.4s",
    "Two requests wait for you",
];

fn next_index_of(current: Option<usize>) -> usize {
    let Some(current) = current else {
        return 0;
    };
    let next = current + 1;
    next % ANNOUNCEMENTS.len()
}

fn message_of(index: Option<usize>) -> String {
    let Some(index) = index else {
        return String::new();
    };
    ANNOUNCEMENTS[index].to_string()
}

#[component]
pub fn LiveRegionDemo() -> Element {
    let mut index = use_signal(|| None::<usize>);
    let current = index();
    let message = message_of(current);
    let has_message = current.is_some();
    let announce = move |_| {
        let next = next_index_of(index());
        index.set(Some(next));
    };

    rsx! {
        div { class: "flex flex-col items-start gap-2 text-[13px]",
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: announce,
                "Announce a change"
            }
            if has_message {
                p { class: "text-muted-foreground", "Screen readers hear: {message}" }
            }
            LiveRegion { message: message.clone() }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        LiveRegionDemo {}
    }
}
