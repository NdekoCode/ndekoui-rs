use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{BRAND, NAV, NavItem, SALES_LEAD, SectionId};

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

struct NavRow {
    key: Key,
    item: &'static NavItem,
    is_active: bool,
    indicator: TravelGroup,
    on_navigate: EventHandler<SectionId>,
}

component!(NavRow);

impl NavRow {
    #[track_caller]
    pub fn new(item: &'static NavItem, indicator: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            item,
            is_active: false,
            indicator,
            on_navigate: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(SectionId) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }
}

impl RenderOnce for NavRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            item,
            is_active,
            indicator,
            on_navigate,
            ..
        } = self;

        div().child(
            html::button()
                .look(nav_row_look())
                .when_some(current_of(is_active), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click(move |_| on_navigate.call(item.id))
                .when(is_active, |parent| {
                    parent.child(ActiveIndicator::new(indicator))
                })
                .child((item.icon).draw().into_any_element())
                .child(
                    div()
                        .look(Look::new().relative().min_w_0().flex_1().truncate())
                        .child(item.label),
                ),
        )
    }
}

pub struct AppSidebar {
    key: Key,
    active_id: SectionId,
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
            on_navigate: Callback::new(|_| {}),
        }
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
            on_navigate,
            ..
        } = self;

        let indicator = use_travel_group(window, cx);
        div()
            .look(Look::new().flex().min_h_0().w_full().flex_col().gap_3())
            .child(
                div()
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
            .child(
                div()
                    .look(Look::new().flex_1())
                    .role(Role::Navigation)
                    .aria_label("Sections of the overview")
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_px())
                            .role(Role::List)
                            .children(NAV.iter().map(|item| {
                                NavRow::new(item, indicator)
                                    .key(item.label)
                                    .is_active(item.id == active_id)
                                    .on_navigate({
                                        let on_navigate = on_navigate.clone();
                                        move |event| on_navigate.call(event)
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_1p5().py_1())
                    .child(
                        Avatar::new()
                            .look(Look::new().size_7())
                            .seed(SALES_LEAD.name),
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
                                    .child(SALES_LEAD.name),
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
                                    .child(SALES_LEAD.role),
                            ),
                    ),
            )
    }
}
