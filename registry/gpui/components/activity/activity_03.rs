use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use super::parts::activity_model::{
    ActivityEvent, EventBody, TASK_HISTORY, change_of, comment_of, newest_first,
};
use super::parts::event_parts::{ChangeDetail, sentence_of};
use super::parts::glyphs::PersonAvatar;
use super::parts::motion_parts::height_presence_of;
use super::parts::people::{is_current_user, person_of};
use super::parts::time::{exact_time_of, relative_time_of};

const SHOWN_COUNT: usize = 6;

fn row_button_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_1p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| {
            look.cursor_default()
                .hover(|look| look.bg(transparent_black()))
        })
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn short_name_of(actor_id: &str) -> &'static str {
    if is_current_user(actor_id) {
        return "You";
    }
    person_of(actor_id).first_name
}

fn recent_events() -> Vec<ActivityEvent> {
    let mut newest = newest_first(&TASK_HISTORY);
    newest.truncate(SHOWN_COUNT);
    newest
}

fn toggled_open(current: Option<&'static str>, event_id: &'static str) -> Option<&'static str> {
    let is_open = current == Some(event_id);
    if is_open {
        return None;
    }
    Some(event_id)
}

fn row_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([
            Look::new().rounded(theme().radius_lg),
            Look::new().bg(theme().foreground.opacity(0.03)),
        ]);
    }
    Look::new().rounded(theme().radius_lg)
}

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([chevron_look(), Look::new().rotate(90.0)]);
    }
    chevron_look()
}

struct EventDetail {
    key: Key,
    event: ActivityEvent,
}

component!(EventDetail);

impl EventDetail {
    #[track_caller]
    pub fn new(event: ActivityEvent) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderOnce for EventDetail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { event, .. } = self;

        let detail = change_of(&event);
        let comment = comment_of(&event);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .pl_7()
                    .pr_2()
                    .pb_2p5(),
            )
            .when_some(detail, |parent, change| {
                parent.child(ChangeDetail::new(change))
            })
            .when_some(comment, |parent, body| {
                parent.child(
                    div()
                        .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                        .child(body),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(exact_time_of(event.at)),
            )
    }
}

struct CompactRow {
    key: Key,
    event: ActivityEvent,
    open_id: Signal<Option<&'static str>>,
}

component!(CompactRow);

impl CompactRow {
    #[track_caller]
    pub fn new(event: ActivityEvent, open_id: Signal<Option<&'static str>>) -> Self {
        Self {
            key: Key::here(),
            event,
            open_id,
        }
    }
}

impl RenderOnce for CompactRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { event, open_id, .. } = self;

        let open_id = open_id;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let is_created = matches!(event.body, EventBody::Created);
        let is_expandable = !is_created;
        let is_open = open_id() == Some(event.id);
        let detail = use_presence(window, cx, is_open, motion);
        let toggle = {
            let event = event.clone();
            move |_| {
                let next = toggled_open(*open_id.peek(), event.id);
                open_id.set(next);
            }
        };
        div()
            .look(row_look_of(is_open))
            .child(
                html::button()
                    .look(row_button_look())
                    .aria_expanded(is_open)
                    .disabled(is_created)
                    .on_click(toggle)
                    .child(
                        PersonAvatar::new(person_of(event.actor_id))
                            .look(Look::new().size_4().text_size(px(8.0))),
                    )
                    .child(
                        html::sentence()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(short_name_of(event.actor_id)),
                            )
                            .child(" ")
                            .child(sentence_of(&event)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_size(px(11.0))
                                    .tabular(),
                            )
                            .child(relative_time_of(event.at)),
                    )
                    .when(is_expandable, |parent| {
                        parent.child(ChevronRightIcon::new().look(chevron_look_of(is_open)))
                    }),
            )
            .child(div().when(detail.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), detail.look()]))
                        .child(EventDetail::new(event))
                        .carried(detail),
                )
            }))
    }
}

pub struct Activity03 {
    key: Key,
}

component!(Activity03);
ndekoui_gpui::default_new!(Activity03);

#[allow(dead_code)]
impl Activity03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Activity03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open_id = use_signal(window, cx, || None::<&'static str>);
        let events = recent_events();
        div()
            .look(Look::new().w_full().max_w_72())
            .role(Role::Region)
            .aria_label("Recent activity")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Recent activity"),
            )
            .child(
                div()
                    .look(Look::new().mt_1p5().flex().flex_col().gap_0p5())
                    .role(Role::List)
                    .children(
                        events
                            .into_iter()
                            .map(|event| CompactRow::new(event, open_id).key(event.id)),
                    ),
            )
    }
}
