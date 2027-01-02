use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::PencilIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;
use crate::components::ui::textarea::Textarea;

use super::glyphs::MoodGlyph;
use super::model::{ENERGIES, Energy, Journal, MOODS, Mood};

fn mood_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_1()
        .py_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_5())
}

fn mood_look_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .text_color(theme().muted_foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn energy_segments() -> Vec<Segment> {
    let labels = ENERGIES.into_iter().map(Energy::label);
    labels.map(|label| Segment::new(label, label)).collect()
}

struct MoodChoice {
    key: Key,
    mood: Mood,
    is_picked: bool,
}

component!(MoodChoice);

impl MoodChoice {
    #[track_caller]
    pub fn new(mood: Mood) -> Self {
        Self {
            key: Key::here(),
            mood,
            is_picked: false,
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }
}

impl RenderOnce for MoodChoice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mood, is_picked, ..
        } = self;

        html::label()
            .look(cn([mood_look(), mood_look_of(is_picked)]))
            .child(MoodGlyph::new(mood))
            .child(mood.label())
            .child(
                RadioGroupItem::new()
                    .look(Look::new().sr_only())
                    .value(mood.label())
                    .aria_label(mood.label()),
            )
    }
}

struct EntryForm {
    key: Key,
    journal: Signal<Journal>,
}

component!(EntryForm);

impl EntryForm {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for EntryForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        let journal = journal;
        let draft = journal.read().draft.clone();
        let error = journal.read().error.clone();
        let has_saved = journal.read().day().mood.is_some();
        let picked = draft.mood.map_or("", Mood::label);
        let save = {
            let journal = journal.clone();
            move |_: FormEvent| {
                prevent_default();
                journal.write().save();
            }
        };
        let change_sleep = {
            let journal = journal.clone();
            move |values: Vec<f64>| {
                if let Some(hours) = values.first() {
                    journal.write().draft.sleep = *hours;
                }
            }
        };
        control::form(
            save,
            html::tag()
                .look(Look::new().mt_3().flex().flex_col().gap_5())
                .on_key_down(move |_: KeyDownEvent| stop_propagation())
                .child(
                    div()
                        .child(
                            RadioGroup::new()
                                .look(Look::new().grid_cols(5).gap_1p5())
                                .value(picked)
                                .aria_label("How the day felt")
                                .on_value_change({
                                    let journal = journal.clone();
                                    move |label: String| journal.write().pick_mood(&label)
                                })
                                .children(MOODS.into_iter().map(|mood| {
                                    MoodChoice::new(mood)
                                        .key(mood.label())
                                        .is_picked(draft.mood == Some(mood))
                                })),
                        )
                        .child(ErrorPresence::new().error(error)),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3())
                        .child(
                            div()
                                .look(Look::new().flex().justify_between().text_size(px(13.0)))
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child("Sleep"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().tabular())
                                        .child(format!("{} hours", draft.sleep)),
                                ),
                        )
                        .child(
                            Slider::new()
                                .value(vec![draft.sleep])
                                .max(12.0)
                                .step(0.5)
                                .thumb_labels(vec!["Hours of sleep".to_string()])
                                .on_value_change(change_sleep),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().justify_between().gap_3())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Energy"),
                        )
                        .child(
                            Segments::new()
                                .label("Energy")
                                .value(draft.energy.label())
                                .segments(energy_segments())
                                .on_value_change({
                                    let journal = journal.clone();
                                    move |label: String| {
                                        journal.write().draft.energy = Energy::named(&label);
                                    }
                                }),
                        ),
                )
                .child(
                    Textarea::new()
                        .aria_label("A line about the day")
                        .placeholder("A line about the day")
                        .rows(3)
                        .value(draft.note.clone())
                        .on_value_change({
                            let journal = journal.clone();
                            move |text: String| journal.write().draft.note = text
                        }),
                )
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_2())
                        .when(has_saved, |parent| {
                            parent.child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move |_| journal.write().cancel())
                                    .child("Cancel"),
                            )
                        })
                        .child(Button::new().r#type("submit").child("Save entry")),
                ),
        )
    }
}

struct SavedEntry {
    key: Key,
    journal: Signal<Journal>,
}

component!(SavedEntry);

impl SavedEntry {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for SavedEntry {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        let day = journal.read().day();
        let has_note = !day.note.is_empty();
        div()
            .look(
                Look::new()
                    .mt_3()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.opacity(0.0)),
            )
            .when_some(day.mood, |parent, mood| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().primary_ink)
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .svg_look(|look| look.size_6()),
                        )
                        .child(MoodGlyph::new(mood))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_lg()
                                        .line_height(rems(1.75))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(mood.label()),
                        ),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2().text_size(px(13.0)))
                    .child(
                        div()
                            .look(Look::new().flex().justify_between())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Sleep"),
                            )
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(format!("{} hours", day.sleep)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().justify_between())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Energy"),
                            )
                            .child(div().child(day.energy.label())),
                    ),
            )
            .when(has_note, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .rounded(theme().radius_lg)
                                .p_3()
                                .text_size(px(13.0)),
                        )
                        .child(day.note.clone()),
                )
            })
    }
}

pub struct EntryCard {
    key: Key,
    journal: Signal<Journal>,
}

component!(EntryCard);

#[allow(dead_code)]
impl EntryCard {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for EntryCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        let journal = journal;
        let is_editing = journal.read().is_editing;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .min_w_0()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Entry")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("How the day felt"),
                    )
                    .when(!is_editing, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let journal = journal.clone();
                                    move |_| journal.write().is_editing = true
                                })
                                .child(PencilIcon::new())
                                .child("Edit"),
                        )
                    }),
            )
            .map(|parent| {
                if is_editing {
                    return parent.child(EntryForm::new(journal));
                }
                parent.child(SavedEntry::new(journal))
            })
    }
}
