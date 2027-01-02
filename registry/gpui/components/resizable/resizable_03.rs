use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::resizable::{
    PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};
use crate::components::ui::textarea::Textarea;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .rounded(theme().radius_2xl)
        .p_1()
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .h_80()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn passage_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .line_height(relative(1.625))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const PANELS: [PanelRule; 2] = [
    PanelRule::new(50.0).min(30.0).collapses_to(0.0),
    PanelRule::new(50.0).min(30.0),
];

const SOURCE_PANEL: usize = 0;

#[derive(Clone, Debug, PartialEq)]
struct Passage {
    source: &'static str,
    draft: String,
    is_approved: bool,
}

fn passage_of(source: &'static str, draft: &str, is_approved: bool) -> Passage {
    Passage {
        source,
        draft: draft.to_string(),
        is_approved,
    }
}

fn first_passages() -> Vec<Passage> {
    vec![
        passage_of(
            "La navette quitte le quai toutes les vingt minutes.",
            "The shuttle leaves the pier every twenty minutes.",
            true,
        ),
        passage_of(
            "Gardez votre billet jusqu'à la sortie.",
            "Keep your ticket until the exit.",
            false,
        ),
        passage_of("En cas de vent fort, la terrasse est fermée.", "", false),
    ]
}

fn progress_text_of(passages: &[Passage]) -> String {
    let approved = passages
        .iter()
        .filter(|passage| passage.is_approved)
        .count();
    let count = passages.len();
    format!("{approved} of {count} approved")
}

fn next_open_of(passages: &[Passage], from: usize) -> usize {
    let count = passages.len();
    let mut order = (1..=count).map(|step| (from + step) % count);
    let next = order.find(|index| !passages[*index].is_approved);
    next.unwrap_or(from)
}

fn tone_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn state_label_of(passage: &Passage) -> &'static str {
    if passage.is_approved {
        return "Approved";
    }
    if passage.draft.trim().is_empty() {
        return "To translate";
    }
    "To check"
}

fn state_tone_of(passage: &Passage) -> BadgeVariant {
    if passage.is_approved {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn focus_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Show the source";
    }
    "Hide the source"
}

fn approve_label_of(is_approved: bool) -> &'static str {
    if is_approved {
        return "Reopen";
    }
    "Approve and go on"
}

pub struct Resizable03 {
    key: Key,
}

component!(Resizable03);
ndekoui_gpui::default_new!(Resizable03);

#[allow(dead_code)]
impl Resizable03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Resizable03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layout = use_panels(window, cx, &PANELS);
        let passages = use_signal(window, cx, first_passages);
        let picked = use_signal(window, cx, || 1_usize);
        let current = passages.read()[picked()].clone();
        let is_blank = current.draft.trim().is_empty();
        let progress = progress_text_of(&passages.read());
        let focus_label = focus_label_of(layout.is_collapsed(SOURCE_PANEL));
        let approve = {
            let passages = passages.clone();
            let picked = picked.clone();
            move |_: ClickEvent| {
                let index = picked();
                let was_approved = passages.read()[index].is_approved;
                passages.write()[index].is_approved = !was_approved;
                if !was_approved {
                    let next = next_open_of(&passages.read(), index);
                    picked.set(next);
                }
            }
        };
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Translation")
            .child(
                div().look(sheet_look()).child(
                    ResizableGroup::new()
                        .layout(layout)
                        .child(
                            ResizablePanel::new()
                                .look(Look::new().overflow_y_scroll())
                                .index(0)
                                .child(
                                    div()
                                        .look(
                                            Look::new().flex().min_w_40().flex_col().gap_1().p_2(),
                                        )
                                        .role(Role::List)
                                        .children(passages.cloned().into_iter().enumerate().map(
                                            |(index, passage)| {
                                                div().id(passage.source).child(
                                                    html::button()
                                                        .look(cn([
                                                            Look::new().w_full(),
                                                            passage_look(),
                                                            tone_of(picked() == index),
                                                        ]))
                                                        .aria_pressed(picked() == index)
                                                        .on_click({
                                                            let picked = picked.clone();
                                                            move |_| picked.set(index)
                                                        })
                                                        .child(passage.source),
                                                )
                                            },
                                        )),
                                ),
                        )
                        .child(
                            ResizableHandle::new()
                                .index(0)
                                .label("Width of the source text")
                                .with_grip(true),
                        )
                        .child(
                            ResizablePanel::new()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .gap_3()
                                        .overflow_y_scroll()
                                        .p_3()
                                        // A browser counts the padding first, then shares the rest.
                                        .flex_basis(rems(1.5)),
                                )
                                .index(1)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .gap_2(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(format!("Passage {}", picked() + 1)),
                                        )
                                        .child(
                                            Badge::new()
                                                .variant(state_tone_of(&current))
                                                .child(state_label_of(&current)),
                                        ),
                                )
                                .child(
                                    Textarea::new()
                                        .look(
                                            Look::new()
                                                .min_h(rems(7.0))
                                                .flex_1()
                                                .line_height(relative(1.625)),
                                        )
                                        .aria_label("English text")
                                        .placeholder("Write the English text")
                                        .value(current.draft.clone())
                                        .on_value_change(move |next: String| {
                                            let mut listed = passages.write();
                                            let passage = &mut listed[picked()];
                                            passage.draft = next;
                                            passage.is_approved = false;
                                        }),
                                )
                                .child(
                                    Button::new()
                                        .disabled(is_blank)
                                        .on_click(approve)
                                        .child(approve_label_of(current.is_approved)),
                                ),
                        ),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(progress),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let layout = layout.clone();
                                move |_| layout.toggle(SOURCE_PANEL)
                            })
                            .child(focus_label),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| layout.reset())
                            .child("Even columns"),
                    ),
            )
    }
}
