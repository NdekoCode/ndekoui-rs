pub mod cell_states;
pub mod data;
pub mod leads_table;
pub mod session;
pub mod toolbar;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{AGENT, PASS_IDS, lead_of};
use self::leads_table::LeadsTable;
use self::session::{
    LOOP_AFTER_MS, LeadsAction, LeadsState, PAGE_SIZE, TOTAL, enriched_count_of, initial,
    page_count_of, page_rows_of, reducer, resting, result_of, script,
};
use self::toolbar::Toolbar;

const SEARCH_FIELD: &str = "[data-leads-search]";

const SELECT_PAGE: &str = "[data-select-page]";

fn range_line_of(page: usize, shown: usize, total: usize) -> String {
    if total == 0 {
        return String::from("No lead");
    }
    let offset = page * PAGE_SIZE;
    let first = offset + 1;
    let last_offset = shown.saturating_sub(1);
    let last = first + last_offset;
    format!("{first} to {last} of {total}")
}

fn leads_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "lead";
    }
    "leads"
}

fn pass_line_of(state: &LeadsState, enriched: usize) -> String {
    if let Some(id) = state.lit_id {
        let lead = lead_of(id);
        let name = lead.map_or("a lead", |lead| lead.name);
        return format!("Working on {name}");
    }
    if enriched == 0 {
        return String::from("Ready to start");
    }
    if enriched >= PASS_IDS.len() {
        return String::from("Pass finished");
    }
    String::from("Moving to the next lead")
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct AiProduct03 {
    key: Key,
}

component!(AiProduct03);
ndekoui_gpui::default_new!(AiProduct03);

#[allow(dead_code)]
impl AiProduct03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiProduct03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let state = session.state();
        let is_in_view = session.is_in_view();
        let is_autoplaying = session.is_autoplaying();
        let result = result_of(&state);
        let page = state.page;
        let rows = page_rows_of(&result, page);
        let total = result.len();
        let page_count = page_count_of(total);
        let page_number = page + 1;
        let is_first_page = page == 0;
        let is_last_page = page_number >= page_count;
        let previous_page = page.saturating_sub(1);
        let next_page = page + 1;
        let range_line = range_line_of(page, rows.len(), total);
        let enriched = enriched_count_of(&state);
        let pass_line = pass_line_of(&state, enriched);
        let selected_count = state.selected.len();
        let has_selection = selected_count > 0;
        let message = spoken_unless(is_autoplaying, &state.spoken);
        let can_replay = session.is_finished() && !is_autoplaying;
        let agent_color = series_color_of(AGENT.series);
        let act_on_table = move |action: LeadsAction| {
            let clears_filters = action == LeadsAction::FiltersCleared;
            session.act(action);
            if clears_filters {
                focus_later(SEARCH_FIELD);
            }
        };
        let clear_selection = move |_: ClickEvent| {
            session.act(LeadsAction::SelectionCleared);
            focus_later(SELECT_PAGE);
        };
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(rems(52.0))
                    .w_full()
                    .at_container(px(768.0), |look| look.min_h(rems(46.0))),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_4()
                            .p_4()
                            .at_container(px(768.0), |look| look.p_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_3()
                                    .gap_y_2(),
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
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child("Leads"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_x_2()
                                                    .gap_y_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().flex().items_baseline().gap_1(),
                                                    )
                                                    .child(MotionNumber::new().value(total as f64))
                                                    .child(leads_word_of(total)),
                                            )
                                            .child(
                                                Badge::new()
                                                    .variant(BadgeVariant::Secondary)
                                                    .child("Illustrative"),
                                            ),
                                    ),
                            )
                            .child(
                                ReplayButton::new()
                                    .is_shown(can_replay)
                                    .on_replay(move |_| session.restart())
                                    .label("Replay"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_3()
                                    .gap_y_1()
                                    .rounded(theme().radius_lg)
                                    .px_3()
                                    .py_2(),
                            )
                            .role(Role::Region)
                            .aria_label("Agent pass")
                            .child(
                                MeshTile::new()
                                    .seed(AGENT.name)
                                    .color(agent_color)
                                    .size(MeshTileSize::Md),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .gap_1()
                                            .text_size(px(13.0)),
                                    )
                                    .child(format!("{} enriched", AGENT.name))
                                    .child(
                                        MotionNumber::new()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .value(enriched as f64),
                                    )
                                    .child(format!("of {TOTAL} leads")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_auto()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Swap::new()
                                            .swap_key(pass_line.clone())
                                            .content(move || pass_line.clone()),
                                    ),
                            ),
                    )
                    .child(
                        Toolbar::new(state.status, state.owner)
                            .query(state.query.clone())
                            .on_query(move |text: String| {
                                session.act(LeadsAction::QueryTyped(text))
                            })
                            .on_status(move |picked| session.act(LeadsAction::StatusPicked(picked)))
                            .on_owner(move |picked| session.act(LeadsAction::OwnerPicked(picked))),
                    )
                    .child(
                        Fold::new().open(has_selection).child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().tabular())
                                        .child(format!("{selected_count} selected")),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(clear_selection)
                                        .child("Clear selection"),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .container()
                                    .min_h(rems(26.5))
                                    .overflow_hidden()
                                    .rounded(theme().radius_xl)
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .child(
                                LeadsTable::new(rows, state.clone())
                                    .is_active(is_in_view)
                                    .on_action(act_on_table),
                            ),
                    )
                    .child(
                        Pagination::new()
                            .look(Look::new().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(range_line),
                            )
                            .child(
                                PaginationContent::new()
                                    .child(
                                        PaginationItem::new().child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::IconSm)
                                                .aria_label("Go to the previous page")
                                                .disabled(is_first_page)
                                                .focusable_when_disabled(true)
                                                .on_click(move |_| {
                                                    session
                                                        .act(LeadsAction::PageTurned(previous_page))
                                                })
                                                .child(ChevronLeftIcon::new()),
                                        ),
                                    )
                                    .child(
                                        PaginationItem::new().child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .px_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(format!(
                                                    "Page {page_number} of {page_count}"
                                                )),
                                        ),
                                    )
                                    .child(
                                        PaginationItem::new().child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::IconSm)
                                                .aria_label("Go to the next page")
                                                .disabled(is_last_page)
                                                .focusable_when_disabled(true)
                                                .on_click(move |_| {
                                                    session.act(LeadsAction::PageTurned(next_page))
                                                })
                                                .child(ChevronRightIcon::new()),
                                        ),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message.to_string()))
            .child(session.probe())
            .child(kept.probe())
    }
}
