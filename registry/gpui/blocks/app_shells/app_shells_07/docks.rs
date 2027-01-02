use ndekoui_gpui::icons::{MapPinIcon, SearchIcon, TimerIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarVariant,
};

use super::model::{City, Dock, NEEDS, Need, supply_text_of};

fn need_segments() -> Vec<Segment> {
    let needs = NEEDS.iter();
    let segments = needs.map(|need| Segment::new(need.label(), need.label()));
    segments.collect()
}

struct DockCard {
    key: Key,
    dock: Dock,
    city: Signal<City>,
}

component!(DockCard);

impl DockCard {
    #[track_caller]
    pub fn new(dock: Dock, city: Signal<City>) -> Self {
        Self {
            key: Key::here(),
            dock,
            city,
        }
    }
}

impl RenderOnce for DockCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { dock, city, .. } = self;

        let city = city;
        let is_held = city.read().held == Some(dock.id);
        let can_hold = dock.bikes > 0;
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(dock.name),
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
                            .child(dock.street),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_1().text_size(px(13.0)).tabular())
                            .child(supply_text_of(&dock)),
                    ),
            )
            .map(|parent| {
                if is_held {
                    return parent.child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| city.write().let_go())
                            .child("Let the bike go"),
                    );
                }
                parent.child(
                    Button::new()
                        .disabled(!can_hold)
                        .on_click(move |_| city.write().hold(dock.id))
                        .child("Hold a bike"),
                )
            })
    }
}

struct HeldNote {
    key: Key,
    dock: Dock,
    city: Signal<City>,
}

component!(HeldNote);

impl HeldNote {
    #[track_caller]
    pub fn new(dock: Dock, city: Signal<City>) -> Self {
        Self {
            key: Key::here(),
            dock,
            city,
        }
    }
}

impl RenderOnce for HeldNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { dock, city, .. } = self;

        let city = city;
        div()
            .look(
                Look::new()
                    .bg(theme().primary.opacity(0.1))
                    .text_color(theme().primary_ink)
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .py_1p5()
                    .pr_1p5()
                    .pl_3()
                    .text_xs()
                    .line_height(rems(1.0))
                    .font_weight(FontWeight::MEDIUM)
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(0.25)).opacity(0.0)),
            )
            .child(TimerIcon::new().look(Look::new().size_4().flex_shrink_0()))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(format!("Held at {} for 10 minutes", dock.name)),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Let the bike go")
                    .on_click(move |_| city.write().let_go())
                    .child(XIcon::new()),
            )
    }
}

pub struct DocksSidebar {
    key: Key,
    city: Signal<City>,
}

component!(DocksSidebar);

#[allow(dead_code)]
impl DocksSidebar {
    #[track_caller]
    pub fn new(city: Signal<City>) -> Self {
        Self {
            key: Key::here(),
            city,
        }
    }
}

impl RenderOnce for DocksSidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { city, .. } = self;

        let city = city;
        let docks = city.read().shown();
        let selected = city.read().selected_dock();
        let held = city.read().held_dock();
        let need = city.read().need;
        let query = city.read().query.clone();
        Sidebar::new()
            .variant(SidebarVariant::Floating)
            .label("Docks")
            .width("18rem")
            .child(
                SidebarHeader::new()
                    .look(Look::new().p_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("City bikes"),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_1_2()
                                        .left_2p5()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label("Search a dock")
                                    .placeholder("Search a dock")
                                    .value(query)
                                    .on_value_change({
                                        let city = city.clone();
                                        move |text: String| city.write().query = text
                                    }),
                            ),
                    )
                    .child(
                        Segments::new()
                            .label("What you need")
                            .value(need.label())
                            .segments(need_segments())
                            .on_value_change({
                                let city = city.clone();
                                move |label: String| city.write().need = Need::named(&label)
                            }),
                    )
                    .when_some(selected, |parent, dock| {
                        parent.child(DockCard::new(dock, city))
                    }),
            )
            .child(
                SidebarContent::new().child(
                    SidebarGroup::new()
                        .when(docks.is_empty(), |parent| {
                            parent.child(
                                EmptyState::new()
                                    .title("No dock matches")
                                    .description("Try another name, or show all docks."),
                            )
                        })
                        .child(SidebarMenu::new().children(docks.into_iter().map(|dock| {
                            SidebarMenuItem::new()
                                .key(dock.id.to_string())
                                .child(
                                    SidebarMenuButton::new()
                                        .is_active(city.read().selected == Some(dock.id))
                                        .on_click({
                                            let city = city.clone();
                                            let dock = dock.clone();
                                            move |_| city.write().select(dock.id)
                                        })
                                        .child(MapPinIcon::new())
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1().truncate())
                                                .child(dock.name),
                                        ),
                                )
                                .child(SidebarMenuBadge::new().child(dock.bikes.to_string()))
                        }))),
                ),
            )
            .when_some(held, |parent, dock| {
                parent.child(SidebarFooter::new().child(HeldNote::new(dock, city)))
            })
    }
}
