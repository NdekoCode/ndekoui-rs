use gpui::Role;
use ndekoui_gpui::icons::{PinIcon, PinOffIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::library::{NOTES, Note, card_look, enter_look, in_one_paragraph, note_of};

const MOST_PINS: usize = 3;

fn grid_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(1)
        .gap_3()
        .sm(|look| look.grid_cols(2))
        .lg(|look| look.grid_cols(3))
}

fn heading_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_2()
        .text_xs()
        .line_height(rems(1.0))
}

fn empty_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .min_h_24()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .border_1()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.15))
        .px_6()
        .text_center()
        .text_size(px(13.0))
}

fn pin_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mt_neg_1()
        .mr_neg_1p5()
        .when_data("aria-pressed", |look| look.text_color(theme().primary_ink))
}

fn rest_of(pinned: &[&'static str]) -> Vec<&'static Note> {
    NOTES
        .iter()
        .filter(|note| !pinned.contains(&note.id))
        .collect()
}

fn pinned_notes(pinned: &[&'static str]) -> Vec<&'static Note> {
    pinned.iter().filter_map(|id| note_of(id)).collect()
}

fn toggle_pin(pinned: &mut Vec<&'static str>, note: &'static Note) -> String {
    let title = note.title;
    if pinned.contains(&note.id) {
        pinned.retain(|id| *id != note.id);
        return format!("{title} is no longer pinned");
    }
    if pinned.len() >= MOST_PINS {
        return format!("Only {MOST_PINS} notes can be pinned. Unpin one first.");
    }
    pinned.push(note.id);
    format!("{title} is pinned")
}

fn pin_label_of(is_pinned: bool, title: &str) -> String {
    if is_pinned {
        return format!("Unpin {title}");
    }
    format!("Pin {title}")
}

struct NoteCard {
    key: Key,
    note: Note,
    is_pinned: bool,
    is_full: bool,
    on_toggle: EventHandler<()>,
}

component!(NoteCard);

impl NoteCard {
    #[track_caller]
    pub fn new(note: Note) -> Self {
        Self {
            key: Key::here(),
            note,
            is_pinned: false,
            is_full: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn is_full(mut self, is_full: bool) -> Self {
        self.is_full = is_full;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for NoteCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            note,
            is_pinned,
            is_full,
            on_toggle,
            ..
        } = self;

        let is_blocked = is_full && !is_pinned;
        div()
            .look(cn([
                card_look(),
                enter_look(),
                Look::new().flex().h(rems(9.0)).flex_col().gap_2().p_4(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(note.title),
                    )
                    .child(
                        Button::new()
                            .look(pin_look())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .disabled(is_blocked)
                            .aria_pressed(is_pinned)
                            .aria_label(pin_label_of(is_pinned, note.title))
                            .on_click(move |_| on_toggle.call(()))
                            .map(|parent| {
                                if is_pinned {
                                    return parent.child(PinOffIcon::new());
                                }
                                parent.child(PinIcon::new())
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .line_clamp(3)
                            .text_size(px(13.0)),
                    )
                    .child(in_one_paragraph(note.body)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_auto()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(note.edited),
            )
    }
}

pub struct Notes07 {
    key: Key,
}

component!(Notes07);
ndekoui_gpui::default_new!(Notes07);

#[allow(dead_code)]
impl Notes07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pinned = use_signal(window, cx, || vec!["harvest", "budget"]);
        let message = use_signal(window, cx, String::new);
        let count = pinned.read().len();
        let is_full = count >= MOST_PINS;
        let toggle = {
            let message = message.clone();
            let pinned = pinned.clone();
            move |note: &'static Note| {
                let next = toggle_pin(&mut pinned.write(), note);
                message.set(next);
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(56.0))
                    .flex_col()
                    .gap_6(),
            )
            .role(Role::Region)
            .aria_label("Pinned notes")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(heading_look())
                            .child(PinIcon::new().look(Look::new().size_3p5()))
                            .child("Pinned")
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(format!("{count} of {MOST_PINS}")),
                            ),
                    )
                    .when(count == 0, |parent| {
                        parent.child(
                            div()
                                .look(empty_look())
                                .child("Pin a note to keep it at the top."),
                        )
                    })
                    .child(div().look(grid_look()).role(Role::List).children(
                        pinned_notes(&pinned.read()).into_iter().map(|note| {
                            NoteCard::new(*note)
                                .key(note.id)
                                .is_pinned(true)
                                .is_full(is_full)
                                .on_toggle({
                                    let toggle = toggle.clone();
                                    move |_| toggle(note)
                                })
                        }),
                    )),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(div().look(heading_look()).child("Other notes"))
                    .child(div().look(grid_look()).role(Role::List).children(
                        rest_of(&pinned.read()).into_iter().map(|note| {
                            NoteCard::new(*note)
                                .key(note.id)
                                .is_pinned(false)
                                .is_full(is_full)
                                .on_toggle({
                                    let toggle = toggle.clone();
                                    move |_| toggle(note)
                                })
                        }),
                    )),
            )
            .when(is_full, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Three notes are pinned. Unpin one to pin another."),
                )
            })
            .child(LiveRegion::new().message(message()))
    }
}
