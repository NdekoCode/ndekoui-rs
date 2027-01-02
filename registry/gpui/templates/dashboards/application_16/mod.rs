pub mod app_sidebar;
pub mod campaign_sort;
pub mod campaign_table;
pub mod channel_bars;
pub mod chart_card;
pub mod chart_math;
pub mod conversion_funnel;
pub mod data;
pub mod format;
pub mod goal_meters;
pub mod lead_split;
pub mod morph_path;
pub mod page_header;
pub mod period_data;
pub mod roving;
pub mod session;
pub mod traffic_line;
pub mod use_reading;
pub mod week_strip;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::settle::{Settle, SettleItem};

use self::app_sidebar::AppSidebar;
use self::campaign_sort::SortKey;
use self::campaign_table::CampaignTable;
use self::channel_bars::ChannelBars;
use self::conversion_funnel::ConversionFunnel;
use self::data::{PeriodId, SectionId};
use self::goal_meters::GoalMeters;
use self::lead_split::LeadSplit;
use self::page_header::PageHeader;
use self::period_data::data_of;
use self::session::{LOOP_AFTER_MS, MarketingAction, initial, reducer, resting, script};
use self::traffic_line::TrafficLine;
use self::week_strip::WeekStrip;

const SHEET_BELOW_REM: f64 = 48.0;

const SECTION_GAP_PX: f64 = 16.0;

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container(px(768.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn pair_look() -> Look {
    Look::new()
        .grid()
        .gap_4()
        .at_container_named("page", px(768.0), |look| {
            look.grid_columns(&[Track::Fr(3.0), Track::Fr(2.0)])
        })
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn scroll_to_section(section: SectionId, glides: bool) {
    if section == SectionId::Overview {
        page::scroll_around_to("[data-section]", 0.0, glides);
        return;
    }
    let target = format!("[data-section=\"{}\"]", section.value());
    page::start_on(&target, SECTION_GAP_PX, glides);
}

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

pub struct Application16 {
    key: Key,
}

component!(Application16);
ndekoui_gpui::default_new!(Application16);

#[allow(dead_code)]
impl Application16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let narrow = use_is_narrow(window, cx, SHEET_BELOW_REM);
        let active_id = use_signal(window, cx, || SectionId::Overview);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let state = session.state();
        let pressed = session.pressed();
        let is_in_view = session.is_in_view();
        let is_autoplaying = session.is_autoplaying();
        let is_narrow = narrow.is_narrow();
        let is_sheet_shown = is_narrow && state.is_sidebar_open;
        let page_inert = inert_of(is_sheet_shown);
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let data = data_of(state.period);
        let selected_id = state.campaign_id;
        let open_sidebar = move |()| {
            session.act(MarketingAction::Sidebar(true));
            focus_later("[data-sheet-close=\"sections\"]");
        };
        let close_sidebar = move |()| {
            session.act(MarketingAction::Sidebar(false));
            focus_later("[data-menu-open]");
        };
        let navigate = {
            let close_sidebar = close_sidebar.clone();
            let is_sheet_shown = is_sheet_shown.clone();
            move |id: SectionId| {
                active_id.set(id);
                let glides = !should_reduce_motion();
                scroll_to_section(id, glides);
                if is_sheet_shown {
                    close_sidebar(());
                }
            }
        };
        let change_period = move |period: PeriodId| session.act(MarketingAction::PeriodSet(period));
        let sort_by = move |key: SortKey| session.act(MarketingAction::Sorted(key));
        let select_campaign = {
            let selected_id = selected_id.clone();
            move |id: &'static str| {
                let is_selected = selected_id == Some(id);
                if is_selected {
                    session.act(MarketingAction::CampaignSelected(None));
                    return;
                }
                session.act(MarketingAction::CampaignSelected(Some(id)));
            }
        };
        ClockGate::new().is_active(is_in_view).child(
            html::tag()
                .look(
                    Look::new()
                        .bg(theme().sidebar)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .flex()
                                .h(vh(100.0))
                                .min_h(rems(40.0))
                                .overflow_hidden(),
                        )
                        .child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_w_0()
                                        .flex_1()
                                        .at_container(px(768.0), |look| look.p_2()),
                                )
                                .inert(page_inert.is_some())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .w_56()
                                                .flex_shrink_0()
                                                .pr_2()
                                                .at_container(px(768.0), |look| look.flex()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Sections")
                                        .when(!is_narrow, |parent| {
                                            parent.child(
                                                AppSidebar::new(active_id())
                                                    .is_shown(is_in_view)
                                                    .on_navigate(navigate),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .look(main_look())
                                        .role(Role::Main)
                                        .child(
                                            PageHeader::new(state.period)
                                                .can_replay(can_replay)
                                                .on_period_change(change_period)
                                                .on_replay(move |()| session.restart())
                                                .on_open_menu(open_sidebar),
                                        )
                                        .child(
                                            html::tag()
                                                .data("report-scroll", true)
                                                .look(
                                                    Look::new()
                                                        .container_named("page")
                                                        .min_h_0()
                                                        .flex_1()
                                                        .overflow_y_scroll(),
                                                )
                                                .child(
                                                    Settle::new()
                                                        .look(
                                                            Look::new()
                                                                .mx_auto()
                                                                .flex()
                                                                .w_full()
                                                                .max_w(rems(72.0))
                                                                .flex_col()
                                                                .gap_4()
                                                                .px_3()
                                                                .pt_1()
                                                                .pb_6(),
                                                        )
                                                        .is_shown(is_in_view)
                                                        .child(
                                                            div()
                                                                .look(pair_look())
                                                                .child(
                                                                    SettleItem::new()
                                                                        .look(Look::new().min_w_0())
                                                                        .child(LeadSplit::new(
                                                                            data,
                                                                        )),
                                                                )
                                                                .child(
                                                                    SettleItem::new()
                                                                        .look(Look::new().min_w_0())
                                                                        .child(GoalMeters::new(
                                                                            data,
                                                                        )),
                                                                ),
                                                        )
                                                        .child(
                                                            SettleItem::new()
                                                                .child(TrafficLine::new(data)),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(pair_look())
                                                                .child(
                                                                    SettleItem::new()
                                                                        .look(Look::new().min_w_0())
                                                                        .child(ChannelBars::new(
                                                                            data,
                                                                        )),
                                                                )
                                                                .child(
                                                                    SettleItem::new()
                                                                        .look(Look::new().min_w_0())
                                                                        .child(
                                                                            ConversionFunnel::new(
                                                                                data,
                                                                            ),
                                                                        ),
                                                                ),
                                                        )
                                                        .child(
                                                            SettleItem::new().child(
                                                                WeekStrip::new()
                                                                    .when_some(
                                                                        selected_id,
                                                                        |parent, selected_id| {
                                                                            parent.selected_id(
                                                                                selected_id,
                                                                            )
                                                                        },
                                                                    )
                                                                    .when_some(
                                                                        pressed,
                                                                        |parent, pressed| {
                                                                            parent.pressed(pressed)
                                                                        },
                                                                    )
                                                                    .on_select(select_campaign),
                                                            ),
                                                        )
                                                        .child(
                                                            SettleItem::new().child(
                                                                CampaignTable::new(
                                                                    data,
                                                                    state.sort_key,
                                                                    state.sort_direction,
                                                                )
                                                                .when_some(
                                                                    selected_id,
                                                                    |parent, selected_id| {
                                                                        parent.selected_id(
                                                                            selected_id,
                                                                        )
                                                                    },
                                                                )
                                                                .when_some(
                                                                    pressed,
                                                                    |parent, pressed| {
                                                                        parent.pressed(pressed)
                                                                    },
                                                                )
                                                                .on_sort(sort_by)
                                                                .on_select(select_campaign),
                                                            ),
                                                        ),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                                .name("sections")
                                .label("Sections of the dashboard")
                                .close_label("Close the sections")
                                .side(InlineSheetSide::Start)
                                .is_open(is_sheet_shown)
                                .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                                .on_close(close_sidebar)
                                .when(is_narrow, |parent| {
                                    parent.child(
                                        AppSidebar::new(active_id())
                                            .is_shown(is_in_view)
                                            .on_navigate(navigate),
                                    )
                                }),
                        )
                        .child(LiveRegion::new().message(message)),
                )
                .child(session.probe())
                .child(narrow.probe()),
        )
    }
}
