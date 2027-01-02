use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArrowUpIcon, BookOpenIcon, InboxIcon, MessageSquareIcon, RouteIcon, UsersIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{
    ARRIVING, FILTERS, FeatureRequest, NAV, NavId, REQUESTS, RequestStatus, WORKSPACE,
};

#[derive(Clone)]
struct StatusLook {
    label: &'static str,
    color: &'static str,
}

const ACTIVE_NAV: NavId = NavId::Requests;

const LOOP_AFTER_MS: f64 = 3200.0;

fn nav_row_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
}

fn active_nav_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().foreground)
}

fn first_filter_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().foreground)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.09)))
}

const VOTED_ID: &str = "csv";

const SHIPPED_ID: &str = "dark";

fn status_look_of(status: RequestStatus) -> StatusLook {
    match status {
        RequestStatus::Open => StatusLook {
            label: "Open",
            color: "var(--muted-foreground)",
        },
        RequestStatus::Planned => StatusLook {
            label: "Planned",
            color: "var(--info)",
        },
        RequestStatus::Building => StatusLook {
            label: "In progress",
            color: "var(--warning)",
        },
        RequestStatus::Shipped => StatusLook {
            label: "Shipped",
            color: "var(--success)",
        },
    }
}

fn nav_glyph_of(id: NavId) -> AnyElement {
    match id {
        NavId::Inbox => InboxIcon::new()
            .look(Look::new().size_4().flex_shrink_0())
            .into_any_element(),
        NavId::Requests => MessageSquareIcon::new()
            .look(Look::new().size_4().flex_shrink_0())
            .into_any_element(),
        NavId::Roadmap => RouteIcon::new()
            .look(Look::new().size_4().flex_shrink_0())
            .into_any_element(),
        NavId::Changelog => BookOpenIcon::new()
            .look(Look::new().size_4().flex_shrink_0())
            .into_any_element(),
        NavId::Customers => UsersIcon::new()
            .look(Look::new().size_4().flex_shrink_0())
            .into_any_element(),
    }
}

fn asked_by_of(request: &FeatureRequest) -> String {
    if request.others == 0 {
        return request.company.to_string();
    }
    let others = count_of(request.others, "other", None);
    format!("{} and {others}", request.company)
}

fn add_arrival(requests: &mut Vec<FeatureRequest>) {
    let is_here = requests.iter().any(|request| request.id == ARRIVING.id);
    if is_here {
        return;
    }
    requests.insert(0, ARRIVING);
}

fn add_vote(requests: &mut [FeatureRequest], id: &str) {
    let found = requests.iter_mut().find(|request| request.id == id);
    let Some(request) = found else {
        return;
    };
    request.votes += 1;
    request.others += 1;
}

fn set_status(requests: &mut [FeatureRequest], id: &str, status: RequestStatus) {
    let found = requests.iter_mut().find(|request| request.id == id);
    let Some(request) = found else {
        return;
    };
    request.status = status;
}

fn active_look_of(is_active: bool) -> Look {
    if is_active {
        return active_nav_look();
    }
    Look::new()
}

fn filter_tone_of(index: usize) -> Look {
    if index == 0 {
        return first_filter_look();
    }
    Look::new().text_color(theme().muted_foreground)
}

fn nav_look_of(id: NavId) -> Look {
    let is_active = id == ACTIVE_NAV;
    cn([nav_row_look(), active_look_of(is_active)])
}

fn filter_look_of(index: usize) -> Look {
    cn([
        Look::new()
            .rounded(theme().radius_md)
            .px_2p5()
            .py_0p5()
            .text_xs()
            .line_height(rems(1.0)),
        filter_tone_of(index),
    ])
}

struct Sidebar {
    key: Key,
}

component!(Sidebar);

impl Sidebar {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .hidden()
                    .w(rems(11.0))
                    .flex_shrink_0()
                    .flex_col()
                    .gap_4()
                    .p_2()
                    .at_container(px(672.0), |look| look.flex()),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_1p5().pt_1())
                    .child(CompanyMark::new().seed(WORKSPACE))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WORKSPACE),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .role(Role::List)
                    .children(NAV.iter().map(|item| {
                        div()
                            .id(item.label)
                            .look(nav_look_of(item.id))
                            .child(nav_glyph_of(item.id))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(item.label),
                            )
                            .when_some(item.count, |parent, count| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new().text_xs().line_height(rems(1.0)).tabular(),
                                        )
                                        .child(count.to_string()),
                                )
                            })
                    })),
            )
    }
}

struct ListHeader {
    key: Key,
    count: f64,
}

component!(ListHeader);

impl ListHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0.0,
        }
    }

    pub fn count(mut self, count: f64) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for ListHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { count, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .pt_3p5()
                    .pb_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Requests"),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .value(count),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .ml_auto()
                            .hidden()
                            .rounded(theme().radius_lg)
                            .p_0p5()
                            .at_container(px(448.0), |look| look.flex()),
                    )
                    .children(FILTERS.iter().enumerate().map(|(index, filter)| {
                        div().id(*filter).look(filter_look_of(index)).child(*filter)
                    })),
            )
    }
}

struct RequestRow {
    key: Key,
    request: FeatureRequest,
}

component!(RequestRow);

impl RequestRow {
    #[track_caller]
    pub fn new(request: FeatureRequest) -> Self {
        Self {
            key: Key::here(),
            request,
        }
    }
}

impl RenderOnce for RequestRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { request, .. } = self;

        let status = status_look_of(request.status);
        let asked_by = asked_by_of(&request);
        let votes = f64::from(request.votes);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .px_2()
                    .py_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .flex()
                            .w_10()
                            .flex_shrink_0()
                            .flex_col()
                            .items_center()
                            .gap_0p5()
                            .rounded(theme().radius_lg)
                            .py_1(),
                    )
                    .child(
                        ArrowUpIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_3()),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .value(votes),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(request.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                CompanyMark::new()
                                    .seed(request.company)
                                    .size(CompanyMarkSize::Sm),
                            )
                            .child(div().look(Look::new().truncate()).child(asked_by)),
                    ),
            )
            .child(
                Swap::new()
                    .look(Look::new().flex_shrink_0())
                    .swap_key(status.label)
                    .content(move || {
                        Chip::new()
                            .color(css_color(status.color))
                            .child(status.label)
                    }),
            )
    }
}

struct RequestItem {
    key: Key,
    request: FeatureRequest,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(RequestItem);

impl RequestItem {
    #[track_caller]
    pub fn new(request: FeatureRequest, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            request,
            presence,
            motion,
        }
    }
}

impl RenderOnce for RequestItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            request,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(RequestRow::new(request))
            .carried(presence)
    }
}

pub struct ProductView {
    key: Key,
}

component!(ProductView);
ndekoui_gpui::default_new!(ProductView);

#[allow(dead_code)]
impl ProductView {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProductView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let requests = use_signal(window, cx, || REQUESTS.to_vec());
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence = row_presence_of(should_reduce_motion());
        let start_over = {
            let requests = requests.clone();
            move || requests.set(REQUESTS.to_vec())
        };
        let steps = vec![
            AutoplayStep::new(1800.0, {
                let requests = requests.clone();
                move || requests.with_mut(add_arrival)
            }),
            AutoplayStep::new(1500.0, {
                let requests = requests.clone();
                move || {
                    requests.with_mut(|current| add_vote(current, VOTED_ID));
                }
            }),
            AutoplayStep::new(1600.0, {
                let requests = requests.clone();
                move || {
                    requests.with_mut(|current| {
                        set_status(current, SHIPPED_ID, RequestStatus::Shipped)
                    });
                }
            }),
            AutoplayStep::new(1500.0, {
                let requests = requests.clone();
                move || {
                    requests.with_mut(|current| add_vote(current, ARRIVING.id));
                }
            }),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let current = requests();
        let list = use_presence_list(
            window,
            cx,
            &current,
            |request: &FeatureRequest| request.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let count = current.len() as f64;
        div()
            .look(Look::new().container())
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.025))
                            .flex()
                            .gap_2()
                            .rounded(theme().radius_2xl)
                            .p_2()
                            .select_none(),
                    )
                    .inert(true)
                    .data("aria-hidden", true)
                    .child(Sidebar::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .rounded(theme().radius_2xl + px(-8.0))
                                    .shadow_css(&[
                                        BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                            .blur_radius(px(2.0)),
                                        BoxShadow::new(px(0.0), px(12.0), black().opacity(0.12))
                                            .blur_radius(px(32.0))
                                            .spread_radius(px(-16.0)),
                                    ])
                                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                            )
                            .child(ListHeader::new().count(count))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .h(rems(19.0))
                                            .overflow_hidden()
                                            .mask_fade(Edge::Bottom, relative(0.0), relative(0.25))
                                            .px_2()
                                            .pb_2(),
                                    )
                                    .role(Role::List)
                                    .children(rows.into_iter().map(|row| {
                                        RequestItem::new(row.item, row.presence, presence)
                                            .key(row.key)
                                    })),
                            ),
                    ),
            )
            .child(autoplay.probe())
    }
}
