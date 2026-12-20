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

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::settle::{Settle, SettleItem};

use self::app_sidebar::AppSidebar;
use self::campaign_sort::SortKey;
use self::campaign_table::{CampaignTable, TableSort};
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

const SCROLL_MARGIN_PX: f64 = 16.0;

const SHEET_CLOSE: &str = "[data-sheet-close=\"sections\"]";

const MENU_OPEN: &str = "[data-menu-open]";

const MAIN: &str = "bg-background @3xl:hairline-ring @3xl:ring-border flex min-w-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PAIR: &str = "grid gap-4 @3xl/page:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]";

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the page, once the page has drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// Scrolls the page to the card of `id`, or to the top when the section has no card of its own.
fn scroll_to_section(
    root: NodeRef<Div>,
    scroller: NodeRef<Div>,
    id: SectionId,
    should_reduce_motion: bool,
) {
    let Some(scroller) = scroller.get_untracked() else {
        return;
    };
    let options = ScrollToOptions::new();
    let behavior = scroll_behavior_of(should_reduce_motion);
    options.set_behavior(behavior);
    let selector = format!("[data-section=\"{}\"]", id.value());
    let page = root.get_untracked();
    let found = page.and_then(|page| page.query_selector(&selector).ok().flatten());
    let Some(target) = found else {
        options.set_top(0.0);
        scroller.scroll_to_with_scroll_to_options(&options);
        return;
    };
    let scroller_top = scroller.get_bounding_client_rect().top();
    let target_top = target.get_bounding_client_rect().top();
    let scrolled = f64::from(scroller.scroll_top());
    let offset = target_top - scroller_top + scrolled;
    let lifted = offset - SCROLL_MARGIN_PX;
    let top = lifted.max(0.0);
    options.set_top(top);
    scroller.scroll_to_with_scroll_to_options(&options);
}

/// A marketing dashboard: leads by origin, goals, traffic against the period before, clicks by
/// channel, the conversion funnel, the campaigns of the week and a sortable table of every
/// campaign. The period, the sort and the selection play on their own until a person takes
/// over; nothing calls a network.
#[component]
pub fn Application16() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let scroller_ref = NodeRef::<Div>::new();
    let active_id = RwSignal::new(SectionId::Overview);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_narrow = use_is_narrow(node_ref, SHEET_BELOW_REM);
    let is_sheet_shown = Signal::derive(move || {
        let is_open = state.with(|current| current.is_sidebar_open);
        let is_sheet_width = is_narrow.get();
        is_sheet_width && is_open
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let period = Memo::new(move |_| state.with(|current| current.period));
    let data = Signal::derive(move || data_of(period.get()));
    let sort = Signal::derive(move || {
        state.with(|current| TableSort {
            key: current.sort_key,
            direction: current.sort_direction,
        })
    });
    let selected_id = Signal::derive(move || state.with(|current| current.campaign_id));

    let open_sidebar = Callback::new(move |()| {
        act.run(MarketingAction::Sidebar(true));
        focus_later(node_ref, SHEET_CLOSE);
    });
    let close_sidebar = Callback::new(move |()| {
        act.run(MarketingAction::Sidebar(false));
        focus_later(node_ref, MENU_OPEN);
    });
    let navigate = Callback::new(move |id: SectionId| {
        active_id.set(id);
        let reduce = should_reduce_motion.get_untracked();
        scroll_to_section(node_ref, scroller_ref, id, reduce);
        if is_sheet_shown.get_untracked() {
            close_sidebar.run(());
        }
    });
    let change_period = Callback::new(move |next: PeriodId| {
        act.run(MarketingAction::PeriodSet(next));
    });
    let sort_by = Callback::new(move |key: SortKey| {
        act.run(MarketingAction::Sorted(key));
    });
    let select_campaign = Callback::new(move |id: &'static str| {
        let selected = state.with_untracked(|current| current.campaign_id);
        if selected == Some(id) {
            act.run(MarketingAction::CampaignSelected(None));
            return;
        }
        act.run(MarketingAction::CampaignSelected(Some(id)));
    });

    let wide_sidebar = move || {
        let is_wide = !is_narrow.get();
        is_wide.then(|| {
            view! {
                <AppSidebar active_id=active_id is_shown=is_in_view on_navigate=navigate />
            }
        })
    };
    let sheet_sidebar = move || {
        let is_shown = is_narrow.get();
        is_shown.then(|| {
            view! {
                <AppSidebar active_id=active_id is_shown=is_in_view on_navigate=navigate />
            }
        })
    };
    // Built inside the page's own view, so every card sees the page's context.
    let page = move || {
        view! {
            <Settle
                is_shown=is_in_view
                class="mx-auto flex w-full max-w-6xl flex-col gap-4 px-3 pt-1 pb-6"
            >
                <div class=PAIR>
                    <SettleItem class="min-w-0">
                        <LeadSplit data=data />
                    </SettleItem>
                    <SettleItem class="min-w-0">
                        <GoalMeters data=data />
                    </SettleItem>
                </div>
                <SettleItem>
                    <TrafficLine data=data />
                </SettleItem>
                <div class=PAIR>
                    <SettleItem class="min-w-0">
                        <ChannelBars data=data />
                    </SettleItem>
                    <SettleItem class="min-w-0">
                        <ConversionFunnel data=data />
                    </SettleItem>
                </div>
                <SettleItem>
                    <WeekStrip selected_id=selected_id pressed=pressed on_select=select_campaign />
                </SettleItem>
                <SettleItem>
                    <CampaignTable
                        data=data
                        sort=sort
                        selected_id=selected_id
                        pressed=pressed
                        on_sort=sort_by
                        on_select=select_campaign
                    />
                </SettleItem>
            </Settle>
        }
        .into_any()
    };
    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=node_ref
                class="bg-sidebar text-foreground @container min-h-dvh w-full"
            >
                <div class="relative flex h-dvh min-h-[40rem] overflow-hidden">
                    <div inert=move || is_sheet_shown.get() class="flex min-w-0 flex-1 @3xl:p-2">
                        <aside aria-label="Sections" class="hidden w-56 shrink-0 pe-2 @3xl:flex">
                            {wide_sidebar}
                        </aside>
                        <main class=MAIN>
                            <PageHeader
                                period=period
                                can_replay=can_replay
                                on_period_change=change_period
                                on_replay=session.restart
                                on_open_menu=open_sidebar
                            />
                            <div
                                node_ref=scroller_ref
                                class="@container/page min-h-0 flex-1 overflow-y-auto"
                            >
                                {page}
                            </div>
                        </main>
                    </div>
                    <InlineSheet
                        name="sections"
                        label="Sections of the dashboard"
                        close_label="Close the sections"
                        side=InlineSheetSide::Start
                        is_open=is_sheet_shown
                        class="@3xl:hidden"
                        panel_class="bg-sidebar gap-1 p-3"
                        on_close=close_sidebar
                    >
                        {sheet_sidebar}
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
