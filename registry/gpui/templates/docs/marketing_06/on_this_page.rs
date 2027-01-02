use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::focus_ring;

use super::heading_id_of;
use super::pages::Section;

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .block()
        .rounded(theme().radius_sm)
        .py_1p5()
        .pl_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
}

fn marker_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .top_1p5()
        .bottom_1p5()
        .left_neg_px()
        .w_0p5()
        .rounded_full()
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

fn active_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
}

fn href_of(base_id: &str, heading_id: &str) -> String {
    let id = heading_id_of(base_id, heading_id);
    format!("#{id}")
}

struct Marker {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Marker);

impl Marker {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Marker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div().look(marker_look()).carried(mark)
    }
}

struct HeadingLink {
    key: Key,
    heading_id: &'static str,
    title: &'static str,
    href: String,
    is_active: bool,
    on_jump: EventHandler<&'static str>,
}

component!(HeadingLink);

impl HeadingLink {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            heading_id: "",
            title: "",
            href: String::new(),
            is_active: false,
            on_jump: Callback::new(|_| {}),
        }
    }

    pub fn heading_id(mut self, heading_id: &'static str) -> Self {
        self.heading_id = heading_id;
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = href.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_jump(mut self, on_jump: impl Fn(&'static str) + 'static) -> Self {
        self.on_jump = Callback::new(on_jump);
        self
    }
}

impl RenderOnce for HeadingLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            heading_id,
            title,
            href,
            is_active,
            on_jump,
            ..
        } = self;

        let active_look = active_look_of(is_active);
        let looks = cn([link_look(), active_look, focus_ring()]);
        let jump = move |_: ClickEvent| {
            prevent_default();
            on_jump.call(heading_id);
        };
        html::anchor()
            .look(looks)
            .href(href)
            .when_some(current_of(is_active), |parent, text| {
                parent.aria_current(text)
            })
            .on_click(jump)
            .child(title)
    }
}

pub struct OnThisPage {
    key: Key,
    sections: &'static [Section],
    active_id: &'static str,
    base_id: String,
    on_jump: EventHandler<&'static str>,
}

component!(OnThisPage);

#[allow(dead_code)]
impl OnThisPage {
    #[track_caller]
    pub fn new(sections: &'static [Section]) -> Self {
        Self {
            key: Key::here(),
            sections,
            active_id: "",
            base_id: String::new(),
            on_jump: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn base_id(mut self, base_id: impl Into<String>) -> Self {
        self.base_id = base_id.into();
        self
    }

    pub fn on_jump(mut self, on_jump: impl Fn(&'static str) + 'static) -> Self {
        self.on_jump = Callback::new(on_jump);
        self
    }
}

impl RenderOnce for OnThisPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sections,
            active_id,
            base_id,
            on_jump,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let marker = use_travel_group(window, cx);
        let transition = spring_of(should_reduce_motion());
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Navigation)
            .aria_label("On this page")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("On this page"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_l()
                            .border_color(theme().border)
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .children(sections.iter().map(|section| {
                        div()
                            .id(section.id)
                            .look(Look::new().relative())
                            .when(section.id == active_id, |parent| {
                                parent.child(Marker::new(marker, transition))
                            })
                            .child(
                                HeadingLink::new()
                                    .heading_id(section.id)
                                    .title(section.title)
                                    .href(href_of(&base_id, section.id))
                                    .is_active(section.id == active_id)
                                    .on_jump({
                                        let on_jump = on_jump.clone();
                                        move |event| on_jump.call(event)
                                    }),
                            )
                    })),
            )
    }
}
