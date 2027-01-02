use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, DownloadIcon, PencilIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad, Stroke, signature_svg};

use super::parts::ink::{card_look, enter_look, is_signed};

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

pub struct Signature01 {
    key: Key,
}

component!(Signature01);
ndekoui_gpui::default_new!(Signature01);

#[allow(dead_code)]
impl Signature01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Signature01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strokes = use_signal(window, cx, Vec::<Stroke>::new);
        let weight = use_signal(window, cx, || "medium".to_string());
        let is_saved = use_signal(window, cx, || false);
        let problem = use_signal(window, cx, || "");
        let save = {
            let is_saved = is_saved.clone();
            let problem = problem.clone();
            let strokes = strokes.clone();
            move |_| {
                if is_signed(&strokes.peek()) {
                    is_saved.set(true);
                    return;
                }
                let found = problem_of(&strokes.peek());
                problem.set(found);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_4()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Your signature")
            .map(|parent| {
                if is_saved() {
                    return parent.child(
                        div()
                            .look(cn([enter_look(), Look::new().flex().flex_col().gap_4()]))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .role(Role::Status)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().success.opacity(0.1))
                                                    .text_color(theme().success_foreground)
                                                    .flex()
                                                    .size_5()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded_full(),
                                            )
                                            .child(CheckIcon::new().look(Look::new().size_3())),
                                    )
                                    .child("Signature saved"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .rounded(theme().radius_lg)
                                            .p_4(),
                                    )
                                    .child(
                                        SignatureInk::new()
                                            .strokes(strokes())
                                            .weight(weight_of(&weight.read())),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().justify_end().gap_2())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_| is_saved.set(false))
                                            .child(PencilIcon::new())
                                            .child("Change it"),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .href(file_address_of(&strokes.read()))
                                            .download("signature.svg")
                                            .child(DownloadIcon::new())
                                            .child("Download SVG"),
                                    ),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(cn([enter_look(), Look::new().flex().flex_col().gap_4()]))
                        .child(
                            div()
                                .look(Look::new().flex().items_center().justify_between().gap_3())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Your signature"),
                                )
                                .child(
                                    Segments::new()
                                        .label("Pen")
                                        .value(weight())
                                        .segments(weight_segments())
                                        .on_value_change({
                                            let weight = weight.clone();
                                            move |next| weight.set(next)
                                        }),
                                ),
                        )
                        .child(
                            SignaturePad::new()
                                .strokes(strokes())
                                .weight(weight_of(&weight.read()))
                                .invalid(!problem().is_empty())
                                .on_strokes_change({
                                    let problem = problem.clone();
                                    move |next| {
                                        strokes.set(next);
                                        problem.set("");
                                    }
                                }),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().justify_between().gap_3())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .role(Role::Alert)
                                        .child(problem()),
                                )
                                .child(Button::new().on_click(save).child("Save signature")),
                        ),
                )
            })
    }
}
