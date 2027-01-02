use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ClockIcon, HashIcon, InboxIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::ButtonSize;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::parts::library::enter_look;

const SAVE_MS: u64 = 700;

const DONE_MS: u64 = 1100;

const LIMIT: usize = 280;

const NEARLY_FULL: usize = 240;

fn composer_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn field_look() -> Look {
    Look::new()
        .max_h_48()
        .min_h_20()
        .w_full()
        .bg(transparent_black())
        .px_4()
        .pt_3p5()
        .pb_2()
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground))
        .md(|look| look.text_sm())
}

const DAY_WORDS: [(&str, &str); 6] = [
    ("today", "Today"),
    ("tonight", "Tonight"),
    ("tomorrow", "Tomorrow"),
    ("monday", "Monday"),
    ("friday", "Friday"),
    ("weekend", "This weekend"),
];

#[derive(Clone, Debug, PartialEq)]
struct Capture {
    id: u32,
    text: String,
    tags: Vec<String>,
    reminder: Option<&'static str>,
}

fn is_trimmed(letter: char) -> bool {
    let is_kept = letter.is_alphanumeric() || letter == '-';
    !is_kept
}

fn tags_of(text: &str) -> Vec<String> {
    let mut tags = Vec::new();
    for word in text.split_whitespace() {
        let Some(name) = word.strip_prefix('#') else {
            continue;
        };
        let tag = name.trim_matches(is_trimmed).to_lowercase();
        let is_new = !tag.is_empty() && !tags.contains(&tag);
        if is_new {
            tags.push(tag);
        }
    }
    tags
}

fn reminder_of(text: &str) -> Option<&'static str> {
    text.split_whitespace().find_map(|word| {
        let plain = word.trim_matches(is_trimmed).to_lowercase();
        let found = DAY_WORDS.iter().find(|(day, _)| *day == plain);
        found.map(|(_, label)| *label)
    })
}

fn text_without_tags(text: &str) -> String {
    let words = text.split_whitespace();
    let kept: Vec<&str> = words.filter(|word| !word.starts_with('#')).collect();
    kept.join(" ")
}

fn capture_of(id: u32, text: &str) -> Capture {
    Capture {
        id,
        text: text_without_tags(text),
        tags: tags_of(text),
        reminder: reminder_of(text),
    }
}

fn first_captures() -> Vec<Capture> {
    vec![
        capture_of(2, "Call the framer about the poster on Friday #studio"),
        capture_of(1, "The bakery on Linden street closes at two #errands"),
    ]
}

fn count_look_of(count: usize) -> Look {
    if count > LIMIT {
        return Look::new()
            .text_color(theme().destructive_ink)
            .text_xs()
            .line_height(rems(1.0))
            .tabular();
    }
    if count >= NEARLY_FULL {
        return Look::new()
            .text_color(theme().warning_foreground)
            .text_xs()
            .line_height(rems(1.0))
            .tabular();
    }
    Look::new().sr_only()
}

fn labels() -> MorphLabels {
    MorphLabels::new("Save note", "Saving", "Saved")
}

struct Found {
    key: Key,
    tags: Vec<String>,
    reminder: Option<&'static str>,
}

roots!(Found);

impl Found {
    #[track_caller]
    pub fn new(tags: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            tags,
            reminder: None,
        }
    }

    pub fn reminder(mut self, reminder: &'static str) -> Self {
        self.reminder = Some(reminder);
        self
    }
}

impl RenderRoots for Found {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { tags, reminder, .. } = self;

        Roots::new()
            .children(reminder.into_iter().map(|label| {
                Badge::new()
                    .key(label)
                    .look(enter_look())
                    .child(ClockIcon::new())
                    .child(label)
            }))
            .children(tags.into_iter().map(|tag| {
                Badge::new()
                    .key(tag.clone())
                    .look(enter_look())
                    .variant(BadgeVariant::Secondary)
                    .child(HashIcon::new())
                    .child(tag)
            }))
    }
}

pub struct Notes06 {
    key: Key,
}

component!(Notes06);
ndekoui_gpui::default_new!(Notes06);

#[allow(dead_code)]
impl Notes06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, String::new);
        let state = use_signal(window, cx, || MorphState::Idle);
        let captures = use_signal(window, cx, first_captures);
        let count = text.read().chars().count();
        let is_blank = text.read().trim().is_empty();
        let is_too_long = count > LIMIT;
        let is_idle = state() == MorphState::Idle;
        let cannot_save = is_blank || is_too_long;

        use_cleanup_effect(window, cx, {
            let captures = captures.clone();
            let state = state.clone();
            let text = text.clone();
            move || match state() {
                MorphState::Idle => {}
                MorphState::Busy => {
                    let finish = {
                        let captures = captures.clone();
                        let state = state.clone();
                        let text = text.clone();
                        move || {
                            let typed = std::mem::take(&mut *text.write());
                            let id = captures.peek().len() as u32 + 1;
                            captures.write().insert(0, capture_of(id, &typed));
                            state.set(MorphState::Done);
                        }
                    };
                    let timer = start_timeout(finish, SAVE_MS);
                    on_cleanup(move || timer.clear());
                }
                MorphState::Done => {
                    let timer = start_timeout(
                        {
                            let state = state.clone();
                            move || state.set(MorphState::Idle)
                        },
                        DONE_MS,
                    );
                    on_cleanup(move || timer.clear());
                }
            }
        });

        let save = {
            let state = state.clone();
            let text = text.clone();
            move || {
                let is_busy = *state.peek() == MorphState::Busy;
                let typed = text.peek().clone();
                let is_empty = typed.trim().is_empty();
                let is_over = typed.chars().count() > LIMIT;
                let is_blocked = is_busy || is_empty;
                if is_blocked || is_over {
                    return;
                }
                state.set(MorphState::Busy);
            }
        };
        let press_key = {
            let save = save.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                let has_command = modifiers.control || modifiers.platform;
                let is_save = has_command && html::key_of(&event) == WebKey::Enter;
                if is_save {
                    prevent_default();
                    save();
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_5(),
            )
            .role(Role::Region)
            .aria_label("Quick capture")
            .child(control::form(
                move |_| {
                    prevent_default();
                    save();
                },
                div()
                    .look(composer_look())
                    .child(
                        html::textarea()
                            .look(field_look())
                            .grows_to(170.0)
                            .aria_label("Quick note")
                            .aria_invalid(is_too_long)
                            .placeholder("What is on your mind? Add #tags, or a day to be reminded")
                            .readonly(state() == MorphState::Busy)
                            .value(text())
                            .on_input({
                                let text = text.clone();
                                move |event| text.set(event.value())
                            })
                            .on_key_down(press_key),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_7()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_1p5()
                                    .px_4(),
                            )
                            .children(
                                Found::new(tags_of(&text.read()))
                                    .when_some(reminder_of(&text.read()), |parent, reminder| {
                                        parent.reminder(reminder)
                                    })
                                    .roots(window, cx),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3().p_2().pl_4())
                            .child(
                                div()
                                    .look(count_look_of(count))
                                    .child(format!("{count} of {LIMIT}")),
                            )
                            .child(
                                KbdGroup::new()
                                    .look(Look::new().ml_auto().max_sm(|look| look.hidden()))
                                    .child(Kbd::new().child("Ctrl"))
                                    .child(Kbd::new().child("Enter")),
                            )
                            .child(
                                MorphButton::new()
                                    .look(Look::new().max_sm(|look| look.ml_auto()))
                                    .r#type("submit")
                                    .size(ButtonSize::Sm)
                                    .state(state())
                                    .labels(labels())
                                    .disabled(is_idle && cannot_save),
                            ),
                    ),
            ))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .px_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(InboxIcon::new().look(Look::new().size_3p5()))
                            .child("Inbox"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .role(Role::List)
                            .children(captures().into_iter().map(|capture| {
                                div()
                                    .id(capture.id.to_string())
                                    .look(cn([
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_1p5()
                                            .rounded(theme().radius_lg)
                                            .bg(theme().foreground.opacity(0.03))
                                            .px_3()
                                            .py_2p5(),
                                        enter_look(),
                                    ]))
                                    .child(
                                        div()
                                            .look(Look::new().text_size(px(13.0)))
                                            .child(capture.text.clone()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_wrap().gap_1p5())
                                            .children(
                                                Found::new(capture.tags.clone())
                                                    .when_some(
                                                        capture.reminder,
                                                        |parent, reminder| {
                                                            parent.reminder(reminder)
                                                        },
                                                    )
                                                    .roots(window, cx),
                                            ),
                                    )
                            })),
                    ),
            )
    }
}
