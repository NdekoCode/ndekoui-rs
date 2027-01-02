use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;
use ndekoui_gpui::{control, html, paint};

use crate::components::core::motion_number::MotionNumber;

use super::data::{ChildIssue, Person, StatusId};
use super::detail_model::{key_of, person_of, status_of};
use super::motion_parts::{Swap, height_presence_of};
use super::task_glyphs::{PersonAvatar, StatusGlyph};

const RING_RADIUS: f64 = 6.0;

const RING_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;

fn add_row_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn title_input_look() -> Look {
    Look::new()
        .h_7()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn share_of(done: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    let done_share = done as f64;
    let total_share = total as f64;
    done_share / total_share
}

fn ring_offset_of(done: usize, total: usize) -> String {
    let share = share_of(done, total);
    let left = 1.0 - share;
    let offset = RING_CIRCUMFERENCE * left;
    number_text(offset)
}

struct ProgressRing {
    key: Key,
    done: usize,
    total: usize,
}

component!(ProgressRing);

impl ProgressRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            done: 0,
            total: 0,
        }
    }

    pub fn done(mut self, done: usize) -> Self {
        self.done = done;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { done, total, .. } = self;

        paint::vector(16.0, 16.0)
            .look(Look::new().size_4().rotate(-90.0))
            .data("aria-hidden", true)
            .shape(
                paint::circle(8.0, 8.0, 6.0)
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                        Look::new().text_color(theme().foreground.opacity(0.1)),
                    ]))
                    .attribute("fill", "none"),
            )
            .shape(
                paint::circle(8.0, 8.0, 6.0)
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new().stroke(theme().success),
                        Look::new().transition(Moves::SIZE, 300, Curve::OutStrong),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-dasharray", number_text(RING_CIRCUMFERENCE))
                    .attribute("stroke-dashoffset", ring_offset_of(done, total)),
            )
    }
}

fn next_status_of(status: StatusId) -> StatusId {
    if status == StatusId::Done {
        return StatusId::Todo;
    }
    StatusId::Done
}

fn toggle_label_of(child: &ChildIssue) -> String {
    let key = key_of(child.number);
    if child.status == StatusId::Done {
        return format!("Reopen {key}");
    }
    format!("Mark {key} as done")
}

fn assignee_of(child: &ChildIssue) -> Option<Person> {
    let assignee_id = child.assignee_id?;
    Some(person_of(assignee_id))
}

fn title_look_of(status: StatusId) -> Look {
    let is_done = status == StatusId::Done;
    let done_look = is_done.then(|| {
        Look::new()
            .text_color(theme().muted_foreground)
            .line_through()
    });
    let done_looks = done_look.unwrap_or_default();
    cn([
        Look::new()
            .min_w_0()
            .flex_1()
            .truncate()
            .text_size(px(13.0)),
        done_looks,
    ])
}

fn trimmed_of(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.to_string()
}

fn child_number_of(child: &ChildIssue) -> u32 {
    child.number
}

fn done_count_of(items: &[ChildIssue]) -> usize {
    let done = items.iter().filter(|child| child.status == StatusId::Done);
    done.count()
}

fn toggled_children(items: &[ChildIssue], number: u32) -> Vec<ChildIssue> {
    let mut next = items.to_vec();
    let found = next.iter_mut().find(|child| child.number == number);
    if let Some(child) = found {
        child.status = next_status_of(child.status);
    }
    next
}

struct ChildRow {
    key: Key,
    child: ChildIssue,
    presence: PresenceRow,
    on_toggle: EventHandler<u32>,
}

component!(ChildRow);

impl ChildRow {
    #[track_caller]
    pub fn new(child: ChildIssue, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            child,
            presence,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(u32) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ChildRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            child,
            presence,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let number = child.number;
        let key = key_of(number);
        let status = child.status;
        let status_name = status_of(status).name;
        let assignee = assignee_of(&child);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().h_9().items_center().gap_2p5().px_1p5())
                    .child(
                        html::button()
                            .look(
                                Look::new()
                                    .flex()
                                    .size_6()
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_md)
                                    .hover(|look| look.bg(theme().foreground.opacity(0.05)))
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                            )
                            .aria_label(toggle_label_of(&child))
                            .on_click(move |_| on_toggle.call(number))
                            .child(Swap::new().swap_key(status.value()).content({
                                let status = status.clone();
                                move || StatusGlyph::new(status)
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w(rems(3.5))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(key),
                    )
                    .child(div().look(title_look_of(status)).child(child.title.clone()))
                    .child(div().look(Look::new().sr_only()).child(status_name))
                    .when_some(assignee, |parent, person| {
                        parent.child(PersonAvatar::new(person).look(Look::new().mr_1()))
                    }),
            )
            .carried(presence)
    }
}

struct ChildList {
    key: Key,
    items: Vec<ChildIssue>,
    on_toggle: EventHandler<u32>,
}

component!(ChildList);

impl ChildList {
    #[track_caller]
    pub fn new(items: Vec<ChildIssue>) -> Self {
        Self {
            key: Key::here(),
            items,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(u32) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ChildList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items, on_toggle, ..
        } = self;

        let list = use_presence_list(window, cx, &items, child_number_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .children_look(|look| {
                        look.not_last(|look| {
                            look.border_b(theme().hairline).border_color(theme().border)
                        })
                    })
                    .overflow_hidden()
                    .rounded(theme().radius_lg),
            )
            .role(Role::List)
            .children(rows.into_iter().map(|row| {
                ChildRow::new(row.item, row.presence)
                    .key(row.key.to_string())
                    .on_toggle({
                        let on_toggle = on_toggle.clone();
                        move |event| on_toggle.call(event)
                    })
            }))
    }
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

pub struct ChildIssues {
    key: Key,
    items: Vec<ChildIssue>,
    next_number: u32,
    on_change: EventHandler<Vec<ChildIssue>>,
}

component!(ChildIssues);

#[allow(dead_code)]
impl ChildIssues {
    #[track_caller]
    pub fn new(items: Vec<ChildIssue>) -> Self {
        Self {
            key: Key::here(),
            items,
            next_number: 0,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn next_number(mut self, next_number: u32) -> Self {
        self.next_number = next_number;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Vec<ChildIssue>) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ChildIssues {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
            next_number,
            on_change,
            ..
        } = self;

        let is_adding = use_signal(window, cx, || false);
        let title = use_signal(window, cx, String::new);
        let done_count = done_count_of(&items);
        let total = items.len();
        let has_items = total > 0;
        let done_value = done_count as f64;
        let total_value = total as f64;
        let toggle_items = items.clone();
        let add_items = items.clone();
        let toggle = {
            let on_change = on_change.clone();
            move |number: u32| {
                let next = toggled_children(&toggle_items, number);
                on_change.call(next);
            }
        };
        let add = {
            let title = title.clone();
            move || {
                let trimmed = trimmed_of(&title.peek());
                if trimmed.is_empty() {
                    return;
                }
                let child = ChildIssue {
                    number: next_number,
                    title: trimmed,
                    status: StatusId::Todo,
                    assignee_id: None,
                };
                let mut next = add_items.clone();
                next.push(child);
                on_change.call(next);
                title.set(String::new());
            }
        };
        let stop_adding = {
            let is_adding = is_adding.clone();
            let title = title.clone();
            move || {
                is_adding.set(false);
                title.set(String::new());
            }
        };
        let handle_key_down = {
            let stop_adding = stop_adding.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    prevent_default();
                    add();
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    stop_propagation();
                    stop_adding();
                }
            }
        };
        let handle_blur = {
            let title = title.clone();
            move |_: ()| {
                let trimmed = trimmed_of(&title.peek());
                let is_empty = trimmed.is_empty();
                if is_empty {
                    stop_adding();
                }
            }
        };
        let add_button_look = cn([
            add_row_look(),
            Look::new()
                .cursor_pointer()
                .hover(|look| {
                    look.border_color(theme().foreground.opacity(0.35))
                        .text_color(theme().foreground)
                })
                .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
        ]);
        let adding_look = cn([
            add_row_look(),
            Look::new()
                .border_color(theme().foreground.opacity(0.35))
                .text_color(theme().foreground),
        ]);
        div()
            .look(Look::new())
            .role(Role::Region)
            .aria_label("Child issues")
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Child issues"),
                    )
                    .when(has_items, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(ProgressRing::new().done(done_count).total(total))
                                .child(
                                    div()
                                        .look(Look::new().flex())
                                        .data("aria-hidden", true)
                                        .child(MotionNumber::new().value(done_value))
                                        .child("/")
                                        .child(MotionNumber::new().value(total_value)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().sr_only())
                                        .child(format!("{done_count} of {total} done")),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().mt_2().flex().flex_col().gap_2())
                    .when(has_items, |parent| {
                        parent.child(ChildList::new(items).on_toggle(toggle))
                    })
                    .when(!is_adding(), |parent| {
                        parent.child(
                            html::button()
                                .look(add_button_look)
                                .on_click({
                                    let is_adding = is_adding.clone();
                                    move |_| is_adding.set(true)
                                })
                                .child(PlusIcon::new().look(Look::new().size_4()))
                                .child("Add child issue"),
                        )
                    })
                    .when(is_adding(), |parent| {
                        parent.child(
                            div()
                                .look(adding_look)
                                .child(StatusGlyph::new(StatusId::Todo))
                                .child(
                                    html::input()
                                        .look(title_input_look())
                                        .value(title.to_string())
                                        .on_input(move |event| title.set(event.value()))
                                        .on_key_down(handle_key_down)
                                        .on_blur(handle_blur)
                                        .on_mounted(focus_mounted)
                                        .aria_label("Child issue title")
                                        .placeholder("Child issue title, then Enter"),
                                ),
                        )
                    }),
            )
    }
}
