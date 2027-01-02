use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;

use super::data::MEMBERS;

fn spotlight_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .using(|look, vars| {
            look.h(vars.px("active-tab-height"))
                .w(vars.px("active-tab-width"))
                .translate(vars.px("active-tab-left"), vars.px("active-tab-top"))
        })
        .rounded(theme().radius_xl)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.08))
                .blur_radius(px(12.0))
                .spread_radius(px(-4.0)),
        ])
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn tab_look() -> Look {
    Look::new()
        .group("person")
        .flex()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_2()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("active", |look| {
            look.hover(|look| look.bg(transparent_black()))
        })
        .at_container(px(768.0), |look| look.pr_4())
}

pub fn tab_id_of(base: &str, member_id: &str) -> String {
    format!("{base}-tab-{member_id}")
}

fn travel_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::new().no_transition();
    }
    Look::new().transition(Moves::MOVE | Moves::SIZE, 300, Curve::OutStrong)
}

fn is_member_id(value: &str) -> bool {
    MEMBERS.iter().any(|member| member.id == value)
}

fn tab_label_of(name: &str, role: &str) -> String {
    format!("{name}, {role}")
}

fn tab_look_of(pressed_id: Option<&'static str>, member_id: &'static str) -> Look {
    let is_pressed = pressed_id == Some(member_id);
    cn([tab_look(), pressed_quiet_of(is_pressed)])
}

#[allow(dead_code)]
pub struct PeoplePicker {
    key: Key,
    active_id: &'static str,
    pressed_id: Option<&'static str>,
    tab_id_base: String,
    panel_id: String,
    on_pick: EventHandler<String>,
}

component!(PeoplePicker);
ndekoui_gpui::default_new!(PeoplePicker);

#[allow(dead_code)]
impl PeoplePicker {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            active_id: "",
            pressed_id: None,
            tab_id_base: String::new(),
            panel_id: String::new(),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn pressed_id(mut self, pressed_id: &'static str) -> Self {
        self.pressed_id = Some(pressed_id);
        self
    }

    pub fn tab_id_base(mut self, tab_id_base: impl Into<String>) -> Self {
        self.tab_id_base = tab_id_base.into();
        self
    }

    pub fn panel_id(mut self, panel_id: impl Into<String>) -> Self {
        self.panel_id = panel_id.into();
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for PeoplePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            active_id,
            pressed_id,
            tab_id_base,
            on_pick,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let pick_tab = move |value: String| {
            if !is_member_id(&value) {
                return;
            }
            on_pick.call(value);
        };
        let travel = travel_of(should_reduce_motion());
        let indicator_look = cn([Look::new().z(-10), spotlight_look(), travel]);
        TabsPrimitive::new()
            .value(active_id)
            .on_value_change(pick_tab)
            .child(
                TabsListPrimitive::new()
                    .look(Look::new().relative().flex().flex_wrap().gap_1())
                    .activate_on_focus(true)
                    .aria_label("Pick a person")
                    .children(MEMBERS.iter().map(|member| {
                        TabsTabPrimitive::new()
                            .key(member.id)
                            .look(tab_look_of(pressed_id, member.id))
                            .value(member.id)
                            .id(tab_id_of(&tab_id_base, member.id))
                            .aria_label(tab_label_of(member.name, member.role))
                            .child(Avatar::new().look(Look::new().size_10()).seed(member.name))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .min_w_0()
                                            .flex_col()
                                            .at_container(px(768.0), |look| look.flex()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .transition(Moves::COLORS, 150, Curve::Default)
                                                    .group_data("person", "active", |look| {
                                                        look.text_color(theme().foreground)
                                                    }),
                                            )
                                            .child(member.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .hidden()
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .at_container(px(1024.0), |look| look.block()),
                                            )
                                            .child(member.role),
                                    ),
                            )
                    }))
                    .child(TabsIndicatorPrimitive::new().look(indicator_look)),
            )
    }
}
