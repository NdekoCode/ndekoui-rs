use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::UndoIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::page_moves::reveal_in;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::panel::{Meter, PanelCard, hint_look, pick_look};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .px_3()
        .py_2p5()
}

fn list_look() -> Look {
    Look::new()
        .flex()
        .max_h_80()
        .flex_col()
        .gap_0p5()
        .overflow_y_scroll()
        .rounded(theme().radius_lg)
        .p_0p5()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tag {
    Question,
    Problem,
    Praise,
}

const TAGS: [Tag; 3] = [Tag::Question, Tag::Problem, Tag::Praise];

#[derive(Clone)]
struct Example {
    text: &'static str,
    source: &'static str,
    tag: Option<Tag>,
}

static EXAMPLES: [Example; 8] = [
    Example {
        text: "Can I change the address after the order is paid?",
        source: "Email",
        tag: Some(Tag::Question),
    },
    Example {
        text: "The lamp arrived with a broken switch.",
        source: "Chat",
        tag: Some(Tag::Problem),
    },
    Example {
        text: "The new checkout took me ten seconds, lovely.",
        source: "Survey",
        tag: None,
    },
    Example {
        text: "Do you deliver to Faroe on Saturdays?",
        source: "Chat",
        tag: None,
    },
    Example {
        text: "I was charged twice for order 4418.",
        source: "Email",
        tag: None,
    },
    Example {
        text: "The person on the phone was patient and kind.",
        source: "Survey",
        tag: None,
    },
    Example {
        text: "My voucher disappears when I go back one step.",
        source: "Chat",
        tag: None,
    },
    Example {
        text: "Is the oak table available in a darker finish?",
        source: "Email",
        tag: None,
    },
];

type Tags = [Option<Tag>; EXAMPLES.len()];

fn starting_tags() -> Tags {
    let mut tags = [None; EXAMPLES.len()];
    for (index, example) in EXAMPLES.iter().enumerate() {
        tags[index] = example.tag;
    }
    tags
}

fn label_of(tag: Tag) -> &'static str {
    match tag {
        Tag::Question => "Question",
        Tag::Problem => "Problem",
        Tag::Praise => "Praise",
    }
}

fn variant_of(tag: Tag) -> BadgeVariant {
    match tag {
        Tag::Question => BadgeVariant::Info,
        Tag::Problem => BadgeVariant::Destructive,
        Tag::Praise => BadgeVariant::Success,
    }
}

fn tag_of_key(key: &str) -> Option<Tag> {
    match key {
        "1" => Some(Tag::Question),
        "2" => Some(Tag::Problem),
        "3" => Some(Tag::Praise),
        _ => None,
    }
}

fn is_listed(tag: Option<Tag>, view: &str) -> bool {
    match view {
        "open" => tag.is_none(),
        "done" => tag.is_some(),
        _ => true,
    }
}

fn listed_rows(tags: &Tags, view: &str) -> Vec<usize> {
    let mut rows = Vec::new();
    for (index, tag) in tags.iter().enumerate() {
        if is_listed(*tag, view) {
            rows.push(index);
        }
    }
    rows
}

fn done_count(tags: &Tags) -> usize {
    tags.iter().flatten().count()
}

fn next_open(tags: &Tags, from: usize) -> usize {
    let count = tags.len();
    for step in 1..=count {
        let index = (from + step) % count;
        if tags[index].is_none() {
            return index;
        }
    }
    from
}

fn moved(rows: &[usize], active: usize, key: &str) -> Option<usize> {
    let position = rows.iter().position(|row| *row == active);
    let position = position.unwrap_or_default();
    let next = match key {
        "ArrowDown" => position + 1,
        "ArrowUp" => position.saturating_sub(1),
        _ => return None,
    };
    let last = rows.len().checked_sub(1)?;
    Some(rows[next.min(last)])
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("open", "To label"),
        Segment::new("done", "Labelled"),
    ]
}

fn row_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

fn row_look_of(is_active: bool) -> Look {
    if is_active {
        return cn([
            pick_look(),
            row_look(),
            Look::new().bg(theme().primary.opacity(0.08)),
        ]);
    }
    cn([
        pick_look(),
        row_look(),
        Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03))),
    ])
}

fn percent_of(done: usize) -> f64 {
    let share = done as f64 / EXAMPLES.len() as f64;
    share * 100.0
}

fn empty_line_of(view: &str) -> &'static str {
    if view == "open" {
        return "Every row has a label. The set is ready to use.";
    }
    "No labelled row yet."
}

pub struct AiStudio04 {
    key: Key,
}

component!(AiStudio04);
ndekoui_gpui::default_new!(AiStudio04);

#[allow(dead_code)]
impl AiStudio04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tags = use_signal(window, cx, starting_tags);
        let past = use_signal(window, cx, Vec::<Tags>::new);
        let view = use_signal(window, cx, || "all".to_string());
        let active = use_signal(window, cx, || 2_usize);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let current = tags();
        let rows = listed_rows(&current, &view.read());
        let done = done_count(&current);
        let total = EXAMPLES.len();

        let go_to = {
            let active = active.clone();
            let base = base.clone();
            move |index: usize| {
                active.set(index);
                reveal_in(&base.peek(), &row_id_of(&base.peek(), index), 2.0);
            }
        };
        let put = {
            let active = active.clone();
            let go_to = go_to.clone();
            let past = past.clone();
            let tags = tags.clone();
            let view = view.clone();
            move |tag: Tag| {
                let before = *tags.peek();
                let index = *active.peek();
                let is_visible = is_listed(before[index], &view.peek());
                if !is_visible {
                    return;
                }
                past.write().push(before);
                tags.write()[index] = Some(tag);
                let after = *tags.peek();
                go_to(next_open(&after, index));
            }
        };
        let press = {
            let active = active.clone();
            let put = put.clone();
            let tags = tags.clone();
            let view = view.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if let Some(tag) = tag_of_key(&key) {
                    put(tag);
                    return;
                }
                let rows = listed_rows(&tags.peek(), &view.peek());
                let Some(next) = moved(&rows, *active.peek(), &key) else {
                    return;
                };
                prevent_default();
                go_to(next);
            }
        };
        let undo = {
            let past = past.clone();
            move |_| {
                let last = past.write().pop();
                if let Some(last) = last {
                    tags.set(last);
                }
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Label the examples")
            .hint("Fictional customer messages. Pick a row, then press 1, 2 or 3.")
            .action(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .disabled(past.read().is_empty())
                    .on_click(undo)
                    .child(UndoIcon::new())
                    .child("Undo")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).tabular())
                            .child(format!("{done} of {total} labelled")),
                    )
                    .child(Meter::new().value(percent_of(done)).label("Labelled rows")),
            )
            .child(
                Segments::new()
                    .value(view())
                    .segments(segments())
                    .label("Rows shown")
                    .on_value_change({
                        let view = view.clone();
                        move |next: String| view.set(next)
                    }),
            )
            .child(
                html::tag()
                    .look(list_look())
                    .id(base.peek().clone())
                    .tabindex(0)
                    .role(Role::Group)
                    .aria_label("Examples")
                    .on_key_down(press)
                    .children(rows.iter().copied().map(|index| {
                        html::button()
                            .key(index)
                            .look(row_look_of(index == active()))
                            .id(row_id_of(&base.peek(), index))
                            .tabindex(-1)
                            .aria_pressed(index == active())
                            .on_click({
                                let active = active.clone();
                                let index = index.clone();
                                move |_| active.set(index)
                            })
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().text_size(px(13.0)))
                                    .child(EXAMPLES[index].text)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .block()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(EXAMPLES[index].source),
                                    ),
                            )
                            .map(|parent| {
                                if let Some(tag) = current[index] {
                                    return parent.child(
                                        Badge::new()
                                            .look(
                                                Look::new()
                                                    .transition(
                                                        Moves::OPACITY | Moves::MOVE,
                                                        150,
                                                        Curve::Default,
                                                    )
                                                    .starting(|look| look.scale(0.9).opacity(0.0)),
                                            )
                                            .variant(variant_of(tag))
                                            .child(label_of(tag)),
                                    );
                                }
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Outline)
                                        .child("No label"),
                                )
                            })
                    }))
                    .when(rows.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_3()
                                        .py_10()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child(empty_line_of(&view.read())),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .children(TAGS.into_iter().enumerate().map(|(index, tag)| {
                        Button::new()
                            .key(index)
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click({
                                let put = put.clone();
                                let tag = tag.clone();
                                move |_| put(tag)
                            })
                            .child(label_of(tag))
                            .child(Kbd::new().child((index + 1).to_string()))
                    }))
                    .child(
                        div()
                            .look(hint_look())
                            .child("The next open row is picked for you."),
                    ),
            )
    }
}
