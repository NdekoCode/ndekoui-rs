use gpui::Role;
use ndekoui_gpui::icons::{SendIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{PanelCard, enter_look, hint_look, use_delay, well_look};

const UNDO_MS: u64 = 6_000;

const TONES: [(&str, &str); 3] = [("warm", "Warm"), ("plain", "Plain"), ("firm", "Firm")];

const LENGTHS: [(&str, &str); 3] = [("short", "Short"), ("medium", "Medium"), ("long", "Long")];

#[derive(Clone)]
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

pub struct Assistant04 {
    key: Key,
}

component!(Assistant04);
ndekoui_gpui::default_new!(Assistant04);

#[allow(dead_code)]
impl Assistant04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tone = use_signal(window, cx, || "warm".to_string());
        let length = use_signal(window, cx, || "medium".to_string());
        let edited = use_signal(window, cx, || None::<String>);
        let is_leaving = use_signal(window, cx, || false);
        let is_sent = use_signal(window, cx, || false);
        let written = draft_of(&tone.read(), &length.read());
        let has_edits = edited.read().is_some();
        let text = edited().unwrap_or(written);
        let is_blank = text.trim().is_empty();

        use_delay(window, cx, is_leaving, UNDO_MS, {
            let is_leaving = is_leaving.clone();
            let is_sent = is_sent.clone();
            move || {
                is_leaving.set(false);
                is_sent.set(true);
            }
        });

        PanelCard::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Reply to Mara Lind")
            .hint("About the paper sample, not answered for five days.")
            .note("Nothing leaves this page.")
            .map(|parent| {
                if is_leaving() || is_sent() {
                    return parent
                        .child(
                            div()
                                .look(
                                    cn([
                                        well_look(),
                                        enter_look(),
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_3()
                                            .p_4()
                                            .text_size(px(13.0)),
                                    ]),
                                )
                                .role(Role::Status)
                                .map(|parent| {
                                    if is_sent() {
                                        return parent
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1())
                                                    .child("Sent to Mara Lind."),
                                            )
                                            .child(
                                                Button::new()
                                                    .variant(ButtonVariant::Outline)
                                                    .on_click(move |_| {
                                                        is_sent.set(false);
                                                        edited.set(None);
                                                    })
                                                    .child("Write another"),
                                            );
                                    }
                                    parent
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1())
                                                .child("Leaves in a few seconds."),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| is_leaving.set(false))
                                                .child(UndoIcon::new())
                                                .child("Bring it back"),
                                        )
                                }),
                        );
                }
                parent
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_x_6().gap_y_3())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(div().look(hint_look()).child("Tone"))
                                    .child(
                                        Segments::new()
                                            .value(tone())
                                            .segments(segments_of(TONES))
                                            .label("Tone")
                                            .on_value_change(move |next: String| tone.set(next)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(div().look(hint_look()).child("Length"))
                                    .child(
                                        Segments::new()
                                            .value(length())
                                            .segments(segments_of(LENGTHS))
                                            .label("Length")
                                            .on_value_change(move |next: String| length.set(next)),
                                    ),
                            ),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h_72().line_height(relative(1.625)))
                            .value(text.clone())
                            .aria_label("Email")
                            .on_value_change({
                                let edited = edited.clone();
                                move |next: String| edited.set(Some(next))
                            }),
                    )
                    .when(
                        has_edits,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            cn([
                                                well_look(),
                                                enter_look(),
                                                Look::new()
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_2()
                                                    .px_3()
                                                    .py_2()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            ]),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1())
                                                .child(
                                                    "Your changes are kept. Tone and length no longer rewrite the text.",
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move |_| edited.set(None))
                                                .child("Drop my changes"),
                                        ),
                                )
                        },
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(cn([hint_look(), Look::new().mr_auto().tabular()]))
                                    .child(words_line_of(&text)),
                            )
                            .child(
                                CopyButton::new().text(text.clone()).label("Copy the email"),
                            )
                            .child(
                                Button::new()
                                    .disabled(is_blank)
                                    .on_click(move |_| is_leaving.set(true))
                                    .child(SendIcon::new())
                                    .child("Send email"),
                            ),
                    )
            })
    }
}
