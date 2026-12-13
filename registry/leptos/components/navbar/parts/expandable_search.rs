use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SearchIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

const SURFACE: &str = "m-0 rounded-md transition-[box-shadow,background-color] duration-150 ease-(--ease-out-strong) has-focus-visible:ring-2 has-focus-visible:ring-ring has-focus-visible:ring-offset-2 has-focus-visible:ring-offset-background";

const OPEN_SURFACE: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] dark:ring-foreground/15 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25 has-focus-visible:ring-offset-0";

const INPUT: &str = "h-full min-w-0 flex-1 bg-transparent text-base text-foreground outline-none placeholder:text-muted-foreground/75 md:text-[13px] [&::-webkit-search-cancel-button]:appearance-none";

/// The search region, which holds the button while the search is closed.
const REGION: &str = "[role=search]";

fn surface_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[SURFACE, OPEN_SURFACE]);
    }
    SURFACE.to_string()
}

/// The search region around the element an event happened on.
fn region_of(event: &ev::KeyboardEvent) -> Option<Element> {
    let target = event.target()?;
    let element = target.dyn_into::<Element>().ok()?;
    element.closest(REGION).ok()?
}

/// Gives the focus back to the button of `region`, drawn again once the
/// search closes.
fn focus_open_button(region: &Element) {
    let Ok(Some(button)) = region.query_selector("button") else {
        return;
    };
    let Ok(button) = button.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = button.focus();
}

/// The closed search: a button that opens it.
#[component]
fn ClosedSearch(presence: PresenceRow, on_open: Callback<()>) -> impl IntoView {
    let presence = use_row_presence(presence, FADE_VARIANTS);
    let open = move |_: ev::MouseEvent| on_open.run(());
    view! {
        <div class="flex" style=move || presence.style() node_ref=presence.node()>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="Open search"
                on_click=open
                class="text-muted-foreground focus-visible:ring-0 focus-visible:ring-offset-0"
            >
                <SearchIcon />
            </Button>
        </div>
    }
}

/// The open search: a field that takes the focus as it appears, closes on
/// Escape and closes when it loses the focus empty.
#[component]
fn OpenSearch(
    presence: PresenceRow,
    query: RwSignal<String>,
    is_open: RwSignal<bool>,
) -> impl IntoView {
    let presence = use_row_presence(presence, FADE_VARIANTS);
    let input_ref = NodeRef::<html::Input>::new();
    Effect::new(move |_| {
        if let Some(input) = input_ref.get() {
            let _ = input.focus();
        }
    });
    let update_query = move |event: ev::Event| query.set(event_target_value(&event));
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        let region = region_of(&event);
        query.set(String::new());
        is_open.set(false);
        if let Some(region) = region {
            request_animation_frame(move || focus_open_button(&region));
        }
    };
    let close_when_empty = move |_: ev::FocusEvent| {
        let is_empty = query.with_untracked(|text| text.trim().is_empty());
        if is_empty {
            is_open.set(false);
        }
    };
    view! {
        <div
            class="flex h-8 w-56 items-center gap-2 ps-2 pe-2.5"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <SearchIcon class="text-muted-foreground/80 size-4 shrink-0" />
            <input
                node_ref=input_ref
                type="search"
                prop:value=move || query.get()
                on:input=update_query
                on:keydown=close_on_escape
                on:blur=close_when_empty
                placeholder="Search…"
                aria-label="Search"
                class=INPUT
            />
        </div>
    }
}

/// The row of the swap: the open field or the closed button.
fn search_row_of(
    is_open_row: bool,
    presence: PresenceRow,
    query: RwSignal<String>,
    is_open: RwSignal<bool>,
    open_search: Callback<()>,
) -> AnyView {
    if is_open_row {
        return view! { <OpenSearch presence=presence query=query is_open=is_open /> }.into_any();
    }
    view! { <ClosedSearch presence=presence on_open=open_search /> }.into_any()
}

/// A search button that widens into a search field, and back once the
/// field is left empty or Escape is pressed.
#[component]
pub fn ExpandableSearch() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let swap = use_swap(is_open, |open: &bool| *open);
    let open_search = Callback::new(move |()| is_open.set(true));
    let surface_class = Signal::derive(move || surface_class_of(is_open.get()));
    view! {
        <AnimatedSize
            axis=SizeAxis::Width
            role="search"
            class=surface_class
            content_class="relative flex p-0"
        >
            <For each=move || swap.rows() key=|row| row.key let:row>
                {search_row_of(row.key, row.presence, query, is_open, open_search)}
            </For>
        </AnimatedSize>
    }
}
