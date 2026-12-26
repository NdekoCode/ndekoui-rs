use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowDownIcon, CheckIcon, PencilIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::Progress;
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad, Stroke};

use super::parts::field::focus_on;
use super::parts::ink::{CARD, ENTER, is_signed, sample_initials};

const PLACE: &str = "focus-visible:ring-ring/50 flex h-11 w-20 shrink-0 cursor-pointer items-center justify-center rounded-md border text-xs outline-none transition-[background-color,border-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:active:scale-100";

const PLACE_EMPTY: &str =
    "border-dashed border-primary/50 text-primary-ink hover:bg-primary/5 font-medium";

const PLACE_DONE: &str = "border-transparent bg-foreground/[0.04] hover:bg-foreground/[0.07]";

const PLACE_COUNT: usize = 4;

static PLACES: [(&str, &str); PLACE_COUNT] = [
    (
        "Opening hours",
        "The studio is open to members from 8:00 to 22:00, every day except the first Monday of the month.",
    ),
    (
        "Kiln",
        "Only people who followed the kiln session may start it. Write the temperature in the book.",
    ),
    (
        "Materials",
        "Clay and glazes are counted by weight and paid at the end of the month.",
    ),
    (
        "Leaving",
        "A month of notice is enough. Shelves are emptied within two weeks.",
    ),
];

type Placed = [bool; PLACE_COUNT];

fn placed_count_of(placed: &Placed) -> usize {
    placed.iter().filter(|is_placed| **is_placed).count()
}

fn next_open_of(placed: &Placed) -> Option<usize> {
    placed.iter().position(|is_placed| !is_placed)
}

fn place_class_of(is_placed: bool) -> String {
    match is_placed {
        true => cn(&[PLACE, PLACE_DONE]),
        false => cn(&[PLACE, PLACE_EMPTY]),
    }
}

fn place_label_of(is_placed: bool, title: &str) -> String {
    match is_placed {
        true => format!("Remove your initials from {title}"),
        false => format!("Initial {title}"),
    }
}

fn place_id_of(prefix: &str, index: usize) -> String {
    format!("{prefix}-place-{index}")
}

#[component]
pub fn Signature04() -> impl IntoView {
    let prefix = StoredValue::new(use_id());
    let initials = RwSignal::new(sample_initials());
    let is_editing = RwSignal::new(false);
    let placed: RwSignal<Placed> = RwSignal::new([true, false, false, false]);
    let is_done = RwSignal::new(false);
    let count = Memo::new(move |_| placed.with(placed_count_of));
    let share = Signal::derive(move || count.get() as f64);
    let lacks_initials = Signal::derive(move || !initials.with(|initials| is_signed(initials)));
    let toggle = move |index: usize| {
        let mut next = placed.get_untracked();
        next[index] = !next[index];
        placed.set(next);
        let following = next_open_of(&next).filter(|_| next[index]);
        if let Some(following) = following {
            focus_on(&place_id_of(&prefix.get_value(), following));
        }
    };
    let go_next = move |_: ev::MouseEvent| {
        let open = placed.with_untracked(next_open_of);
        if let Some(index) = open {
            focus_on(&place_id_of(&prefix.get_value(), index));
        }
    };
    let restart = move |_: ev::MouseEvent| {
        placed.set([false; PLACE_COUNT]);
        is_done.set(false);
    };
    let place_view = move |(index, (title, text)): (usize, (&'static str, &'static str))| {
        let is_placed = Memo::new(move |_| placed.with(|placed| placed[index]));
        view! {
            <li class="flex items-center gap-4 py-3">
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="text-[13px] font-medium">{title}</span>
                    <span class="text-muted-foreground text-xs leading-5">{text}</span>
                </div>
                <button
                    id=place_id_of(&prefix.get_value(), index)
                    type="button"
                    class=move || place_class_of(is_placed.get())
                    aria-label=move || place_label_of(is_placed.get(), title)
                    aria-pressed=move || is_placed.get().to_string()
                    disabled=move || is_done.get() || lacks_initials.get()
                    on:click=move |_| toggle(index)
                >
                    <Show when=move || is_placed.get() fallback=|| "Initial">
                        <span class=cn(&["flex h-full items-center justify-center", ENTER])>
                            <SignatureInk strokes=initials weight=2.5 class="h-full w-auto" />
                        </span>
                    </Show>
                </button>
            </li>
        }
    };
    let places = PLACES
        .iter()
        .copied()
        .enumerate()
        .map(place_view)
        .collect_view();
    let action = move || {
        if is_done.get() {
            return view! {
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=restart>
                    <CheckIcon class="text-success-foreground" />
                    "Done, start again"
                </Button>
            }
            .into_any();
        }
        if count.get() == PLACE_COUNT {
            return view! {
                <Button
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| is_done.set(true)
                >
                    "Finish"
                </Button>
            }
            .into_any();
        }
        view! {
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=go_next>
                <ArrowDownIcon />
                "Next place"
            </Button>
        }
        .into_any()
    };
    view! {
        <section
            aria-label="Initials on every part"
            class=cn(&[CARD, "flex w-full max-w-lg flex-col gap-4 p-4"])
        >
            <div class="flex items-center gap-3">
                <div class="bg-foreground/[0.03] flex h-14 w-28 shrink-0 items-center justify-center rounded-lg p-1">
                    <SignatureInk strokes=initials weight=2.5 class="h-full w-auto" />
                </div>
                <div class="flex min-w-0 flex-1 flex-col">
                    <h3 class="truncate text-sm font-medium">"Studio rules"</h3>
                    <p class="text-muted-foreground text-xs">
                        "Press each box to place your initials."
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=is_done
                    attr:aria-expanded=move || is_editing.get().to_string()
                    on_click=move |_: ev::MouseEvent| is_editing.update(|open| *open = !*open)
                >
                    <PencilIcon />
                    "Change"
                </Button>
            </div>
            <Show when=move || is_editing.get()>
                <div class=cn(&[ENTER, "flex flex-col gap-2"])>
                    <SignaturePad
                        label="Initials"
                        hint="Draw your initials"
                        weight=2.5
                        strokes=initials
                        on_strokes_change={move |next: Vec<Stroke>| initials.set(next)}
                    />
                    <Button
                        size=ButtonSize::Sm
                        class="self-end"
                        disabled=lacks_initials
                        on_click=move |_: ev::MouseEvent| is_editing.set(false)
                    >
                        "Use these initials"
                    </Button>
                </div>
            </Show>
            <ol class="divide-foreground/8 flex flex-col divide-y">{places}</ol>
            <div class="flex items-center gap-3">
                <Progress
                    class="flex-1"
                    value=share
                    max=PLACE_COUNT as f64
                    attr:aria-label="Places initialled"
                />
                <span role="status" class="text-muted-foreground text-xs tabular-nums">
                    {move || count.get()} " of " {PLACE_COUNT}
                </span>
                {action}
            </div>
        </section>
    }
}
