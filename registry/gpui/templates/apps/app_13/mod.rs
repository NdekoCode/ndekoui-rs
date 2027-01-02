pub mod alerts;
pub mod choice_menu;
pub mod data;
pub mod detail;
pub mod dom;
pub mod fleet_list;
pub mod missions;
pub mod model;
pub mod parts;
pub mod route;
pub mod site_map;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::alerts::Alerts;
use self::data::SITE_NAME;
use self::detail::Detail;
use self::dom::keep_focus;
use self::fleet_list::FleetList;
use self::missions::Missions;
use self::model::{Fleet, Panel};
use self::site_map::SiteMap;

const TICK_MS: u64 = 500;

fn list_side_look() -> Look {
    Look::new()
        .bg(theme().card)
        .min_h_0()
        .flex_1()
        .flex_col()
        .gap_3()
        .rounded_t(theme().radius_xl)
        .p_3()
        .at_container(px(1024.0), |look| {
            look.ring(theme().hairline, theme().border)
                .absolute()
                .top_3()
                .bottom_3()
                .left_3()
                .w_80()
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn detail_side_look() -> Look {
    Look::new()
        .bg(theme().card)
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .rounded_t(theme().radius_xl)
        .at_container(px(1024.0), |look| {
            look.ring(theme().hairline, theme().border)
                .absolute()
                .right_3()
                .top_3()
                .max_h_calc(1.0, px(-24.0))
                .w_72()
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn map_side_look() -> Look {
    Look::new()
        .h(relative(0.38))
        .flex_shrink_0()
        .p_2()
        .at_container(px(1024.0), |look| {
            look.absolute().top_3().bottom_3().left(rems(21.5)).h_auto()
        })
}

fn list_look_of(is_detail_open: bool) -> Look {
    if is_detail_open {
        return Look::new()
            .hidden()
            .at_container(px(1024.0), |look| look.flex());
    }
    Look::new().flex()
}

fn map_look_of(is_detail_open: bool) -> Look {
    if is_detail_open {
        return Look::new().at_container(px(1024.0), |look| look.right(rems(19.5)));
    }
    Look::new().at_container(px(1024.0), |look| look.right_3())
}

fn counted(label: &str, count: usize) -> String {
    if count == 0 {
        return label.to_string();
    }
    format!("{label} {count}")
}

fn panel_segments(waiting: usize, unread: usize) -> Vec<Segment> {
    vec![
        Segment::new("fleet", "Fleet"),
        Segment::new("missions", counted("Missions", waiting)),
        Segment::new("alerts", counted("Alerts", unread)),
    ]
}

fn run_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause the simulation";
    }
    "Resume the simulation"
}

struct TopBar {
    key: Key,
    fleet: Signal<Fleet>,
}

component!(TopBar);

impl TopBar {
    #[track_caller]
    pub fn new(fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            fleet,
        }
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { fleet, .. } = self;

        let fleet = fleet;
        let moving = fleet.read().moving_count();
        let total = fleet.read().vehicles.len();
        let is_running = fleet.read().is_running;
        div()
            .look(
                Look::new()
                    .flex()
                    .h_12()
                    .flex_shrink_0()
                    .items_center()
                    .gap_3()
                    .px_4(),
            )
            .child(
                CompanyMark::new()
                    .look(Look::new().size_6().rounded(theme().radius_md))
                    .seed(SITE_NAME),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(SITE_NAME),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(format!("{moving} of {total} moving")),
            )
            .child(
                Badge::new()
                    .look(Look::new().ml_auto())
                    .variant(BadgeVariant::Secondary)
                    .child("Simulated site"),
            )
            .child(
                Button::new()
                    .look(Look::new().flex_shrink_0())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(run_label_of(is_running))
                    .on_click(move |_| fleet.write().toggle_running())
                    .map(|parent| {
                        if is_running {
                            return parent.child(PauseIcon::new());
                        }
                        parent.child(PlayIcon::new())
                    }),
            )
    }
}

struct PanelBody {
    key: Key,
    fleet: Signal<Fleet>,
}

component!(PanelBody);

impl PanelBody {
    #[track_caller]
    pub fn new(fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            fleet,
        }
    }
}

impl RenderOnce for PanelBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { fleet, .. } = self;

        let panel = fleet.read().panel;
        match panel {
            Panel::Fleet => FleetList::new(fleet).into_any_element(),
            Panel::Missions => Missions::new(fleet).into_any_element(),
            Panel::Alerts => Alerts::new(fleet).into_any_element(),
        }
    }
}

#[derive(Clone, Copy)]
struct Place {
    vehicle: Option<u32>,
    is_planning: bool,
}

fn place_of(fleet: &Fleet) -> Place {
    Place {
        vehicle: fleet.selected,
        is_planning: fleet.plan.is_some(),
    }
}

fn landings_of(before: Place, now: Place) -> Vec<String> {
    let mut landings = Vec::new();
    if now.is_planning {
        landings.push("[aria-label='Cargo']".to_string());
    }
    if before.is_planning {
        landings.push("[data-plan-open]".to_string());
    }
    if now.vehicle.is_some() {
        landings.push("[aria-label='Close the vehicle']".to_string());
    }
    if let Some(id) = before.vehicle {
        landings.push(format!("[data-vehicle='{id}']"));
    }
    landings
}

pub struct App13 {
    key: Key,
}

component!(App13);
ndekoui_gpui::default_new!(App13);

#[allow(dead_code)]
impl App13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fleet = use_signal(window, cx, Fleet::new);
        let is_running = use_memo(window, cx, move || fleet.read().is_running);
        let panel = fleet.read().panel_id();
        let waiting = fleet.read().waiting_count();
        let unread = fleet.read().unread_count();
        let selected = fleet.read().selected_view();
        let is_detail_open = selected.is_some();
        let message = fleet.read().spoken.clone();

        use_cleanup_effect(window, cx, move || {
            if !is_running() {
                return;
            }
            let timer = start_interval(move || fleet.write().tick(), TICK_MS);
            on_cleanup(move || timer.clear());
        });

        let last = use_signal(window, cx, || place_of(&fleet.peek()));
        let keep = move || {
            let now = place_of(&fleet.peek());
            let before = std::mem::replace(&mut *last.write(), now);
            keep_focus(landings_of(before, now));
        };
        let handle_keys = {
            let keep = keep.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let is_escape = key == WebKey::Escape;
                let is_walk = matches!(key, WebKey::ArrowDown | WebKey::ArrowUp);
                if is_escape {
                    fleet.write().escape();
                }
                if is_escape || is_walk {
                    keep();
                }
            }
        };

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_click(move |_| keep())
            .on_key_down(handle_keys)
            .child(
                div()
                    .look(Look::new().flex().h_full().flex_col())
                    .child(TopBar::new(fleet))
                    .child(
                        html::tag()
                            .look(Look::new().relative().flex().min_h_0().flex_1().flex_col())
                            .role(Role::Main)
                            .tabindex(-1)
                            .child(
                                div()
                                    .look(cn([map_side_look(), map_look_of(is_detail_open)]))
                                    .child(SiteMap::new(fleet)),
                            )
                            .child(
                                div()
                                    .look(cn([list_side_look(), list_look_of(is_detail_open)]))
                                    .role(Role::Region)
                                    .aria_label("Operations")
                                    .child(
                                        Segments::new()
                                            .look(Look::new().w_full().flex_shrink_0())
                                            .label("Panel")
                                            .value(panel)
                                            .segments(panel_segments(waiting, unread))
                                            .on_value_change(move |id: String| {
                                                fleet.write().show_panel(&id)
                                            })
                                            .item_look(Look::new().flex_1()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .m_neg_1()
                                                    .min_h_0()
                                                    .flex_1()
                                                    .overflow_y_scroll()
                                                    .p_1(),
                                            )
                                            .child(PanelBody::new(fleet)),
                                    ),
                            )
                            .when_some(selected, |parent, vehicle| {
                                parent.child(
                                    div()
                                        .look(detail_side_look())
                                        .role(Role::Complementary)
                                        .aria_label("Vehicle")
                                        .child(Detail::new(vehicle, fleet)),
                                )
                            }),
                    )
                    .child(LiveRegion::new().message(message)),
            )
    }
}
