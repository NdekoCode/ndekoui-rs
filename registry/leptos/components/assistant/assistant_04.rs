use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{SendIcon, UndoIcon};

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay};

const UNDO_MS: u64 = 6_000;

const TONES: [(&str, &str); 3] = [("warm", "Warm"), ("plain", "Plain"), ("firm", "Firm")];

const LENGTHS: [(&str, &str); 3] = [("short", "Short"), ("medium", "Medium"), ("long", "Long")];

struct Voice {
    hello: &'static str,
    reason: &'static str,
    detail: &'static str,
    ask: &'static str,
    offer: &'static str,
    close: &'static str,
}

const WARM: Voice = Voice {
    hello: "Hello Mara,",
    reason: "I hope the new shop is coming together well. I am writing about the sample we sent on Wednesday.",
    detail: "The paper comes from the same mill as last year, so the colour should match what you have on the shelves.",
    ask: "Could you tell me by Friday if it works for you?",
    offer: "If it does not, I would be happy to send two others at no cost.",
    close: "Warm regards,\nIda",
};

const PLAIN: Voice = Voice {
    hello: "Hello Mara,",
    reason: "We sent you a paper sample on Wednesday.",
    detail: "It comes from the same mill as last year's order.",
    ask: "Please let me know by Friday if it works.",
    offer: "I can send two other samples if you need them.",
    close: "Regards,\nIda",
};

const FIRM: Voice = Voice {
    hello: "Mara,",
    reason: "We still need your answer on the paper sample sent on Wednesday.",
    detail: "The mill keeps our place in its schedule until Friday at noon.",
    ask: "Please confirm by then, or the order moves to next month.",
    offer: "If the sample is wrong, tell me today and I will send another.",
    close: "Ida",
};

fn voice_of(tone: &str) -> &'static Voice {
    match tone {
        "plain" => &PLAIN,
        "firm" => &FIRM,
        _ => &WARM,
    }
}

fn draft_of(tone: &str, length: &str) -> String {
    let voice = voice_of(tone);
    let mut parts = vec![voice.hello, voice.reason];
    if length == "long" {
        parts.push(voice.detail);
    }
    parts.push(voice.ask);
    if length != "short" {
        parts.push(voice.offer);
    }
    parts.push(voice.close);
    parts.join("\n\n")
}

fn segments_of(options: [(&'static str, &'static str); 3]) -> Vec<Segment> {
    let segments = options.into_iter();
    segments
        .map(|(value, label)| Segment::new(value, label))
        .collect()
}

fn words_line_of(text: &str) -> String {
    let words = words_of(text).len();
    count_of(words, "word", None)
}

#[component]
pub fn Assistant04() -> impl IntoView {
    let tone = RwSignal::new("warm".to_string());
    let length = RwSignal::new("medium".to_string());
    let edited = RwSignal::new(None::<String>);
    let is_leaving = RwSignal::new(false);
    let is_sent = RwSignal::new(false);
    let has_edits = move || edited.with(Option::is_some);
    let text = Signal::derive(move || match edited.get() {
        Some(kept) => kept,
        None => tone.with(|tone| length.with(|length| draft_of(tone, length))),
    });
    let is_blank = Signal::derive(move || text.with(|current| current.trim().is_empty()));
    let is_gone = move || is_leaving.get() || is_sent.get();

    use_delay(is_leaving, UNDO_MS, move || {
        is_leaving.set(false);
        is_sent.set(true);
    });

    let change_tone = move |next: String| tone.set(next);
    let change_length = move |next: String| length.set(next);
    let change_text = move |next: String| edited.set(Some(next));
    let drop_changes = move |_: ev::MouseEvent| edited.set(None);
    let send = move |_: ev::MouseEvent| is_leaving.set(true);
    let bring_back = move |_: ev::MouseEvent| is_leaving.set(false);
    let write_another = move |_: ev::MouseEvent| {
        is_sent.set(false);
        edited.set(None);
    };
    let leaving = move || {
        view! {
            <span class="min-w-0 flex-1">"Leaves in a few seconds."</span>
            <Button variant=ButtonVariant::Outline on_click=bring_back>
                <UndoIcon />
                "Bring it back"
            </Button>
        }
    };
    let gone = move || {
        view! {
            <div
                role="status"
                class=cn(
                    &[WELL, ENTER, "flex flex-wrap items-center gap-3 p-4 text-[13px]"],
                )
            >
                <Show when=move || is_sent.get() fallback=leaving>
                    <span class="min-w-0 flex-1">"Sent to Mara Lind."</span>
                    <Button variant=ButtonVariant::Outline on_click=write_another>
                        "Write another"
                    </Button>
                </Show>
            </div>
        }
    };

    view! {
        <PanelCard
            class="max-w-xl"
            title="Reply to Mara Lind"
            hint="About the paper sample, not answered for five days."
            note="Nothing leaves this page."
        >
            <Show when=move || !is_gone() fallback=gone>
                <div class="flex flex-wrap gap-x-6 gap-y-3">
                    <div class="flex flex-col gap-1.5">
                        <span class=HINT>"Tone"</span>
                        <Segments
                            value=tone
                            segments=segments_of(TONES)
                            label="Tone"
                            on_value_change=change_tone
                        />
                    </div>
                    <div class="flex flex-col gap-1.5">
                        <span class=HINT>"Length"</span>
                        <Segments
                            value=length
                            segments=segments_of(LENGTHS)
                            label="Length"
                            on_value_change=change_length
                        />
                    </div>
                </div>
                <Textarea
                    value=text
                    class="min-h-72 leading-relaxed"
                    attr:aria-label="Email"
                    on_value_change=change_text
                />
                <Show when=has_edits>
                    <div class=cn(
                        &[
                            WELL,
                            ENTER,
                            "flex flex-wrap items-center gap-2 px-3 py-2 text-xs",
                        ],
                    )>
                        <span class="min-w-0 flex-1">
                            "Your changes are kept. Tone and length no longer rewrite the text."
                        </span>
                        <Button variant=ButtonVariant::Ghost on_click=drop_changes>
                            "Drop my changes"
                        </Button>
                    </div>
                </Show>
                <div class="flex items-center gap-2">
                    <span aria-live="polite" class=cn(&[HINT, "me-auto tabular-nums"])>
                        {move || text.with(|current| words_line_of(current))}
                    </span>
                    <CopyButton text=text label="Copy the email" />
                    <Button disabled=is_blank on_click=send>
                        <SendIcon />
                        "Send email"
                    </Button>
                </div>
            </Show>
        </PanelCard>
    }
}
