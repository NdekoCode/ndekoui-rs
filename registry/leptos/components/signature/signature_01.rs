use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, DownloadIcon, PencilIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad, Stroke, signature_svg};

use super::parts::ink::{CARD, ENTER, is_signed};

const FILE_INK: &str = "#111827";

fn weight_of(id: &str) -> f64 {
    match id {
        "fine" => 5.0,
        "bold" => 13.0,
        _ => 8.0,
    }
}

fn weight_segments() -> Vec<Segment> {
    vec![
        Segment::new("fine", "Fine"),
        Segment::new("medium", "Medium"),
        Segment::new("bold", "Bold"),
    ]
}

fn file_address_of(strokes: &[Stroke]) -> String {
    let svg = signature_svg(strokes, FILE_INK);
    let encoded = svg
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace('"', "'");
    format!("data:image/svg+xml;charset=utf-8,{encoded}")
}

fn problem_of(strokes: &[Stroke]) -> &'static str {
    match strokes.is_empty() {
        true => "Draw your signature first",
        false => "This is only a dot. Draw your full signature",
    }
}

#[component]
pub fn Signature01() -> impl IntoView {
    let strokes = RwSignal::new(Vec::<Stroke>::new());
    let weight = RwSignal::new("medium".to_string());
    let is_saved = RwSignal::new(false);
    let problem = RwSignal::new("");
    let is_wrong = Signal::derive(move || !problem.get().is_empty());
    let address = Signal::derive(move || strokes.with(|strokes| file_address_of(strokes)));
    let save = move |_: ev::MouseEvent| {
        if strokes.with_untracked(|strokes| is_signed(strokes)) {
            is_saved.set(true);
            return;
        }
        let found = strokes.with_untracked(|strokes| problem_of(strokes));
        problem.set(found);
    };
    let change = move |next: Vec<Stroke>| {
        strokes.set(next);
        problem.set("");
    };
    let pad = move || {
        let pen = weight.with(|weight| weight_of(weight));
        view! {
            <SignaturePad
                strokes=strokes
                weight=pen
                invalid=is_wrong
                on_strokes_change=change
            />
        }
    };
    let drawing = move || {
        view! {
            <div class=cn(&[ENTER, "flex flex-col gap-4"])>
                <div class="flex items-center justify-between gap-3">
                    <h3 class="text-sm font-medium">"Your signature"</h3>
                    <Segments
                        label="Pen"
                        value=weight
                        segments=weight_segments()
                        on_value_change=move |next: String| weight.set(next)
                    />
                </div>
                {pad}
                <div class="flex items-center justify-between gap-3">
                    <p role="alert" class="text-destructive-ink text-xs">
                        {move || problem.get()}
                    </p>
                    <Button on_click=save>"Save signature"</Button>
                </div>
            </div>
        }
    };
    let saved_pen = move || weight.with_untracked(|weight| weight_of(weight));
    view! {
        <section
            aria-label="Your signature"
            class=cn(&[CARD, "flex w-full max-w-md flex-col gap-4 p-4"])
        >
            <Show when=move || is_saved.get() fallback=drawing>
                <div class=cn(&[ENTER, "flex flex-col gap-4"])>
                    <div role="status" class="flex items-center gap-2 text-sm font-medium">
                        <span class="bg-success/10 text-success-foreground flex size-5 items-center justify-center rounded-full">
                            <CheckIcon class="size-3" />
                        </span>
                        "Signature saved"
                    </div>
                    <div class="bg-foreground/[0.03] rounded-lg p-4">
                        <SignatureInk strokes=strokes weight=saved_pen() />
                    </div>
                    <div class="flex flex-wrap justify-end gap-2">
                        <Button
                            variant=ButtonVariant::Ghost
                            on_click=move |_: ev::MouseEvent| is_saved.set(false)
                        >
                            <PencilIcon />
                            "Change it"
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            href=address
                            attr:download="signature.svg"
                        >
                            <DownloadIcon />
                            "Download SVG"
                        </Button>
                    </div>
                </div>
            </Show>
        </section>
    }
}
