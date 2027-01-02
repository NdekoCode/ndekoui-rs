use gpui::Role;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::settle::SettleItem;

use super::data::{FEED_ANCHOR, FEED_SECTION, FeedEvent, GROUP_CARDS, GroupCard};
use super::feed_session::{
    FeedAction, session, shown_events_of, spent_cents_of, your_share_cents_of,
};
use super::money::{CENTS_FORMAT, money_of};
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

fn row_toggle_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .justify_between()
        .gap_6()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn lisbon() -> &'static GroupCard {
    &GROUP_CARDS[0]
}

fn event_id_of(event: &FeedEvent) -> &'static str {
    event.id
}

fn share_cents_of(event: &FeedEvent) -> f64 {
    let amount = f64::from(event.amount_cents);
    let ways = f64::from(event.ways);
    let share = amount / ways;
    share.round()
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new()
}

fn first_name_of(name: &'static str) -> &'static str {
    let mut words = name.split(' ');
    words.next().unwrap_or(name)
}

fn owing_of(name: &&'static str) -> (&'static str, &'static str) {
    let name = *name;
    let first_name = first_name_of(name);
    (name, first_name)
}

struct FeedRow {
    key: Key,
    event: FeedEvent,
    is_open: bool,
    on_toggle: EventHandler<&'static str>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FeedRow);

impl FeedRow {
    #[track_caller]
    pub fn new(event: FeedEvent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            event,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
            presence,
            motion,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for FeedRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            event,
            is_open,
            on_toggle,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let panel_id = use_id(window, cx);
        let id = event.id;
        let turn = chevron_turn_of(is_open);
        let own_chevron_look = cn([chevron_look(), turn]);
        let owed_cents = share_cents_of(&event);
        let owed = money_of(owed_cents);
        let amount_cents = f64::from(event.amount_cents);
        let amount = money_of(amount_cents);
        let owing = event.owing.iter().map(owing_of);
        let owing: Vec<(&'static str, &'static str)> = owing.collect();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        html::button()
                            .look(row_toggle_look())
                            .aria_expanded(is_open)
                            .on_click(move |_| on_toggle.call(id))
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_8())
                                    .seed(event.payer)
                                    .role(Role::Image)
                                    .aria_label(event.payer),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(format!("{} paid", event.payer)),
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
                                            .child(event.place),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_shrink_0()
                                            .flex_col()
                                            .items_end()
                                            .gap_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(amount),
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
                                            .child(format!("{} ways", event.ways)),
                                    ),
                            )
                            .child(ChevronDownIcon::new().look(own_chevron_look)),
                    )
                    .child(
                        Fold::new().open(is_open).id(panel_id).child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .gap_2()
                                        .px_3()
                                        .pl(rems(3.5))
                                        .pb_3(),
                                )
                                .role(Role::List)
                                .children(owing.into_iter().map(|(name, first_name)| {
                                    div()
                                        .id(name)
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.05))
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .rounded_full()
                                                .py_1()
                                                .pl_1()
                                                .pr_2p5()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            Avatar::new()
                                                .look(Look::new().size_5())
                                                .seed(name)
                                                .role(Role::Image)
                                                .aria_label(name),
                                        )
                                        .child(div().child(first_name))
                                        .child(
                                            Badge::new()
                                                .variant(BadgeVariant::Warning)
                                                .child(format!("owes {owed}")),
                                        )
                                })),
                        ),
                    ),
            )
            .carried(presence)
    }
}

pub struct Feed {
    key: Key,
}

component!(Feed);
ndekoui_gpui::default_new!(Feed);

#[allow(dead_code)]
impl Feed {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Feed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let feed = use_session(window, cx, session());
        let kept = use_kept_height(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let state = feed.state();
        let events = shown_events_of(&state);
        let list = use_presence_list(window, cx, &events, event_id_of, PresenceMode::Sync);
        let rows = list.rows();
        let spent_cents = spent_cents_of(&state);
        let spent = f64::from(spent_cents) / 100.0;
        let your_share_cents = your_share_cents_of(&state);
        let your_share = your_share_cents / 100.0;
        let group = lisbon();
        let total_label = FEED_SECTION.total_label.to_lowercase();
        div()
            .look(
                Look::new()
                    .relative()
                    .overflow_x_clip()
                    .px_4()
                    .py_16()
                    .at_container(px(384.0), |look| look.px_6().py_20())
                    .at_container(px(1024.0), |look| look.px_8()),
            )
            .child(page::name_place(FEED_ANCHOR))
            .child(
                PopShape::new(ShapeKind::Square, SeriesSlot::Three).look(
                    Look::new()
                        .top_12()
                        .right_6()
                        .size_10()
                        .rotate(-6.0)
                        .at_container(px(768.0), |look| look.top_20().right_24().size(rems(3.5))),
                ),
            )
            .child(
                Reveal::new()
                    .look(Look::new().mx_auto().max_w(rems(72.0)))
                    .group_look(Look::new().flex().flex_col().gap_8())
                    .child(
                        SettleItem::new()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(FEED_SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(FEED_SECTION.description),
                            ),
                    )
                    .child(
                        SettleItem::new().child(
                            div()
                                .look(cn([
                                    Look::new().min_h(kept.min_height()),
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .grid()
                                        .min_h(rems(34.0))
                                        .gap_2()
                                        .rounded(theme().radius_2xl)
                                        .p_2()
                                        .at_container(px(768.0), |look| {
                                            look.min_h(rems(26.0))
                                                .grid_columns(&[Track::Fr(2.0), Track::Fr(3.0)])
                                                .gap_3()
                                                .p_3()
                                        }),
                                ]))
                                .child(
                                    div()
                                        .look(panel_look())
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_1())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(format!(
                                                            "{}, {total_label}",
                                                            group.name
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_size(rems(2.25))
                                                                .line_height(rems(2.5))
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .tabular(),
                                                        )
                                                        .child(
                                                            MotionNumber::new()
                                                                .value(spent)
                                                                .prefix("$")
                                                                .format(CENTS_FORMAT),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_end()
                                                        .justify_between()
                                                        .gap_3(),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().flex_col().gap_1())
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child(
                                                                    FEED_SECTION.your_share_label,
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_xl()
                                                                        .line_height(rems(1.75))
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        )
                                                                        .tabular(),
                                                                )
                                                                .child(
                                                                    MotionNumber::new()
                                                                        .value(your_share)
                                                                        .prefix("$")
                                                                        .format(CENTS_FORMAT),
                                                                ),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().children_look(
                                                            |look| {
                                                                look.not_first(|look| {
                                                                    look.ml_neg_1p5()
                                                                })
                                                            },
                                                        ))
                                                        .children(group.members.iter().map(
                                                            |member| {
                                                                Avatar::new()
                                                                    .key(*member)
                                                                    .look(
                                                                        Look::new()
                                                                            .ring(
                                                                                px(2.0),
                                                                                theme().card,
                                                                            )
                                                                            .size_7(),
                                                                    )
                                                                    .seed((*member).to_string())
                                                                    .role(Role::Image)
                                                                    .aria_label(
                                                                        (*member).to_string(),
                                                                    )
                                                            },
                                                        )),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(FEED_SECTION.note),
                                        ),
                                )
                                .child(div().look(list_look()).role(Role::List).children(
                                    rows.into_iter().map(|row| {
                                        FeedRow::new(row.item.clone(), row.presence, motion)
                                            .key(row.key)
                                            .is_open(state.open_id == Some(row.key))
                                            .on_toggle(move |id: &'static str| {
                                                feed.act(FeedAction::Toggled { id })
                                            })
                                    }),
                                ))
                                .child(feed.probe())
                                .child(kept.probe()),
                        ),
                    ),
            )
    }
}
