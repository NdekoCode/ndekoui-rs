use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftIcon, ArrowRightIcon};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;

use super::pages::{PAGES, PageId, page_of};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PREVIOUS: &str =
    "group hover:bg-foreground/[0.02] flex flex-col gap-1 p-4 transition-colors duration-100";

const NEXT: &str = "group hover:bg-foreground/[0.02] flex flex-col gap-1 p-4 transition-colors duration-100 @lg:col-start-2 @lg:items-end @lg:text-end";

/// The page `offset` places away from `page_id` in the order of the docs, if there is one.
fn neighbour_of(page_id: PageId, offset: isize) -> Option<PageId> {
    let index = PAGES.iter().position(|page| page.id == page_id)?;
    let neighbour = index.checked_add_signed(offset)?;
    let page = PAGES.get(neighbour)?;
    Some(page.id)
}

fn class_of(
    pressed: Signal<Option<&'static str>>,
    control: &'static str,
    look: &'static str,
) -> Signal<String> {
    Signal::derive(move || {
        let is_pressed = pressed.get() == Some(control);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[CARD, look, FOCUS_RING, pressed_look])
    })
}

fn previous_of(
    page_id: PageId,
    pressed: Signal<Option<&'static str>>,
    on_open: Callback<PageId>,
) -> impl IntoView {
    let href = format!("#{}", page_id.id());
    let class = class_of(pressed, "previous-page", PREVIOUS);
    let title = page_of(page_id).title;
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open.run(page_id);
    };
    view! {
        <a href=href on:click=open class=class>
            <span class="text-muted-foreground flex items-center gap-1 text-xs">
                <ArrowLeftIcon class="size-3.5 transition-transform duration-100 group-hover:-translate-x-0.5" />
                "Previous"
            </span>
            <span class="text-sm font-medium">{title}</span>
        </a>
    }
}

fn next_of(
    page_id: PageId,
    pressed: Signal<Option<&'static str>>,
    on_open: Callback<PageId>,
) -> impl IntoView {
    let href = format!("#{}", page_id.id());
    let class = class_of(pressed, "next-page", NEXT);
    let title = page_of(page_id).title;
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open.run(page_id);
    };
    view! {
        <a href=href on:click=open class=class>
            <span class="text-muted-foreground flex items-center gap-1 text-xs">
                "Next"
                <ArrowRightIcon class="size-3.5 transition-transform duration-100 group-hover:translate-x-0.5" />
            </span>
            <span class="text-sm font-medium">{title}</span>
        </a>
    }
}

/// The pages before and after this one in the order of the docs.
#[component]
pub fn PageFooter(
    page_id: PageId,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_open: Callback<PageId>,
) -> impl IntoView {
    let previous_id = neighbour_of(page_id, -1);
    let next_id = neighbour_of(page_id, 1);
    let previous = previous_id.map(|id| previous_of(id, pressed, on_open));
    let next = next_id.map(|id| next_of(id, pressed, on_open));
    view! {
        <nav aria-label="Previous and next pages" class="grid gap-3 @lg:grid-cols-2">
            {previous}
            {next}
        </nav>
    }
}
