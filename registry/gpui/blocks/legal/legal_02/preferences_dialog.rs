use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{LockIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;

use super::data::{
    NECESSARY, OPTIONAL_CATEGORIES, OptionalCategory, OptionalCategoryId, SITE_NAME,
};
use super::session::ConsentDraft;

fn layer_look() -> Look {
    Look::new().absolute().inset_0().z(30)
}

fn backdrop_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .cursor_default()
        .bg(black().opacity(0.4))
        .backdrop_blur(px(4.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().card_foreground)
        .ring(theme().hairline, theme().border)
        .absolute()
        .top_1_2()
        .left_1_2()
        .flex()
        .max_h_calc(1.0, px(-32.0))
        .w_calc(1.0, px(-32.0))
        .max_w(rems(28.0))
        .translate(relative(-0.5), relative(-0.5))
        .flex_col()
        .gap_4()
        .overflow_x_hidden()
        .overflow_y_scroll()
        .rounded(theme().radius_2xl)
        .p_5()
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(20.0), black().opacity(0.08))
                .blur_radius(px(25.0))
                .spread_radius(px(-5.0)),
            BoxShadow::new(px(0.0), px(8.0), black().opacity(0.08))
                .blur_radius(px(10.0))
                .spread_radius(px(-6.0)),
        ])
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .at_container(px(448.0), |look| look.p_6())
}

fn switch_holder_look() -> Look {
    Look::new()
        .mt_0p5()
        .flex()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
}

pub fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn layer_of(is_open: bool) -> Look {
    if is_open {
        return Look::new();
    }
    Look::new().pointer_events_none()
}

fn backdrop_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn panel_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().scale(1.0).opacity(1.0);
    }
    Look::new()
        .scale(0.95)
        .opacity(0.0)
        .transition_duration(150)
}

const fn switch_press_of(id: OptionalCategoryId) -> &'static str {
    match id {
        OptionalCategoryId::Preferences => "switch-preferences",
        OptionalCategoryId::Analytics => "switch-analytics",
        OptionalCategoryId::Marketing => "switch-marketing",
    }
}

struct CategoryRow {
    key: Key,
    name: &'static str,
    line: &'static str,
    is_on: bool,
    is_locked: bool,
    is_pressed: bool,
    on_switch: Option<EventHandler<bool>>,
}

component!(CategoryRow);

impl CategoryRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            line: "",
            is_on: false,
            is_locked: false,
            is_pressed: false,
            on_switch: None,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_switch(mut self, on_switch: impl Fn(bool) + 'static) -> Self {
        self.on_switch = Some(Callback::new(on_switch));
        self
    }
}

impl RenderOnce for CategoryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            line,
            is_on,
            is_locked,
            is_pressed,
            on_switch,
            ..
        } = self;

        let holder_look = cn([switch_holder_look(), pressed_quiet_of(is_pressed)]);
        div()
            .look(Look::new().flex().items_start().gap_4().py_3())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name)
                            .when(is_locked, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child(LockIcon::new())
                                        .child("Always on"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .child(div().look(holder_look).child(
                Switch::new().checked(is_on).disabled(is_locked).when_some(
                    on_switch,
                    |parent, on_checked_change| {
                        parent.on_checked_change(move |event| on_checked_change.call(event))
                    },
                ),
            ))
    }
}

fn optional_row_of(
    category: &'static OptionalCategory,
    draft: ConsentDraft,
    pressed: Option<&'static str>,
    on_switch: EventHandler<(OptionalCategoryId, bool)>,
) -> AnyElement {
    let id = category.id;
    let control = switch_press_of(id);
    let is_on = draft.is_on(id);
    let is_pressed = pressed == Some(control);
    CategoryRow::new()
        .key(category.name)
        .name(category.name)
        .line(category.line)
        .is_on(is_on)
        .is_locked(false)
        .is_pressed(is_pressed)
        .on_switch(move |is_on: bool| on_switch.call((id, is_on)))
        .into_any_element()
}

pub struct PreferencesDialog {
    key: Key,
    is_open: bool,
    draft: ConsentDraft,
    pressed: Option<&'static str>,
    on_switch: EventHandler<(OptionalCategoryId, bool)>,
    on_accept_all: EventHandler<()>,
    on_reject_all: EventHandler<()>,
    on_save: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(PreferencesDialog);

#[allow(dead_code)]
impl PreferencesDialog {
    #[track_caller]
    pub fn new(draft: ConsentDraft) -> Self {
        Self {
            key: Key::here(),
            is_open: false,
            draft,
            pressed: None,
            on_switch: Callback::new(|_| {}),
            on_accept_all: Callback::new(|_| {}),
            on_reject_all: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_switch(mut self, on_switch: impl Fn((OptionalCategoryId, bool)) + 'static) -> Self {
        self.on_switch = Callback::new(on_switch);
        self
    }

    pub fn on_accept_all(mut self, on_accept_all: impl Fn(()) + 'static) -> Self {
        self.on_accept_all = Callback::new(on_accept_all);
        self
    }

    pub fn on_reject_all(mut self, on_reject_all: impl Fn(()) + 'static) -> Self {
        self.on_reject_all = Callback::new(on_reject_all);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for PreferencesDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_open,
            draft,
            pressed,
            on_switch,
            on_accept_all,
            on_reject_all,
            on_save,
            on_close,
            ..
        } = self;

        let title_id = use_id(window, cx);
        let own_layer_look = cn([layer_look(), layer_of(is_open)]);
        let own_backdrop_look = cn([backdrop_look(), backdrop_of(is_open)]);
        let own_panel_look = cn([panel_look(), panel_of(is_open)]);
        let is_reject_pressed = pressed == Some("reject-in-dialog");
        let is_save_pressed = pressed == Some("save");
        let reject_look = pressed_quiet_of(is_reject_pressed);
        let save_look = pressed_solid_of(is_save_pressed);
        let close_on_escape = {
            let on_close = on_close.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                on_close.call(());
            }
        };
        html::tag()
            .look(own_layer_look)
            .inert(inert_of(!is_open).is_some())
            .on_key_down(close_on_escape)
            .child(
                html::button()
                    .look(own_backdrop_look)
                    .tabindex(-1)
                    .aria_label("Close cookie preferences")
                    .on_click({
                        let on_close = on_close.clone();
                        move |_| on_close.call(())
                    }),
            )
            .child(
                div()
                    .look(own_panel_look)
                    .role(Role::Dialog)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5().pr_8())
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(relative(1.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .id(title_id)
                                    .data("dialog-title", true)
                                    .tabindex(-1)
                                    .child("Cookie preferences"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        format!(
                                            "Choose what {SITE_NAME} may keep on this device. You can change it any time from Cookie settings at the foot of the page."
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .children_look(|look| {
                                        look
                                            .not_last(|look| {
                                                look.border_b(theme().hairline).border_color(theme().border)
                                            })
                                    })
                                    .flex()
                                    .flex_col(),
                            )
                            .role(Role::List)
                            .child(
                                CategoryRow::new()
                                    .name(NECESSARY.name)
                                    .line(NECESSARY.line)
                                    .is_on(true)
                                    .is_locked(true)
                                    .is_pressed(false),
                            )
                            .children(
                                OPTIONAL_CATEGORIES
                                    .iter()
                                    .map(|category| optional_row_of(
                                        category,
                                        draft,
                                        pressed,
                                        on_switch.clone(),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_end()
                                    .gap_2(),
                            )
                            .child(
                                Button::new()
                                    .look(reject_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| on_reject_all.call(()))
                                    .child("Reject all"),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| on_accept_all.call(()))
                                    .child("Accept all"),
                            )
                            .child(
                                Button::new()
                                    .look(save_look)
                                    .r#type("button")
                                    .on_click(move |_| on_save.call(()))
                                    .child("Save choices"),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .top_3()
                                    .right_3(),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Close")
                            .on_click(move |_| on_close.call(()))
                            .child(XIcon::new()),
                    ),
            )
    }
}
