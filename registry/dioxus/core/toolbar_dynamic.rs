use dioxus::prelude::*;
use ndekoui_dioxus::dismiss::{DismissOptions, use_dismiss};
use ndekoui_dioxus::icons::{ArrowLeftIcon, SearchIcon, UserIcon};
use ndekoui_dioxus::motion::Transition;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

const TRANSITION: Transition = Transition::spring(0.2, 0.1);

const OPEN_WIDTH: &str = "300px";

const CLOSED_WIDTH: &str = "98px";

const BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring relative flex h-9 w-9 shrink-0 scale-100 appearance-none items-center justify-center rounded-lg transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) select-none focus-visible:ring-2 focus-visible:outline-hidden active:scale-[0.97] disabled:pointer-events-none disabled:opacity-50";

const FIELD: &str = "hairline-ring ring-border text-foreground placeholder:text-muted-foreground focus-visible:ring-ring/25 h-9 w-full rounded-lg bg-transparent p-2 text-base focus:outline-hidden focus-visible:ring-[3px] md:text-[13px]";

fn toolbar_width_of(is_open: bool) -> &'static str {
    if is_open {
        return OPEN_WIDTH;
    }
    CLOSED_WIDTH
}

/// The toolbar's width, and how it gets there once the page has it.
fn toolbar_style_of(is_open: bool, moves: bool) -> String {
    let width = toolbar_width_of(is_open);
    if !moves {
        return format!("width:{width}");
    }
    let timing = TRANSITION.css_timing();
    let transition = timing.transition("width");
    format!("width:{width};transition:{transition}")
}

/// A toolbar that widens into a search field, and closes on its back button
/// or on a press outside.
#[component]
pub fn ToolbarDynamic() -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_mounted = use_signal(|| false);
    let container_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    // The script that listens for presses finds the toolbar by its id, which
    // comes once the page has it.
    let popup_id = is_mounted().then_some(container_id);
    use_dismiss(DismissOptions {
        open: is_open(),
        popup_id: popup_id.clone(),
        escape_key: false,
        on_dismiss: Some(use_callback(move |_| is_open.set(false))),
        ..DismissOptions::new()
    });
    let can_move = !should_reduce_motion();
    let moves = is_mounted() && can_move;
    let style = toolbar_style_of(is_open(), moves);

    rsx! {
        div {
            id: popup_id,
            class: "absolute bottom-8",
            onmounted: move |_| is_mounted.set(true),
            div { class: "bg-card hairline-ring ring-border h-full w-full rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div { style,
                    div { class: "overflow-hidden p-2",
                        if is_open() {
                            div { class: "flex space-x-2",
                                ToolButton {
                                    onclick: move |_| is_open.set(false),
                                    label: "Back",
                                    ArrowLeftIcon { class: "size-5" }
                                }
                                SearchField {}
                            }
                        } else {
                            div { class: "flex space-x-2",
                                ToolButton { disabled: true, label: "User profile",
                                    UserIcon { class: "size-5" }
                                }
                                ToolButton {
                                    onclick: move |_| is_open.set(true),
                                    label: "Search notes",
                                    SearchIcon { class: "size-5" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One of the toolbar's buttons.
#[component]
fn ToolButton(
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] disabled: bool,
    label: &'static str,
    children: Element,
) -> Element {
    let click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event);
        }
    };

    rsx! {
        button {
            class: BUTTON,
            r#type: "button",
            onclick: click,
            disabled,
            aria_label: label,
            {children}
        }
    }
}

/// The search field, which takes the focus as it comes into the page.
#[component]
fn SearchField() -> Element {
    let take_focus = move |event: MountedEvent| async move {
        let _ = event.set_focus(true).await;
    };

    rsx! {
        div { class: "relative w-full",
            input {
                class: FIELD,
                onmounted: take_focus,
                aria_label: "Search notes",
                placeholder: "Search notes",
            }
            div { class: "absolute top-0 right-1 flex h-full items-center justify-center" }
        }
    }
}
