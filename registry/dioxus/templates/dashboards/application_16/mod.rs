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

use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// The width of the `@3xl` container variant: under it the sections live in a sheet.
const SHEET_BELOW_REM: f64 = 48.0;

const MAIN: &str = "bg-background @3xl:hairline-ring @3xl:ring-border flex min-w-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PAIR: &str = "grid gap-4 @3xl/page:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]";

/// Scrolls the page of the block to the card of a section, 16px under the top of the page, or
/// to the top when no card names the section. It takes the block's autoplay mark, the section
/// and the scroll behaviour.
const SCROLL_TO_SECTION: &str = r#"
const [mark, section, behavior] = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
const scroller = root?.querySelector("main > .overflow-y-auto");
if (!scroller) {
  return;
}
const target = root.querySelector(`[data-section="${section}"]`);
if (!target) {
  scroller.scrollTo({ top: 0, behavior });
  return;
}
const scrollerTop = scroller.getBoundingClientRect().top;
const targetTop = target.getBoundingClientRect().top;
const offset = targetTop - scrollerTop + scroller.scrollTop;
const top = Math.max(offset - 16, 0);
scroller.scrollTo({ top, behavior });
"#;

/// Focuses what a selector finds in the block, once the page has drawn the change. It takes the
/// block's autoplay mark and the selector.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

/// Dioxus writes `inert="false"` for `false`, which the browser reads as inert too, so a page
/// that is not inert has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

/// Scrolls the page of the block `mark` names to the card of `section`.
fn scroll_to_section(mark: Option<String>, section: SectionId, behavior: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(SCROLL_TO_SECTION);
    let _ = script.send((mark, section.value(), behavior));
}

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// A marketing dashboard: leads by origin, goals, traffic against the period before, clicks by
/// channel, the conversion funnel, this week's campaigns and a table of every campaign. The
/// period, the sort and the campaign a person finds play as a demonstration until they take
/// over. Nothing calls a network: a real analytics source plugs in at the period and the
/// campaign.
#[component]
pub fn Application16() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let narrow = use_is_narrow(SHEET_BELOW_REM);
    let mut active_id = use_signal(|| SectionId::Overview);
    let should_reduce_motion = use_prefers_reduced_motion();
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
    let mount = move |event: MountedEvent| {
        session.on_mounted(event.clone());
        narrow.on_mounted(event);
    };
    let open_sidebar = move |()| {
        session.act(MarketingAction::Sidebar(true));
        focus_later(session.mark(), "[data-sheet-close=\"sections\"]");
    };
    let close_sidebar = move |()| {
        session.act(MarketingAction::Sidebar(false));
        focus_later(session.mark(), "[data-menu-open]");
    };
    let navigate = move |id: SectionId| {
        active_id.set(id);
        let behavior = scroll_behavior_of(should_reduce_motion());
        scroll_to_section(session.mark(), id, behavior);
        if is_sheet_shown {
            close_sidebar(());
        }
    };
    let change_period = move |period: PeriodId| session.act(MarketingAction::PeriodSet(period));
    let sort_by = move |key: SortKey| session.act(MarketingAction::Sorted(key));
    let select_campaign = move |id: &'static str| {
        let is_selected = selected_id == Some(id);
        if is_selected {
            session.act(MarketingAction::CampaignSelected(None));
            return;
        }
        session.act(MarketingAction::CampaignSelected(Some(id)));
    };
    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": narrow.mark(),
                onmounted: mount,
                class: "bg-sidebar text-foreground @container min-h-dvh w-full",
                div { class: "relative flex h-dvh min-h-[40rem] overflow-hidden",
                    div {
                        inert: page_inert,
                        class: "flex min-w-0 flex-1 @3xl:p-2",
                        aside {
                            "aria-label": "Sections",
                            class: "hidden w-56 shrink-0 pe-2 @3xl:flex",
                            if !is_narrow {
                                AppSidebar {
                                    active_id: active_id(),
                                    is_shown: is_in_view,
                                    on_navigate: navigate,
                                }
                            }
                        }
                        main { class: MAIN,
                            PageHeader {
                                period: state.period,
                                can_replay,
                                on_period_change: change_period,
                                on_replay: move |()| session.restart(),
                                on_open_menu: open_sidebar,
                            }
                            div { class: "@container/page min-h-0 flex-1 overflow-y-auto",
                                Settle {
                                    is_shown: is_in_view,
                                    class: "mx-auto flex w-full max-w-6xl flex-col gap-4 px-3 pt-1 pb-6",
                                    div { class: PAIR,
                                        SettleItem { class: "min-w-0",
                                            LeadSplit { data }
                                        }
                                        SettleItem { class: "min-w-0",
                                            GoalMeters { data }
                                        }
                                    }
                                    SettleItem {
                                        TrafficLine { data }
                                    }
                                    div { class: PAIR,
                                        SettleItem { class: "min-w-0",
                                            ChannelBars { data }
                                        }
                                        SettleItem { class: "min-w-0",
                                            ConversionFunnel { data }
                                        }
                                    }
                                    SettleItem {
                                        WeekStrip {
                                            selected_id,
                                            pressed,
                                            on_select: select_campaign,
                                        }
                                    }
                                    SettleItem {
                                        CampaignTable {
                                            data,
                                            sort_key: state.sort_key,
                                            sort_direction: state.sort_direction,
                                            selected_id,
                                            pressed,
                                            on_sort: sort_by,
                                            on_select: select_campaign,
                                        }
                                    }
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "sections",
                        label: "Sections of the dashboard",
                        close_label: "Close the sections",
                        side: InlineSheetSide::Start,
                        is_open: is_sheet_shown,
                        class: "@3xl:hidden",
                        panel_class: "bg-sidebar gap-1 p-3",
                        on_close: close_sidebar,
                        if is_narrow {
                            AppSidebar {
                                active_id: active_id(),
                                is_shown: is_in_view,
                                on_navigate: navigate,
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
