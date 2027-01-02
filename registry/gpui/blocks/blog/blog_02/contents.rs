use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

use super::data::SECTIONS;
use super::heading_id_of;

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .block()
        .rounded(theme().radius_sm)
        .py_1p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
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

fn trigger_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .w_full()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_left()
}

fn title_look() -> Look {
    Look::new()
        .min_w_0()
        .truncate()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::Default)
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

fn turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new()
}

fn section_title_of(section_id: &str) -> &'static str {
    let section = SECTIONS.iter().find(|candidate| candidate.id == section_id);
    let Some(section) = section else {
        return SECTIONS[0].title;
    };
    section.title
}

fn title_entrance_of(has_changed: bool) -> Look {
    if has_changed {
        return Look::new()
            .transition(Moves::OPACITY, 150, Curve::Default)
            .starting(|look| look.opacity(0.0));
    }
    Look::new()
}

fn is_link_pressed(pressed: Option<&'static str>, section_id: &str) -> bool {
    let control = pressed.and_then(|control| control.strip_prefix("toc-"));
    control == Some(section_id)
}

fn href_of(base_id: &str, section_id: &str) -> String {
    let heading_id = heading_id_of(base_id, section_id);
    format!("#{heading_id}")
}

struct ContentsLink {
    key: Key,
    section_id: &'static str,
    title: &'static str,
    href: String,
    is_active: bool,
    is_pressed: bool,
    on_jump: EventHandler<&'static str>,
    look: Look,
}

component!(ContentsLink);

impl ContentsLink {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            section_id: "",
            title: "",
            href: String::new(),
            is_active: false,
            is_pressed: false,
            on_jump: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn section_id(mut self, section_id: &'static str) -> Self {
        self.section_id = section_id;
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

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_jump(mut self, on_jump: impl Fn(&'static str) + 'static) -> Self {
        self.on_jump = Callback::new(on_jump);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ContentsLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            section_id,
            title,
            href,
            is_active,
            is_pressed,
            on_jump,
            look,
            ..
        } = self;

        let active_look = active_look_of(is_active);
        let pressed_look = pressed_quiet_of(is_pressed);
        let looks = cn([link_look(), active_look, pressed_look, focus_ring(), look]);
        let jump = move |_: ClickEvent| {
            prevent_default();
            on_jump.call(section_id);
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

pub struct TableOfContents {
    key: Key,
    active_id: &'static str,
    base_id: String,
    on_jump: EventHandler<&'static str>,
    pressed: Option<&'static str>,
}

component!(TableOfContents);
ndekoui_gpui::default_new!(TableOfContents);

#[allow(dead_code)]
impl TableOfContents {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            active_id: "",
            base_id: String::new(),
            on_jump: Callback::new(|_| {}),
            pressed: None,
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

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for TableOfContents {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            active_id,
            base_id,
            on_jump,
            pressed,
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
                    .children(SECTIONS.iter().map(|section| {
                        div()
                            .id(section.id)
                            .look(Look::new().relative())
                            .when(section.id == active_id, |parent| {
                                parent.child(Marker::new(marker, transition))
                            })
                            .child(
                                ContentsLink::new()
                                    .look(Look::new().pl_3())
                                    .section_id(section.id)
                                    .title(section.title)
                                    .href(href_of(&base_id, section.id))
                                    .is_active(section.id == active_id)
                                    .is_pressed(is_link_pressed(pressed, section.id))
                                    .on_jump({
                                        let on_jump = on_jump.clone();
                                        move |event| on_jump.call(event)
                                    }),
                            )
                    })),
            )
    }
}

pub struct OnThisPage {
    key: Key,
    active_id: &'static str,
    base_id: String,
    on_jump: EventHandler<&'static str>,
}

component!(OnThisPage);
ndekoui_gpui::default_new!(OnThisPage);

#[allow(dead_code)]
impl OnThisPage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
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
            active_id,
            base_id,
            on_jump,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let is_latched = use_signal(window, cx, || false);
        let first_active_id = use_hook(window, cx, || active_id);
        let open = is_open();
        let is_first_change = active_id != first_active_id;
        let has_active_changed = is_latched() || is_first_change;
        use_reactive_effect(window, cx, (is_first_change,), move |(is_first_change,)| {
            let was_latched = *is_latched.peek();
            if is_first_change && !was_latched {
                is_latched.set(true);
            }
        });
        let jump_and_close = {
            let is_open = is_open.clone();
            move |section_id: &'static str| {
                is_open.set(false);
                on_jump.call(section_id);
            }
        };
        let entrance = title_entrance_of(has_active_changed);
        let own_title_look = cn([title_look(), entrance]);
        let active_title = section_title_of(active_id);
        let turn = turn_of(open);
        let own_chevron_look = cn([chevron_look(), turn]);
        let own_trigger_look = cn([trigger_look(), focus_ring()]);
        Collapsible::new()
            .look(
                Look::new()
                    .bg(theme().background)
                    .hairline_b()
                    .border_color(theme().border)
                    .sticky()
                    .top_0()
                    .z(10)
                    .mx_neg_4()
                    .px_4()
                    .at_container(px(768.0), |look| look.hidden()),
            )
            .open(open)
            .on_open_change(move |value: bool| is_open.set(value))
            .child(
                CollapsibleTrigger::new()
                    .look(own_trigger_look)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("On this page"),
                    )
                    .children([active_id].into_iter().map(|id| {
                        div()
                            .id(id)
                            .look(own_title_look.clone())
                            .child(active_title)
                    }))
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                // The box that unfolds hides what stands out of it: the place is given around it.
                div()
                    .look(Look::new().absolute().left_0().right_0().top_full())
                    .child(
                        CollapsibleContent::new()
                            .look(
                                Look::new()
                                    .bg(theme().background)
                                    .hairline_b()
                                    .border_color(theme().border)
                                    .px_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().pb_3())
                                    .role(Role::List)
                                    .children(SECTIONS.iter().map(|section| {
                                        div().id(section.id).child(
                                            ContentsLink::new()
                                                .section_id(section.id)
                                                .title(section.title)
                                                .href(href_of(&base_id, section.id))
                                                .is_active(section.id == active_id)
                                                .is_pressed(false)
                                                .on_jump(jump_and_close.clone()),
                                        )
                                    })),
                            ),
                    ),
            )
    }
}
