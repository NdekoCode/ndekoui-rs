use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SearchIcon;
use ndekoui_dioxus::motion::{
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

fn surface_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[SURFACE, OPEN_SURFACE]);
    }
    SURFACE.to_string()
}

/// Moves the focus to the element that just mounted.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

/// The closed search: a button that opens it, which takes the focus back
/// when Escape closed the field.
#[component]
fn ClosedSearch(
    presence: PresenceRow,
    should_restore_focus: Signal<bool>,
    on_open: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, FADE_VARIANTS);
    let mut should_restore_focus = should_restore_focus;
    let restore_focus = move |event: MountedEvent| {
        if !should_restore_focus() {
            return;
        }
        should_restore_focus.set(false);
        focus_mounted(event);
    };
    rsx! {
        div {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                aria_label: "Open search",
                onclick: move |_| on_open.call(()),
                onmounted: restore_focus,
                class: "text-muted-foreground focus-visible:ring-0 focus-visible:ring-offset-0",
                SearchIcon {}
            }
        }
    }
}

/// The open search: a field that takes the focus as it appears, closes on
/// Escape and closes when it loses the focus empty.
#[component]
fn OpenSearch(
    presence: PresenceRow,
    query: Signal<String>,
    is_open: Signal<bool>,
    should_restore_focus: Signal<bool>,
) -> Element {
    let presence = use_row_presence(presence, FADE_VARIANTS);
    let mut query = query;
    let mut is_open = is_open;
    let mut should_restore_focus = should_restore_focus;
    let close_on_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        should_restore_focus.set(true);
        query.set(String::new());
        is_open.set(false);
    };
    let close_when_empty = move |_: FocusEvent| {
        let is_empty = query.read().trim().is_empty();
        if is_empty {
            is_open.set(false);
        }
    };
    rsx! {
        div {
            class: "flex h-8 w-56 items-center gap-2 ps-2 pe-2.5",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            SearchIcon { class: "text-muted-foreground/80 size-4 shrink-0" }
            input {
                r#type: "search",
                value: "{query}",
                oninput: move |event| query.set(event.value()),
                onkeydown: close_on_escape,
                onblur: close_when_empty,
                onmounted: focus_mounted,
                placeholder: "Search…",
                aria_label: "Search",
                class: INPUT,
            }
        }
    }
}

/// A search button that widens into a search field, and back once the
/// field is left empty or Escape is pressed.
#[component]
pub fn ExpandableSearch() -> Element {
    let mut is_open = use_signal(|| false);
    let query = use_signal(String::new);
    let should_restore_focus = use_signal(|| false);
    let swap = use_swap(&is_open(), |open: &bool| *open);
    let swap_rows = swap.rows();
    let surface_class = surface_class_of(is_open());
    rsx! {
        AnimatedSize {
            axis: SizeAxis::Width,
            role: "search",
            class: surface_class,
            content_class: "relative flex p-0",
            for row in swap_rows {
                if row.key {
                    OpenSearch {
                        key: "{row.key}",
                        presence: row.presence,
                        query,
                        is_open,
                        should_restore_focus,
                    }
                } else {
                    ClosedSearch {
                        key: "{row.key}",
                        presence: row.presence,
                        should_restore_focus,
                        on_open: move |()| is_open.set(true),
                    }
                }
            }
        }
    }
}
