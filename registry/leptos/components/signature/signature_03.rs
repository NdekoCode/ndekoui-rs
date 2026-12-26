use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, FileTextIcon, SignatureIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad, Stroke};

use super::parts::ink::{CARD, ENTER, is_signed};

const SEND_MS: u64 = 1000;

const SIGN_HERE: &str = "border-primary/50 text-primary-ink hover:bg-primary/5 focus-visible:ring-ring/30 flex h-20 w-full cursor-pointer items-center justify-center gap-2 rounded-md border border-dashed text-[13px] font-medium outline-none transition-[background-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100 [&_svg]:size-4";

const SIGNED: &str = "border-foreground/30 hover:bg-foreground/[0.03] focus-visible:ring-ring/30 flex h-20 w-full cursor-pointer items-center justify-center rounded-md border-b p-1 outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none";

const CLAUSES: [(&str, &str); 3] = [
    (
        "The room",
        "Harbour Hall lends its ground floor to the workshop from 9:00 to 17:00 on Saturday 20 February.",
    ),
    (
        "The deposit",
        "A deposit of 120 is paid with the booking and returned within ten days, less any repair.",
    ),
    (
        "Leaving the room",
        "Tables go back to the store room. The last person out closes the shutters and returns the key.",
    ),
];

fn labels() -> MorphLabels {
    MorphLabels::new("Finish and send", "Sending", "Sent")
}

fn badge_of(is_signed: bool, state: MorphState) -> (BadgeVariant, &'static str) {
    if state == MorphState::Done {
        return (BadgeVariant::Success, "Signed by both");
    }
    if is_signed {
        return (BadgeVariant::Info, "Ready to send");
    }
    (BadgeVariant::Warning, "Waiting for you")
}

#[component]
pub fn Signature03() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let draft = RwSignal::new(Vec::<Stroke>::new());
    let signature = RwSignal::new(Vec::<Stroke>::new());
    let state = RwSignal::new(MorphState::Idle);
    let has_signature = move || signature.with(|signature| !signature.is_empty());
    let cannot_send = Signal::derive(move || !has_signature());
    let cannot_place = Signal::derive(move || !draft.with(|draft| is_signed(draft)));
    let badge = move || badge_of(has_signature(), state.get());
    let badge_variant = Signal::derive(move || badge().0);

    Effect::new(move |_| {
        if state.get() != MorphState::Busy {
            return;
        }
        let timer = start_timeout(move || state.set(MorphState::Done), SEND_MS);
        on_cleanup(move || timer.clear());
    });

    let open = move |_| {
        draft.set(signature.get_untracked());
        is_open.set(true);
    };
    let place = move |_: ev::MouseEvent| {
        signature.set(draft.get_untracked());
        is_open.set(false);
    };
    let restart = move |_: ev::MouseEvent| {
        signature.set(Vec::new());
        state.set(MorphState::Idle);
    };
    let send = move |_: ev::MouseEvent| {
        if state.get_untracked() == MorphState::Idle {
            state.set(MorphState::Busy);
        }
    };
    let clause_view = |(index, (title, text)): (usize, (&'static str, &'static str))| {
        view! {
            <div class="flex gap-3 text-[13px] leading-6">
                <span class="text-muted-foreground w-4 tabular-nums">{index + 1} "."</span>
                <p>
                    <span class="font-medium">{title} ". "</span>
                    {text}
                </p>
            </div>
        }
    };
    let clauses = CLAUSES
        .into_iter()
        .enumerate()
        .map(clause_view)
        .collect_view();
    let empty_place = move || {
        view! {
            <button type="button" class=SIGN_HERE on:click=open>
                <SignatureIcon />
                "Sign here"
            </button>
        }
    };
    let sending = move || {
        view! {
            <p class="text-muted-foreground text-xs">"Fictional agreement"</p>
            <MorphButton
                state=state
                labels=Signal::stored(labels())
                disabled=cannot_send
                on_click=send
            />
        }
    };
    view! {
        <section aria-label="Room agreement" class=cn(&[CARD, "w-full min-w-0 max-w-lg p-1.5"])>
            <header class="flex items-center gap-2.5 px-3 pt-2 pb-3">
                <FileTextIcon class="text-muted-foreground size-4" />
                <h3 class="min-w-0 flex-1 text-sm font-medium text-pretty">
                    "Room agreement, Harbour Hall"
                </h3>
                <Badge variant=badge_variant>{move || badge().1}</Badge>
            </header>
            <div class="bg-background hairline-ring ring-border flex flex-col gap-4 rounded-lg px-6 py-7">
                {clauses}
                <div class="grid gap-6 pt-4 sm:grid-cols-2">
                    <div class="flex flex-col gap-1.5">
                        <div class="border-foreground/30 flex h-20 items-end border-b pb-2">
                            <span
                                class="truncate text-2xl leading-relaxed"
                                style="font-family:'Snell Roundhand','Segoe Script',cursive"
                            >
                                "Oskar Lindqvist"
                            </span>
                        </div>
                        <span class="text-muted-foreground text-xs">
                            "Oskar Lindqvist, for the hall"
                        </span>
                    </div>
                    <div class="flex flex-col gap-1.5">
                        <Show when=has_signature fallback=empty_place>
                            <button
                                type="button"
                                class=SIGNED
                                aria-label="Change your signature"
                                disabled=move || state.get() != MorphState::Idle
                                on:click=open
                            >
                                <SignatureInk strokes=signature class="h-full w-auto" />
                            </button>
                        </Show>
                        <span class="text-muted-foreground text-xs">
                            "Tomasa Reyes, for the workshop"
                        </span>
                    </div>
                </div>
            </div>
            <footer class="flex min-h-14 flex-wrap items-center justify-between gap-2 px-3 pt-3 pb-1.5">
                <Show when=move || state.get() == MorphState::Done fallback=sending>
                    <p
                        role="status"
                        class=cn(&[ENTER, "flex items-center gap-1.5 text-[13px]"])
                    >
                        <CheckIcon class="text-success-foreground size-4" />
                        "Both sides have a copy."
                    </p>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=restart>
                        "Start again"
                    </Button>
                </Show>
            </footer>
        </section>
        <Dialog open=is_open on_open_change=move |next: bool| is_open.set(next)>
            <DialogContent class="sm:max-w-md">
                <DialogHeader>
                    <DialogTitle>"Sign as Tomasa Reyes"</DialogTitle>
                    <DialogDescription>
                        "Use a finger, a pen or the mouse. You can change it until you send."
                    </DialogDescription>
                </DialogHeader>
                <SignaturePad
                    strokes=draft
                    on_strokes_change={move |next: Vec<Stroke>| draft.set(next)}
                />
                <DialogFooter>
                    <Button
                        variant=ButtonVariant::Outline
                        on_click=move |_: ev::MouseEvent| is_open.set(false)
                    >
                        "Cancel"
                    </Button>
                    <Button disabled=cannot_place on_click=place>
                        "Place signature"
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
