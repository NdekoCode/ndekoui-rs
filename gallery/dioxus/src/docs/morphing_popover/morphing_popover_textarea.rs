//! A button that grows into a note, its label turning into the note's
//! placeholder.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowLeftIcon;
use ndekoui_dioxus::motion::{MorphOptions, Transition, use_morph};

use crate::components::core::morphing_popover::{
    MorphingPopover, MorphingPopoverContent, MorphingPopoverTrigger,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};

/// The trigger's label turns into the placeholder.
const LABEL: &str = "popover-label";

const TRANSITION: Transition = Transition::spring(0.3, 0.05);

fn placeholder_style_of(note: &str) -> &'static str {
    if note.is_empty() {
        return "opacity:1";
    }
    "opacity:0"
}

#[component]
pub fn MorphingPopoverTextarea() -> Element {
    let note = use_signal(String::new);
    let mut is_open = use_signal(|| false);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::default());

    rsx! {
        MorphingPopover {
            transition: TRANSITION,
            open: is_open(),
            on_open_change: move |open| is_open.set(open),
            MorphingPopoverTrigger { class: trigger_class, TriggerLabel {} }
            MorphingPopoverContent { class: "rounded-xl p-0", NoteForm { note, is_open } }
        }
    }
}

#[component]
fn TriggerLabel() -> Element {
    let label = use_morph(MorphOptions::source(LABEL));

    rsx! {
        span { "data-ndekoui-morph": label.mark(), onmounted: move |_| label.on_mounted(),
            "Add note"
        }
    }
}

#[component]
fn NoteForm(note: Signal<String>, is_open: Signal<bool>) -> Element {
    let placeholder = use_morph(MorphOptions::layer(LABEL));
    let take_focus = move |event: MountedEvent| async move {
        let _ = event.set_focus(true).await;
    };
    let close_menu = move |_: MouseEvent| {
        let mut note = note;
        let mut is_open = is_open;
        note.set(String::new());
        is_open.set(false);
    };

    let write_note = move |event: FormEvent| {
        let mut note = note;
        note.set(event.value());
    };

    rsx! {
        div { class: "h-[200px] w-[364px]",
            form { class: "flex h-full flex-col", onsubmit: move |event| event.prevent_default(),
                span {
                    "data-ndekoui-morph": placeholder.mark(),
                    onmounted: move |_| placeholder.on_mounted(),
                    aria_hidden: "true",
                    style: placeholder_style_of(&note.read()),
                    class: "text-muted-foreground absolute top-3 left-4 text-[13px] select-none",
                    "Add note"
                }
                textarea {
                    onmounted: take_focus,
                    aria_label: "Note",
                    class: "text-foreground h-full w-full resize-none rounded-md bg-transparent px-4 py-3 text-base outline-hidden md:text-[13px]",
                    oninput: write_note,
                }
                div { class: "flex justify-between py-3 pr-4 pl-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        onclick: close_menu,
                        aria_label: "Close popover",
                        ArrowLeftIcon {}
                    }
                    Button {
                        r#type: "submit",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        aria_label: "Save note",
                        onclick: close_menu,
                        "Save note"
                    }
                }
            }
        }
    }
}
