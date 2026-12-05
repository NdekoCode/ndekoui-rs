use leptos::prelude::*;
use ndekoui_leptos::icons::{AlignCenterIcon, AlignJustifyIcon, AlignLeftIcon, AlignRightIcon};

use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const ITEM: &str = concat!(
    "rounded-none first:rounded-s-md last:rounded-e-md focus-visible:z-10 ",
    "bg-primary/80 text-primary-foreground hover:bg-primary hover:text-primary-foreground ",
    "data-pressed:bg-primary data-pressed:text-primary-foreground",
);

/// Four joined primary toggles where one alignment stays selected.
#[component]
pub fn Button32() -> impl IntoView {
    let alignment = RwSignal::new(vec!["center".to_string()]);
    let value = Signal::derive(move || alignment.get());
    let select_alignment = move |next_alignment: Vec<String>| {
        let has_selection = !next_alignment.is_empty();
        if has_selection {
            alignment.set(next_alignment);
        }
    };
    view! {
        <ToggleGroup
            value=value
            on_value_change=select_alignment
            attr:aria-label="Text alignment"
            class="hairline-divide-x divide-background gap-0"
        >
            <ToggleGroupItem value="left" attr:aria-label="Align left" class=ITEM>
                <AlignLeftIcon />
            </ToggleGroupItem>
            <ToggleGroupItem value="center" attr:aria-label="Align center" class=ITEM>
                <AlignCenterIcon />
            </ToggleGroupItem>
            <ToggleGroupItem value="right" attr:aria-label="Align right" class=ITEM>
                <AlignRightIcon />
            </ToggleGroupItem>
            <ToggleGroupItem value="justify" attr:aria-label="Align justify" class=ITEM>
                <AlignJustifyIcon />
            </ToggleGroupItem>
        </ToggleGroup>
    }
}
