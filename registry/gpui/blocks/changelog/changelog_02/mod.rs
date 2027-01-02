pub mod data;
pub mod entry_row;
pub mod filters;
pub mod groups;
pub mod hash;
pub mod month_nav;
pub mod session;
pub mod use_month_spy;

use gpui::{Role, ScrollEvent};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::motion::{PresenceMode, use_presence_list};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{ENTRIES, Entry, SECTION, TypeFilter};
use self::entry_row::EntryRow;
use self::filters::TypeFilters;
use self::groups::{MonthGroup, entry_count_of, groups_of};
use self::hash::{link_of, use_linked_entry};
use self::month_nav::MonthNav;
use self::session::{
    COPIED_MS, LOOP_AFTER_MS, LogAction, initial, month_key_of, reducer, resting, script,
};
use self::use_month_spy::use_month_spy;

const HEADING_HEIGHT_PX: f64 = 56.0;

fn frame_look() -> Look {
    Look::new()
        .relative()
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .px_4()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .at_container(px(672.0), |look| look.px_8())
}

fn heading_look() -> Look {
    Look::new()
        .bg(theme().background)
        .sticky()
        .top_0()
        .z(10)
        .flex()
        .items_baseline()
        .gap_2()
        .py_3()
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn offset_of(jump_key: &str) -> f64 {
    if jump_key.starts_with("entry-") {
        return HEADING_HEIGHT_PX;
    }
    0.0
}

fn months_key_of(groups: &[MonthGroup]) -> String {
    let ids: Vec<&str> = groups.iter().map(|group| group.id).collect();
    ids.join(",")
}

fn first_id_of(groups: &[MonthGroup]) -> Option<String> {
    let first = groups.first();
    first.map(|group| group.id.to_string())
}

fn line_of(copied_id: Option<&'static str>, shown_count: usize) -> String {
    if copied_id.is_some() {
        return "Link copied".to_string();
    }
    let count = count_of(shown_count, "update", None);
    format!("{count} shown")
}

fn scroll_frame_to(jump_key: String, should_reduce_motion: bool) {
    let offset = offset_of(&jump_key);
    let behavior = scroll_behavior_of(should_reduce_motion);
    scroll_frame_to_script(&jump_key, offset, behavior);
}

struct MonthSection {
    key: Key,
    group: MonthGroup,
    open_ids: Vec<&'static str>,
    copied_id: Option<&'static str>,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
    on_copy: EventHandler<&'static str>,
}

component!(MonthSection);

impl MonthSection {
    #[track_caller]
    pub fn new(group: MonthGroup, open_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            group,
            open_ids,
            copied_id: None,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
            on_copy: Callback::new(|_| {}),
        }
    }

    pub fn copied_id(mut self, copied_id: &'static str) -> Self {
        self.copied_id = Some(copied_id);
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(&'static str) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }
}

impl RenderOnce for MonthSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group,
            open_ids,
            copied_id,
            pressed,
            on_toggle,
            on_copy,
            ..
        } = self;

        let list = use_presence_list(
            window,
            cx,
            &group.entries,
            |entry: &Entry| entry.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let heading_id = format!("{}-heading", group.id);
        let month_key = month_key_of(group.id);
        let count = count_of(group.entries.len(), "update", None);
        html::tag()
            .data(format!("month={}", group.id), true)
            .data(format!("anchor={month_key}"), true)
            .child(
                div()
                    .look(heading_look())
                    .child(page::name_place(heading_id))
                    .child(group.label.clone())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL)
                                    .tabular(),
                            )
                            .child(count),
                    ),
            )
            .child(
                div()
                    .look(Look::new())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        EntryRow::new(row.item, row.presence)
                            .key(row.key)
                            .is_open(open_ids.contains(&row.key))
                            .is_copied(copied_id == Some(row.key))
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            })
                            .on_copy({
                                let on_copy = on_copy.clone();
                                move |event| on_copy.call(event)
                            })
                    })),
            )
    }
}

pub struct Changelog02 {
    key: Key,
}

component!(Changelog02);
ndekoui_gpui::default_new!(Changelog02);

#[allow(dead_code)]
impl Changelog02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Changelog02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let linked_from_address = use_linked_entry(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let groups = groups_of(state.filter);
        let months_key = months_key_of(&groups);
        let spied_id = use_month_spy(window, cx, months_key);
        let first_id = first_id_of(&groups);
        let active_id = spied_id.or(first_id);
        let shown_count = entry_count_of(&groups);
        let copied_id = state.copied_id;
        let line = line_of(copied_id, shown_count);
        let message = spoken_unless(is_autoplaying, &line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_empty = groups.is_empty();
        let copied_memo = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().copied_id
        });
        use_reactive_effect(window, cx, (linked_from_address,), {
            let session = session.clone();
            move |(linked,)| {
                let Some(id) = linked else {
                    return;
                };
                session.take_over();
                session.act(LogAction::Linked { id });
            }
        });
        let is_still = should_reduce_motion();
        use_reactive_effect(
            window,
            cx,
            (state.jump_key.clone(), state.jump_request, is_still),
            move |(jump_key, jump_request, is_still)| {
                if jump_request == 0 {
                    return;
                }
                let Some(jump_key) = jump_key else {
                    return;
                };
                scroll_frame_to(jump_key, is_still);
            },
        );
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                let copied = copied_memo();
                if copied.is_none() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let session = session.clone();
                        move || session.act(LogAction::CopyCleared)
                    },
                    COPIED_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let copy_link = {
            let session = session.clone();
            move |entry_id: &'static str| {
                spawn({
                    let session = session.clone();
                    async move {
                        let Some(link) = link_of(entry_id).await else {
                            return;
                        };
                        let has_written = write_text(link).await;
                        if !has_written {
                            return;
                        }
                        session.act(LogAction::Copied { id: entry_id });
                    }
                });
            }
        };
        let yield_to_wheel = {
            let session = session.clone();
            move |_: ScrollEvent| {
                if is_autoplaying {
                    session.take_over();
                }
            }
        };
        let replay = {
            let session = session.clone();
            move |_| {
                scroll_frame_top_script();
                session.restart();
            }
        };
        let show_all = {
            let session = session.clone();
            move |_| {
                let filter = TypeFilter::All;
                session.act(LogAction::FilterPicked { filter });
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(34.0))
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex_shrink_0()
                            .px_4()
                            .pt_6()
                            .pb_3()
                            .at_container(px(672.0), |look| look.px_8().pt_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .w_full()
                                    .max_w(rems(48.0))
                                    .flex_col()
                                    .gap_4(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_start().justify_between().gap_3(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child(SECTION.title),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_size(px(13.0)),
                                                    )
                                                    .child(SECTION.description),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().flex_shrink_0().items_center().gap_2(),
                                            )
                                            .child(
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay(replay)
                                                    .label("Replay"),
                                            )
                                            .child(
                                                Badge::new()
                                                    .variant(BadgeVariant::Secondary)
                                                    .child(SECTION.badge),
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
                                            .justify_between()
                                            .gap_3(),
                                    )
                                    .child(
                                        TypeFilters::new(state.filter)
                                            .when_some(
                                                pressed,
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .on_pick({
                                                let session = session.clone();
                                                move |filter: TypeFilter| {
                                                    session.act(LogAction::FilterPicked { filter })
                                                }
                                            }),
                                    )
                                    .child(
                                        MonthNav::new(groups.clone())
                                            .when_some(
                                                active_id,
                                                |parent, active_id| parent.active_id(active_id),
                                            )
                                            .when_some(
                                                pressed,
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .on_jump({
                                                let session = session.clone();
                                                move |month_id: &'static str| {
                                                    let key = month_key_of(month_id);
                                                    session.act(LogAction::Jumped { key });
                                                }
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(frame_look())
                    .on_wheel(yield_to_wheel)
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("Release notes")
                    .child(
                        div()
                            .look(Look::new().mx_auto().max_w(rems(48.0)).pb_16())
                            .children(
                                groups
                                    .iter()
                                    .map(|group| {
                                        MonthSection::new(group.clone(), state.open_ids.clone())
                                            .key(group.id)
                                            .when_some(
                                                copied_id,
                                                |parent, copied_id| parent.copied_id(copied_id),
                                            )
                                            .when_some(
                                                pressed,
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .on_toggle({
                                                let session = session.clone();
                                                move |id: &'static str| {
                                                    session.act(LogAction::Toggled { id })
                                                }
                                            })
                                            .on_copy(copy_link)
                                    }),
                            )
                            .when(
                                is_empty,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new().flex().flex_col().items_start().gap_3().py_8(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_sm()
                                                                .line_height(rems(1.25)),
                                                        )
                                                        .child(
                                                            format!(
                                                                "No updates of this kind yet, out of {} in all.", ENTRIES
                                                                .len()
                                                            ),
                                                        ),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Outline)
                                                        .on_click(show_all)
                                                        .child("Show every update"),
                                                ),
                                        )
                                },
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
    }
}

fn scroll_frame_to_script(jump_key: &str, offset: f64, behavior: &str) {
    let glides = behavior == "smooth";
    page::start_on(&format!("[data-anchor=\"{jump_key}\"]"), offset, glides);
}

fn scroll_frame_top_script() {
    page::scroll_around_to("[data-anchor]", 0.0, false);
}
