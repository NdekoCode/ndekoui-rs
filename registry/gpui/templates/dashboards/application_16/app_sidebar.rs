use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::{BRAND, MARKETING_LEAD, NAV_GROUPS, SectionId};

fn nav_row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_7()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.pointer_events_none().relative().flex_shrink_0())
        .svg_default(|look| look.size_4().text_color(theme().muted_foreground))
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

struct ActiveIndicator {
    key: Key,
    group: TravelGroup,
}

component!(ActiveIndicator);

impl ActiveIndicator {
    #[track_caller]
    pub fn new(group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            group,
        }
    }
}

impl RenderOnce for ActiveIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { group, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = spring_of(should_reduce_motion());
        let indicator = use_travel(window, cx, group, transition);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.07))
                    .absolute()
                    .inset_0()
                    .rounded(theme().radius_md),
            )
            .data("aria-hidden", true)
            .carried(indicator)
    }
}

pub struct AppSidebar {
    key: Key,
    active_id: SectionId,
    is_shown: bool,
    on_navigate: EventHandler<SectionId>,
}

component!(AppSidebar);

#[allow(dead_code)]
impl AppSidebar {
    #[track_caller]
    pub fn new(active_id: SectionId) -> Self {
        Self {
            key: Key::here(),
            active_id,
            is_shown: false,
            on_navigate: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(SectionId) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }
}

impl RenderOnce for AppSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            active_id,
            is_shown,
            on_navigate,
            ..
        } = self;

        let indicator = use_travel_group(window, cx);
        Settle::new()
            .look(Look::new().flex().min_h_0().w_full().flex_col().gap_4())
            .is_shown(is_shown)
            .child(
                SettleItem::new()
                    .look(Look::new().flex().h_9().items_center().gap_2().px_1p5())
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size_6().rounded(theme().radius_md))
                            .seed(BRAND.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(BRAND.name),
                    ),
            )
            .children(NAV_GROUPS.iter().map(|group| {
                SettleItem::new()
                    .key(group.label)
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .h_6()
                                    .items_center()
                                    .px_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(group.label),
                    )
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::Navigation)
                            .aria_label(group.label)
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_px())
                                    .role(Role::List)
                                    .children(group.items.iter().map(|item| {
                                        div().id(item.label).child(
                                            html::button()
                                                .look(nav_row_look())
                                                .when_some(
                                                    current_of(item.id == active_id),
                                                    |parent, text| parent.aria_current(text),
                                                )
                                                .on_click({
                                                    let on_navigate = on_navigate.clone();
                                                    move |_| on_navigate.call(item.id)
                                                })
                                                .when(item.id == active_id, |parent| {
                                                    parent.child(ActiveIndicator::new(indicator))
                                                })
                                                .child((item.icon).draw().into_any_element())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .relative()
                                                                .min_w_0()
                                                                .flex_1()
                                                                .truncate(),
                                                        )
                                                        .child(item.label),
                                                ),
                                        )
                                    })),
                            ),
                    )
            }))
            .child(
                SettleItem::new()
                    .look(
                        Look::new()
                            .mt_auto()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_1p5()
                            .py_1(),
                    )
                    .child(
                        Avatar::new()
                            .look(Look::new().size_7())
                            .seed(MARKETING_LEAD.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(MARKETING_LEAD.name),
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
                                    .child(MARKETING_LEAD.role),
                            ),
                    ),
            )
    }
}
