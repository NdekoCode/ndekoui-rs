pub mod data;
pub mod motion_parts;
pub mod notice;

use std::collections::HashMap;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::RotateCcwIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::{
    NOTICES, NoticeData, SOURCES, Source, SourceId, SourceState, TEAM_NAME, WORKING_DURATION_MS,
};
use self::motion_parts::{Swap, fade_presence};
use self::notice::{Notice, NoticePhase};

const SOURCES_ANCHOR: &str = "sources";

type Phases = HashMap<&'static str, NoticePhase>;

fn phase_of(phases: &Phases, notice_id: &str) -> NoticePhase {
    let found = phases.get(notice_id);
    let Some(phase) = found else {
        return NoticePhase::Open;
    };
    *phase
}

fn set_phase(phases: Signal<Phases>, notice_id: &'static str, phase: NoticePhase) {
    let phases = phases;
    let mut current = phases.write();
    current.insert(notice_id, phase);
}

fn is_source_resolved(phases: &Phases, source_id: SourceId) -> bool {
    let notice = NOTICES.iter().find(|item| item.source_id == source_id);
    let Some(notice) = notice else {
        return false;
    };
    let phase = phase_of(phases, notice.id);
    phase == NoticePhase::Resolved
}

fn source_state_of(source: &Source, is_resolved: bool) -> SourceState {
    if is_resolved {
        return source.resolved;
    }
    source.open
}

fn notice_key_of(notice: &NoticeData) -> &'static str {
    notice.id
}

fn shown_notices_of(dismissed_ids: &[&'static str]) -> Vec<NoticeData> {
    let mut shown = Vec::new();
    for notice in NOTICES {
        let is_dismissed = dismissed_ids.contains(&notice.id);
        if !is_dismissed {
            shown.push(*notice);
        }
    }
    shown
}

struct NoticesPane {
    key: Key,
    notices: Vec<NoticeData>,
    presence: PresenceRow,
    phases: Phases,
    on_action: EventHandler<&'static str>,
    on_dismiss: EventHandler<&'static str>,
    on_show_dismissed: EventHandler<ClickEvent>,
}

component!(NoticesPane);

impl NoticesPane {
    #[track_caller]
    pub fn new(notices: Vec<NoticeData>, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            notices,
            presence,
            phases: Default::default(),
            on_action: Callback::new(|_| {}),
            on_dismiss: Callback::new(|_| {}),
            on_show_dismissed: Callback::new(|_| {}),
        }
    }

    pub fn phases(mut self, phases: Phases) -> Self {
        self.phases = phases;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(&'static str) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&'static str) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }

    pub fn on_show_dismissed(mut self, on_show_dismissed: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_show_dismissed = Callback::new(on_show_dismissed);
        self
    }
}

impl RenderOnce for NoticesPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notices,
            presence,
            phases,
            on_action,
            on_dismiss,
            on_show_dismissed,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        let list = use_presence_list(window, cx, &notices, notice_key_of, PresenceMode::Sync);
        let rows = list.rows();
        if notices.is_empty() {
            return div()
                .look(cn([
                    Look::new()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .pb_3(),
                    presence.look(),
                ]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child("No notices, a source that needs you will show one here"),
                )
                .child(
                    Button::new()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |event| on_show_dismissed.call(event))
                        .child(RotateCcwIcon::new())
                        .child("Show dismissed notices"),
                )
                .carried(presence)
                .into_any_element();
        }
        let recovery_href = format!("#{SOURCES_ANCHOR}");
        div()
            .look(presence.look())
            .role(Role::List)
            .aria_label("Notices")
            .children(rows.into_iter().map(|row| {
                Notice::new(row.item, row.presence, phase_of(&phases, row.key))
                    .key(row.key)
                    .recovery_href(recovery_href.clone())
                    .on_action({
                        let on_action = on_action.clone();
                        move |event| on_action.call(event)
                    })
                    .on_dismiss({
                        let on_dismiss = on_dismiss.clone();
                        move |event| on_dismiss.call(event)
                    })
            }))
            .carried(presence)
            .into_any_element()
    }
}

struct SourceRow {
    key: Key,
    source: Source,
    is_resolved: bool,
}

component!(SourceRow);

impl SourceRow {
    #[track_caller]
    pub fn new(source: Source) -> Self {
        Self {
            key: Key::here(),
            source,
            is_resolved: false,
        }
    }

    pub fn is_resolved(mut self, is_resolved: bool) -> Self {
        self.is_resolved = is_resolved;
        self
    }
}

impl RenderOnce for SourceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            source,
            is_resolved,
            ..
        } = self;

        let state = source_state_of(&source, is_resolved);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h(rems(3.5))
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .px_4()
                    .py_3(),
            )
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(source.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(source.detail),
                    ),
            )
            .child(
                Swap::new()
                    .swap_key(state.label)
                    .content(move || Badge::new().variant(state.variant).child(state.label)),
            )
    }
}

pub struct Notifications03 {
    key: Key,
}

component!(Notifications03);
ndekoui_gpui::default_new!(Notifications03);

#[allow(dead_code)]
impl Notifications03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notifications03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dismissed_ids = use_signal(window, cx, Vec::<&'static str>::new);
        let phases = use_signal(window, cx, Phases::new);
        let timeouts = use_timeouts(window, cx);
        let act = {
            let phases = phases.clone();
            move |notice_id: &'static str| {
                set_phase(phases, notice_id, NoticePhase::Working);
                let resolve = {
                    let phases = phases.clone();
                    move || set_phase(phases, notice_id, NoticePhase::Resolved)
                };
                timeouts.schedule(resolve, WORKING_DURATION_MS);
            }
        };
        let dismiss = {
            let dismissed_ids = dismissed_ids.clone();
            move |notice_id: &'static str| {
                let mut ids = dismissed_ids.write();
                ids.push(notice_id);
            }
        };
        let show_dismissed = {
            let dismissed_ids = dismissed_ids.clone();
            move |_: ClickEvent| dismissed_ids.set(Vec::new())
        };
        let shown_notices = shown_notices_of(&dismissed_ids.read());
        let swap = use_swap(window, cx, &shown_notices, |notices: &Vec<NoticeData>| {
            !notices.is_empty()
        });
        let panes = swap.rows();
        let current_phases = phases.read().clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .px_4()
                    .py_8()
                    .sm(|look| look.px_8().py_10()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(42.0)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Imports and sync"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_1()
                                    .text_size(px(13.0)),
                            )
                            .child(format!(
                                "Where {TEAM_NAME} gets its members and its calendar"
                            )),
                    )
                    .child(
                        AnimatedSize::new().look(Look::new().mt_6()).child(
                            div()
                                .look(Look::new().relative())
                                .children(panes.into_iter().map(|pane| {
                                    NoticesPane::new(pane.item, pane.presence)
                                        .key(pane.key.to_string())
                                        .phases(current_phases.clone())
                                        .on_action(act)
                                        .on_dismiss(dismiss)
                                        .on_show_dismissed(show_dismissed)
                                })),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_7())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Sources"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().card)
                                            .ring(theme().hairline, theme().border)
                                            .children_look(|look| {
                                                look.not_last(|look| {
                                                    look.border_b(theme().hairline)
                                                        .border_color(theme().border)
                                                })
                                            })
                                            .mt_3()
                                            .overflow_hidden()
                                            .rounded(theme().radius_xl)
                                            .shadow_css(&[BoxShadow::new(
                                                px(0.0),
                                                px(1.0),
                                                black().opacity(0.04),
                                            )
                                            .blur_radius(px(2.0))]),
                                    )
                                    .role(Role::List)
                                    .children(SOURCES.iter().map(|source| {
                                        SourceRow::new(*source).key(source.name).is_resolved(
                                            is_source_resolved(&current_phases, source.id),
                                        )
                                    })),
                            ),
                    ),
            )
    }
}
