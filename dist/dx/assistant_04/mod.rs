use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{SendIcon, UndoIcon};

use crate::components::words::{count_of, words_of};
use crate::components::button::{Button, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::segments::{Segment, Segments};
use crate::components::textarea::Textarea;

use self::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay};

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
pub fn Assistant04() -> Element {
    let mut tone = use_signal(|| "warm".to_string());
    let mut length = use_signal(|| "medium".to_string());
    let mut edited = use_signal(|| None::<String>);
    let mut is_leaving = use_signal(|| false);
    let mut is_sent = use_signal(|| false);
    let written = draft_of(&tone.read(), &length.read());
    let has_edits = edited.read().is_some();
    let text = edited().unwrap_or(written);
    let is_blank = text.trim().is_empty();

    use_delay(is_leaving, UNDO_MS, move || {
        is_leaving.set(false);
        is_sent.set(true);
    });

    rsx! {
        PanelCard {
            class: "max-w-xl",
            title: "Reply to Mara Lind",
            hint: "About the paper sample, not answered for five days.",
            note: "Nothing leaves this page.",
            if is_leaving() || is_sent() {
                div { role: "status", class: cn(&[WELL, ENTER, "flex flex-wrap items-center gap-3 p-4 text-[13px]"]),
                    if is_sent() {
                        span { class: "min-w-0 flex-1", "Sent to Mara Lind." }
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| {
                                is_sent.set(false);
                                edited.set(None);
                            },
                            "Write another"
                        }
                    } else {
                        span { class: "min-w-0 flex-1", "Leaves in a few seconds." }
                        Button { variant: ButtonVariant::Outline, onclick: move |_| is_leaving.set(false),
                            UndoIcon {}
                            "Bring it back"
                        }
                    }
                }
            } else {
                div { class: "flex flex-wrap gap-x-6 gap-y-3",
                    div { class: "flex flex-col gap-1.5",
                        span { class: HINT, "Tone" }
                        Segments {
                            value: tone(),
                            segments: segments_of(TONES),
                            label: "Tone",
                            on_value_change: move |next: String| tone.set(next),
                        }
                    }
                    div { class: "flex flex-col gap-1.5",
                        span { class: HINT, "Length" }
                        Segments {
                            value: length(),
                            segments: segments_of(LENGTHS),
                            label: "Length",
                            on_value_change: move |next: String| length.set(next),
                        }
                    }
                }
                Textarea {
                    value: text.clone(),
                    class: "min-h-72 leading-relaxed",
                    aria_label: "Email",
                    on_value_change: move |next: String| edited.set(Some(next)),
                }
                if has_edits {
                    div { class: cn(&[WELL, ENTER, "flex flex-wrap items-center gap-2 px-3 py-2 text-xs"]),
                        span { class: "min-w-0 flex-1", "Your changes are kept. Tone and length no longer rewrite the text." }
                        Button { variant: ButtonVariant::Ghost, onclick: move |_| edited.set(None), "Drop my changes" }
                    }
                }
                div { class: "flex items-center gap-2",
                    span { "aria-live": "polite", class: cn(&[HINT, "me-auto tabular-nums"]), {words_line_of(&text)} }
                    CopyButton { text: text.clone(), label: "Copy the email" }
                    Button { disabled: is_blank, onclick: move |_| is_leaving.set(true),
                        SendIcon {}
                        "Send email"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
