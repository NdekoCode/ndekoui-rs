use leptos::prelude::*;
use ndekoui_leptos::checkbox::{Checkbox, CheckboxIndicator};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{BadgeVariant, badge_variants};

const MARK: &str = concat!(
    "flex transition-[scale,opacity] duration-150 ease-(--ease-out-strong) ",
    "data-starting-style:scale-60 data-starting-style:opacity-0 ",
    "data-ending-style:scale-60 data-ending-style:opacity-0 data-ending-style:duration-100",
);

const UNCHECKED: &str = "data-unchecked:bg-foreground/[0.06] data-unchecked:text-muted-foreground cursor-pointer transition-colors select-none";

/// A filter badge that toggles: its check pops in and the badge widens to
/// make room.
#[component]
pub fn Badge11() -> impl IntoView {
    let badge_class = badge_variants(BadgeVariant::Default);
    let class = cn(&[&badge_class, UNCHECKED, FOCUS_RING]);
    view! {
        <Checkbox default_checked=true class=class>
            <AnimatedSize
                axis=SizeAxis::Width
                r#as=AnimatedSizeAs::Span
                content_class="flex items-center gap-1"
            >
                <CheckboxIndicator class=MARK>
                    <CheckIcon stroke_width=2.5 />
                </CheckboxIndicator>
                "Remote"
            </AnimatedSize>
        </Checkbox>
    }
}
