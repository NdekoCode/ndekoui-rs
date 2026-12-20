//! A button that grows into a note, its label turning into the note's
//! placeholder.

use leptos::ev;
use leptos::html::Textarea;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowLeftIcon;
use ndekoui_leptos::motion::{MorphOptions, Transition, use_morph};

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
pub fn MorphingPopoverTextarea() -> impl IntoView {
    let note = RwSignal::new(String::new());
    let is_open = RwSignal::new(false);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::default());

    view! {
        <MorphingPopover
            transition=Signal::stored(TRANSITION)
            open=is_open
            on_open_change=move |open| is_open.set(open)
        >
            <MorphingPopoverTrigger class=trigger_class>
                <TriggerLabel />
            </MorphingPopoverTrigger>
            <MorphingPopoverContent class="rounded-xl p-0">
                <NoteForm note=note is_open=is_open />
            </MorphingPopoverContent>
        </MorphingPopover>
    }
}

#[component]
fn TriggerLabel() -> impl IntoView {
    let label = use_morph(MorphOptions::source(LABEL));

    view! { <span node_ref=label>"Add note"</span> }
}

#[component]
fn NoteForm(note: RwSignal<String>, is_open: RwSignal<bool>) -> impl IntoView {
    let placeholder = use_morph(MorphOptions::layer(LABEL));
    let field = NodeRef::<Textarea>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if let Some(field) = field.get() {
            let _ = field.focus();
        }
    });
    let close_menu = move |_: ev::MouseEvent| {
        note.set(String::new());
        is_open.set(false);
    };

    view! {
        <div class="h-[200px] w-[364px]">
            <form class="flex h-full flex-col" on:submit=move |event| event.prevent_default()>
                <span
                    node_ref=placeholder
                    aria-hidden="true"
                    style=move || note.with(|note| placeholder_style_of(note))
                    class="text-muted-foreground absolute top-3 left-4 text-[13px] select-none"
                >
                    "Add note"
                </span>
                <textarea
                    node_ref=field
                    aria-label="Note"
                    class="text-foreground h-full w-full resize-none rounded-md bg-transparent px-4 py-3 text-base outline-hidden md:text-[13px]"
                    on:input=move |event| note.set(event_target_value(&event))
                ></textarea>
                <div class="flex justify-between py-3 pr-4 pl-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        on_click=close_menu
                        attr:aria-label="Close popover"
                    >
                        <ArrowLeftIcon />
                    </Button>
                    <Button
                        r#type="submit"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        attr:aria-label="Save note"
                        on_click=close_menu
                    >
                        "Save note"
                    </Button>
                </div>
            </form>
        </div>
    }
}
