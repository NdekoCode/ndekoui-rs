use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chip::Chip;

use super::data::{
    Incident, IncidentUpdate, LIVE_INCIDENT, PAST_INCIDENTS, UpdateKind, date_label_of, service_of,
};

const fn kind_word_of(kind: UpdateKind) -> &'static str {
    match kind {
        UpdateKind::Investigating => "Investigating",
        UpdateKind::Identified => "Identified",
        UpdateKind::Monitoring => "Monitoring",
        UpdateKind::Resolved => "Resolved",
    }
}

const fn kind_color_of(kind: UpdateKind) -> &'static str {
    match kind {
        UpdateKind::Investigating | UpdateKind::Identified => "var(--warning)",
        UpdateKind::Monitoring => "var(--info)",
        UpdateKind::Resolved => "var(--success)",
    }
}

fn key_of_update(update: &&'static IncidentUpdate) -> UpdateKind {
    update.kind
}

fn newest_first_of(
    incident: &'static Incident,
    updates_out: usize,
) -> Vec<&'static IncidentUpdate> {
    let count = updates_out.min(incident.updates.len());
    let shown = &incident.updates[..count];
    let newest_first = shown.iter().rev();
    newest_first.collect()
}

struct UpdateItem {
    key: Key,
    update: &'static IncidentUpdate,
    is_last: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(UpdateItem);

impl UpdateItem {
    #[track_caller]
    pub fn new(
        update: &'static IncidentUpdate,
        presence: PresenceRow,
        motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            update,
            is_last: false,
            presence,
            motion,
        }
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }
}

impl RenderOnce for UpdateItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            update,
            is_last,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().relative().flex().gap_3().pb_3())
                    .when(!is_last, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().border)
                                        .absolute()
                                        .top_4()
                                        .bottom_0()
                                        .left_1()
                                        .w_px()
                                        .translate_x(relative(-0.5)),
                                )
                                .data("aria-hidden", true),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.25))
                                    .mt_1p5()
                                    .size_2()
                                    .flex_shrink_0()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_2()
                                            .gap_y_1(),
                                    )
                                    .child(
                                        Chip::new()
                                            .color(css_color(kind_color_of(update.kind)))
                                            .child(kind_word_of(update.kind)),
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
                                            .child(format!("{} UTC", update.time)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.625)),
                                    )
                                    .child(update.text),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct IncidentCard {
    key: Key,
    incident: &'static Incident,
    updates_out: usize,
}

component!(IncidentCard);

impl IncidentCard {
    #[track_caller]
    pub fn new(incident: &'static Incident) -> Self {
        Self {
            key: Key::here(),
            incident,
            updates_out: 0,
        }
    }

    pub fn updates_out(mut self, updates_out: usize) -> Self {
        self.updates_out = updates_out;
        self
    }
}

impl RenderOnce for IncidentCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            incident,
            updates_out,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let service = service_of(incident.service_id);
        let date = date_label_of(incident.day);
        let oldest_kind = incident.updates[0].kind;
        let shown = newest_first_of(incident, updates_out);
        let list = use_presence_list(window, cx, &shown, key_of_update, PresenceMode::Sync);
        let rows = list.rows();

        div()
            .look(Look::new().flex().flex_col().gap_3().pb_5())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(incident.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("{} · {date}", service.name)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        UpdateItem::new(row.item, row.presence, row_motion)
                            .key(kind_word_of(row.key))
                            .is_last(row.key == oldest_kind)
                    })),
            )
    }
}

pub struct Incidents {
    key: Key,
    live_updates_out: usize,
}

component!(Incidents);
ndekoui_gpui::default_new!(Incidents);

#[allow(dead_code)]
impl Incidents {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            live_updates_out: 0,
        }
    }

    pub fn live_updates_out(mut self, live_updates_out: usize) -> Self {
        self.live_updates_out = live_updates_out;
        self
    }
}

impl RenderOnce for Incidents {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            live_updates_out, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let has_live = live_updates_out > 0;
        let live = use_presence(window, cx, has_live, row_motion);
        let kept_out = use_hook(window, cx, || CopyValue::new(0_usize));
        if has_live {
            kept_out.set(live_updates_out);
        }
        let shown_out = kept_out.cloned();

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Incidents")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Incidents"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .when(live.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().overflow_hidden(), live.look()]))
                                .child(IncidentCard::new(&LIVE_INCIDENT).updates_out(shown_out))
                                .carried(live),
                        )
                    })
                    .children(PAST_INCIDENTS.iter().map(|incident| {
                        div()
                            .id(incident.title)
                            .child(IncidentCard::new(incident).updates_out(incident.updates.len()))
                    })),
            )
    }
}
