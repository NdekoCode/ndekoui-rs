use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::rating::{Rating, RatingSize, rating_text_of};
use crate::components::ui::textarea::Textarea;

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-md rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PARTS: [&str; 4] = ["Comfort", "Cleanliness", "Welcome", "Location"];

fn average_of(scores: &[f64]) -> f64 {
    let given: Vec<f64> = scores
        .iter()
        .copied()
        .filter(|score| *score > 0.0)
        .collect();
    if given.is_empty() {
        return 0.0;
    }
    let total: f64 = given.iter().sum();
    total / given.len() as f64
}

fn left_text_of(scores: &[f64]) -> String {
    let left = scores.iter().filter(|score| **score == 0.0).count();
    match left {
        0 => "Ready to send.".to_string(),
        1 => "1 part left to rate.".to_string(),
        _ => format!("{left} parts left to rate."),
    }
}

fn is_complete(scores: &[f64]) -> bool {
    scores.iter().all(|score| *score > 0.0)
}

fn average_text_of(average: f64) -> String {
    if average == 0.0 {
        return "No score yet".to_string();
    }
    format!("{average:.1} on average")
}

#[component]
pub fn Rating01() -> impl IntoView {
    let scores = RwSignal::new(vec![0.0; PARTS.len()]);
    let comment = RwSignal::new(String::new());
    let is_sent = RwSignal::new(false);
    let average = Memo::new(move |_| scores.with(|scores| average_of(scores)));
    let is_blocked = Signal::derive(move || !scores.with(|scores| is_complete(scores)));
    let left_text = move || scores.with(|scores| left_text_of(scores));
    let rows = move || {
        let rows = PARTS.into_iter().enumerate().map(move |(index, part)| {
            let score = move || scores.with(|scores| scores[index]);
            let held = MaybeProp::derive(move || Some(score()));
            view! {
                <li class="flex h-9 items-center justify-between gap-3">
                    <span class="text-[13px]">{part}</span>
                    <div class="flex items-center gap-2">
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {move || rating_text_of(score(), 5)}
                        </span>
                        <Rating
                            label=part
                            size=RatingSize::Default
                            value=held
                            on_value_change=move |next: f64| {
                                scores.update(|scores| scores[index] = next)
                            }
                        />
                    </div>
                </li>
            }
        });
        rows.collect_view()
    };
    let form = move || {
        view! {
            <div class="flex flex-col gap-4">
                <ul class="flex flex-col gap-1">{rows()}</ul>
                <Textarea
                    class="min-h-20"
                    value=comment
                    on_value_change=move |next: String| comment.set(next)
                    attr:aria-label="Comment for the host"
                    attr:placeholder="Anything the host should know"
                />
                <div class="flex items-center justify-between gap-3">
                    <p class="text-muted-foreground text-xs tabular-nums">{left_text}</p>
                    <Button
                        disabled=is_blocked
                        on_click=move |_: ev::MouseEvent| is_sent.set(true)
                    >
                        "Send the review"
                    </Button>
                </div>
            </div>
        }
        .into_any()
    };
    let sent = move || {
        let written = comment.with(|comment| comment.trim().to_string());
        let written = (!written.is_empty()).then(|| {
            view! {
                <p class="text-muted-foreground text-[13px] text-pretty">{written.clone()}</p>
            }
        });
        view! {
            <div class="flex flex-col items-center gap-3 py-2 text-center">
                <DrawnCheck tone=DrawnCheckTone::Success class="size-9" />
                <p class="text-sm font-medium">"Your review is with the host"</p>
                <Rating
                    label="Your average"
                    value=MaybeProp::derive(move || Some(average.get()))
                    read_only=true
                />
                {written}
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_: ev::MouseEvent| is_sent.set(false)
                >
                    "Change my review"
                </Button>
            </div>
        }
        .into_any()
    };
    let content = move || {
        if is_sent.get() {
            return sent();
        }
        form()
    };
    view! {
        <section aria-label="Your stay" class=CARD>
            <AnimatedSize>
                <div class="flex items-center gap-3 pb-4">
                    <MeshTile seed="Copper Attic" class="size-12 shrink-0 rounded-lg" />
                    <div class="min-w-0 flex-1">
                        <h3 class="truncate text-sm font-medium">"Copper Attic, two nights"</h3>
                        <p
                            aria-live="polite"
                            class="text-muted-foreground text-xs tabular-nums"
                        >
                            {move || average_text_of(average.get())}
                        </p>
                    </div>
                </div>
                {content}
            </AnimatedSize>
        </section>
    }
}
