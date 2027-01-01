use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use super::parts::activity_model::{
    ActivityChange, ActivityField, ChangeValue, changed, kind_of_field, set_to,
};
use super::parts::event_parts::{ChangeDetail, EventGlyph, verb_of};
use super::parts::glyphs::{PersonAvatar, PriorityId, StatusId};
use super::parts::motion_parts::Swap;
use super::parts::people::{actor_name_of, person_of};
use super::parts::time::{clock_of, count_label, minutes_between};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChangeEvent {
    id: &'static str,
    actor_id: &'static str,
    at: &'static str,
    change: ActivityChange,
}

#[derive(Clone, Debug, PartialEq)]
struct ChangeRun {
    first: ChangeEvent,
    rest: Vec<ChangeEvent>,
}

const RUN_WINDOW_MINUTES: i64 = 30;

const MORNING: [ChangeEvent; 7] = [
    ChangeEvent {
        id: "m1",
        actor_id: "leo",
        at: "2026-11-05T09:31:00",
        change: changed(
            ActivityField::Estimate,
            ChangeValue::Minutes(240),
            ChangeValue::Minutes(360),
        ),
    },
    ChangeEvent {
        id: "m2",
        actor_id: "leo",
        at: "2026-11-05T09:32:00",
        change: changed(
            ActivityField::Due,
            ChangeValue::Day("2026-11-06"),
            ChangeValue::Day("2026-11-07"),
        ),
    },
    ChangeEvent {
        id: "m3",
        actor_id: "leo",
        at: "2026-11-05T09:36:00",
        change: changed(
            ActivityField::Priority,
            ChangeValue::Priority(PriorityId::Medium),
            ChangeValue::Priority(PriorityId::High),
        ),
    },
    ChangeEvent {
        id: "m4",
        actor_id: "leo",
        at: "2026-11-05T09:40:00",
        change: set_to(ActivityField::Label, ChangeValue::Label("reports")),
    },
    ChangeEvent {
        id: "m5",
        actor_id: "mei",
        at: "2026-11-05T10:05:00",
        change: set_to(ActivityField::Assignee, ChangeValue::Person("tomas")),
    },
    ChangeEvent {
        id: "m6",
        actor_id: "tomas",
        at: "2026-11-05T10:20:00",
        change: changed(
            ActivityField::Status,
            ChangeValue::Status(StatusId::InProgress),
            ChangeValue::Status(StatusId::InReview),
        ),
    },
    ChangeEvent {
        id: "m7",
        actor_id: "tomas",
        at: "2026-11-05T10:22:00",
        change: changed(
            ActivityField::Estimate,
            ChangeValue::Minutes(360),
            ChangeValue::Minutes(300),
        ),
    },
];

fn fold_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_neg_1p5()
        .mt_1()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.04))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn last_of(run: &ChangeRun) -> &ChangeEvent {
    let last = run.rest.last();
    last.unwrap_or(&run.first)
}

fn belongs_to_run(run: &ChangeRun, event: &ChangeEvent) -> bool {
    let last = last_of(run);
    let is_same_actor = last.actor_id == event.actor_id;
    let gap = minutes_between(event.at, last.at);
    let is_close = gap.is_some_and(|gap| gap <= RUN_WINDOW_MINUTES);
    is_same_actor && is_close
}

fn runs_of(events: &[ChangeEvent]) -> Vec<ChangeRun> {
    let mut runs: Vec<ChangeRun> = Vec::new();
    for event in events {
        let last = runs.last_mut();
        let open_run = last.filter(|run| belongs_to_run(run, event));
        if let Some(run) = open_run {
            run.rest.push(*event);
            continue;
        }
        let rest = Vec::new();
        runs.push(ChangeRun {
            first: *event,
            rest,
        });
    }
    runs
}

fn fold_label_of(hidden_count: usize, is_open: bool) -> String {
    if is_open {
        return "Show fewer".to_string();
    }
    let count = count_label(hidden_count, "more change", "more changes");
    format!("Show {count}")
}

fn run_sentence_of(run: &ChangeRun) -> String {
    let count = run.rest.len() + 1;
    if count == 1 {
        let verb = verb_of(run.first.change);
        return verb.to_string();
    }
    let changes = count_label(count, "change", "changes");
    format!("made {changes}")
}

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([chevron_look(), Look::new().rotate(180.0)]);
    }
    chevron_look()
}

struct ChangeLine {
    key: Key,
    event: ChangeEvent,
}

component!(ChangeLine);

impl ChangeLine {
    #[track_caller]
    pub fn new(event: ChangeEvent) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderOnce for ChangeLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { event, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_2p5().py_1())
            .child(EventGlyph::new(kind_of_field(event.change.field)).look(Look::new().size_5()))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(verb_of(event.change)),
            )
            .child(ChangeDetail::new(event.change).look(Look::new().min_w_0()))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .ml_auto()
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(clock_of(event.at)),
            )
    }
}

struct RunBlock {
    key: Key,
    run: ChangeRun,
}

component!(RunBlock);

impl RunBlock {
    #[track_caller]
    pub fn new(run: ChangeRun) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for RunBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        let is_open = use_signal(window, cx, || false);
        let open = is_open();
        let hidden_count = run.rest.len();
        let has_fold = hidden_count > 0;
        let actor_id = run.first.actor_id;
        let sentence = run_sentence_of(&run);
        let label = fold_label_of(hidden_count, open);
        div()
            .look(Look::new().flex().gap_3().py_2p5())
            .child(
                PersonAvatar::new(person_of(actor_id))
                    .look(Look::new().size_7().text_size(px(10.0))),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(actor_name_of(actor_id)),
                            )
                            .child(format!(" {sentence}")),
                    )
                    .child(
                        AnimatedSize::new().look(Look::new().mt_1()).child(
                            div()
                                .look(Look::new())
                                .role(Role::List)
                                .child(ChangeLine::new(run.first))
                                .when(open, |parent| {
                                    parent.children(
                                        run.rest
                                            .into_iter()
                                            .map(|event| ChangeLine::new(event).key(event.id)),
                                    )
                                }),
                        ),
                    )
                    .when(has_fold, |parent| {
                        parent.child(
                            html::button()
                                .look(fold_button_look())
                                .aria_expanded(open)
                                .on_click({
                                    let open = open.clone();
                                    move |_| is_open.set(!open)
                                })
                                .child(ChevronDownIcon::new().look(chevron_look_of(open)))
                                .child(
                                    AnimatedSize::new()
                                        .r#as(AnimatedSizeAs::Span)
                                        .axis(SizeAxis::Width)
                                        .child(
                                            Swap::new()
                                                .swap_key(label.clone())
                                                .content(move || label.clone()),
                                        ),
                                ),
                        )
                    }),
            )
    }
}

pub struct Activity06 {
    key: Key,
}

component!(Activity06);
ndekoui_gpui::default_new!(Activity06);

#[allow(dead_code)]
impl Activity06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Activity06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let runs = runs_of(&MORNING);
        let count = count_label(MORNING.len(), "change", "changes");
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("This morning")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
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
                            .child("This morning"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("{count}, grouped by person")),
                    ),
            )
            .child(
                div().look(Look::new().mt_1()).role(Role::List).children(
                    runs.into_iter()
                        .map(|run| RunBlock::new(run.clone()).key(run.first.id)),
                ),
            )
    }
}
