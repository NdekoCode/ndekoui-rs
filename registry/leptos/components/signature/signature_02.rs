use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad, Stroke};

use super::parts::ink::{CARD, ENTER, is_signed};

const HAND: &str = "hairline-ring ring-border hover:bg-foreground/[0.02] focus-visible:ring-ring/40 flex h-16 cursor-pointer items-center justify-center overflow-hidden rounded-lg px-4 text-3xl outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-[3px] aria-pressed:ring-2 aria-pressed:ring-primary";

struct Hand {
    name: &'static str,
    style: &'static str,
}

static HANDS: [Hand; 3] = [
    Hand {
        name: "Round",
        style: "font-family:'Snell Roundhand','Segoe Script','Brush Script MT',cursive",
    },
    Hand {
        name: "Quick",
        style: "font-family:'Bradley Hand','Segoe Print','Comic Sans MS',cursive;font-style:italic",
    },
    Hand {
        name: "Classic",
        style: "font-family:'Savoye LET','Palatino Linotype',Palatino,Georgia,serif;font-style:italic",
    },
];

fn way_segments() -> Vec<Segment> {
    vec![
        Segment::new("type", "Type it"),
        Segment::new("draw", "Draw it"),
    ]
}

fn shown_name_of(name: &str) -> String {
    let typed = name.trim();
    if typed.is_empty() {
        return "Your name".to_string();
    }
    typed.to_string()
}

#[component]
pub fn Signature02() -> impl IntoView {
    let way = RwSignal::new("type".to_string());
    let name = RwSignal::new("Saoirse Byrne".to_string());
    let hand = RwSignal::new(0_usize);
    let strokes = RwSignal::new(Vec::<Stroke>::new());
    let has_agreed = RwSignal::new(false);
    let is_adopted = RwSignal::new(false);
    let is_typed = move || way.with(|way| way == "type");
    let shown = Signal::derive(move || name.with(|name| shown_name_of(name)));
    let cannot_adopt = Signal::derive(move || {
        let is_ready = match is_typed() {
            true => name.with(|name| !name.trim().is_empty()),
            false => strokes.with(|strokes| is_signed(strokes)),
        };
        let can_adopt = is_ready && has_agreed.get();
        !can_adopt
    });
    let hand_view = move |(index, choice): (usize, &'static Hand)| {
        view! {
            <button
                type="button"
                aria-pressed=move || (hand.get() == index).to_string()
                aria-label=format!("{} handwriting", choice.name)
                class=HAND
                style=choice.style
                on:click=move |_| hand.set(index)
            >
                <span class="truncate leading-relaxed">{move || shown.get()}</span>
            </button>
        }
    };
    let drawing = move || {
        view! {
            <div class=cn(&[ENTER, "flex min-h-64 flex-col justify-center"])>
                <SignaturePad
                    strokes=strokes
                    on_strokes_change={move |next: Vec<Stroke>| strokes.set(next)}
                />
            </div>
        }
    };
    let form = move || {
        view! {
            <section
                aria-label="Make a signature"
                class=cn(&[CARD, "flex w-full min-w-0 max-w-md flex-col gap-4 p-5"])
            >
                <div class="flex items-center justify-between gap-3">
                    <h3 class="text-sm font-medium">"Make a signature"</h3>
                    <Segments
                        label="Way to sign"
                        value=way
                        segments=way_segments()
                        on_value_change=move |next: String| way.set(next)
                    />
                </div>
                <Show when=is_typed fallback=drawing>
                    <div class=cn(&[ENTER, "flex min-h-64 flex-col gap-3"])>
                        <Input
                            attr:aria-label="Full name"
                            attr:placeholder="Full name"
                            value=name
                            on_value_change=move |next: String| name.set(next)
                        />
                        <div
                            role="group"
                            aria-label="Handwriting"
                            class="flex flex-col gap-2"
                        >
                            {HANDS.iter().enumerate().map(hand_view).collect_view()}
                        </div>
                    </div>
                </Show>
                <label class="flex cursor-pointer items-start gap-2.5 text-xs text-pretty">
                    <Checkbox
                        class="mt-px"
                        checked=has_agreed
                        on_checked_change=move |next: bool| has_agreed.set(next)
                    />
                    "I agree that this signature stands for my handwritten one."
                </label>
                <Button
                    class="w-full"
                    disabled=cannot_adopt
                    on_click=move |_: ev::MouseEvent| is_adopted.set(true)
                >
                    "Adopt this signature"
                </Button>
            </section>
        }
    };
    let drawn_ink = move || view! { <SignatureInk strokes=strokes class="h-full w-auto" /> };
    view! {
        <Show when=move || is_adopted.get() fallback=form>
            <section
                aria-label="Adopted signature"
                class=cn(&[CARD, ENTER, "flex w-full min-w-0 max-w-md flex-col gap-4 p-5"])
            >
                <div role="status" class="flex items-center gap-2 text-sm font-medium">
                    <CheckIcon class="text-success-foreground size-4" />
                    "This is now your signature"
                </div>
                <div class="border-foreground/20 flex h-28 items-end justify-center overflow-hidden border-b pb-2">
                    <Show when=is_typed fallback=drawn_ink>
                        <span
                            class="truncate text-4xl leading-relaxed"
                            style=move || HANDS[hand.get()].style
                        >
                            {move || shown.get()}
                        </span>
                    </Show>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    class="self-end"
                    on_click=move |_: ev::MouseEvent| is_adopted.set(false)
                >
                    "Make another"
                </Button>
            </section>
        </Show>
    }
}
