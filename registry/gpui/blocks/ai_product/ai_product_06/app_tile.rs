use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{AppEntry, AppId};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Center,
    End,
}

fn tile_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_12()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_2xl)
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            150,
            Curve::OutStrong,
        )
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .at_container(px(320.0), |look| look.size(rems(3.5)))
        .at_container(px(448.0), |look| look.size_20())
}

fn card_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .top_full()
        .z(10)
        .mt_2()
        .flex()
        .w(rems(15.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .at_container(px(448.0), |look| look.w_64())
}

const LIFT: Transition = Transition::tween(0.22, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const FADE_LIFT: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: LIFT,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const RISE_LIFT: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.94),
        y: Some(-12.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        y: Some(-6.0),
        ..Target::NONE
    },
    transition: LIFT,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn anchor_look_of(anchor: Anchor) -> Look {
    match anchor {
        Anchor::Start => Look::new().left_0().origin(0.0, 0.0),
        Anchor::Center => Look::new()
            .left_1_2()
            .translate_x(relative(-0.5))
            .origin(0.5, 0.0),
        Anchor::End => Look::new().right_0().origin(1.0, 0.0),
    }
}

fn lift_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_LIFT;
    }
    RISE_LIFT
}

fn tone_of(is_active: bool, is_dimmed: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.09))
            .translate_y(rems(-0.125));
    }
    if is_dimmed {
        return Look::new()
            .bg(theme().foreground.opacity(0.04))
            .opacity(0.4);
    }
    Look::new().bg(theme().foreground.opacity(0.04))
}

fn state_word_of(is_connected: bool) -> &'static str {
    if is_connected {
        return "connected";
    }
    "not connected"
}

fn tab_index_of(is_tab_stop: bool) -> i32 {
    if is_tab_stop {
        return 0;
    }
    -1
}

fn is_connect_key(key: &WebKey) -> bool {
    let is_enter = *key == WebKey::Enter;
    let is_space = *key == WebKey::Character(" ".to_string());
    is_enter || is_space
}

fn connect_view_of(
    is_connected: bool,
    app: AppEntry,
    is_pressed: bool,
    starts_at_rest: bool,
    on_connect: EventHandler<AppId>,
) -> AnyElement {
    if is_connected {
        return div()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .flex()
                    .h_7()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(
                DrawnCheck::new()
                    .tone(DrawnCheckTone::Success)
                    .entrance(DrawnCheckEntrance::Draw)
                    .starts_at_rest(starts_at_rest),
            )
            .child("Connected")
            .into_any_element();
    }
    Button::new()
        .look(pressed_solid_of(is_pressed))
        .r#type("button")
        .size(ButtonSize::Sm)
        .on_click({
            let app = app.clone();
            move |_| on_connect.call(app.id)
        })
        .child(format!("Connect {}", app.name))
        .into_any_element()
}

struct TileCard {
    key: Key,
    app: AppEntry,
    is_connected: bool,
    is_pressed: bool,
    on_connect: EventHandler<AppId>,
}

roots!(TileCard);

impl TileCard {
    #[track_caller]
    pub fn new(app: AppEntry) -> Self {
        Self {
            key: Key::here(),
            app,
            is_connected: false,
            is_pressed: false,
            on_connect: Callback::new(|_| {}),
        }
    }

    pub fn is_connected(mut self, is_connected: bool) -> Self {
        self.is_connected = is_connected;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(AppId) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }
}

impl RenderRoots for TileCard {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            app,
            is_connected,
            is_pressed,
            on_connect,
            ..
        } = self;

        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_at_rest = !has_rendered.cloned();
        let swap_key = state_word_of(is_connected);
        let action = Drawing::new({
            let app = app.clone();
            move || {
                connect_view_of(
                    is_connected,
                    app,
                    is_pressed,
                    starts_at_rest,
                    on_connect.clone(),
                )
            }
        });
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(BrandTile::new().brand(app.brand).size(BrandTileSize::Md))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(app.name),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(app.line),
            )
            .child(
                Swap::new()
                    .look(Look::new().self_start())
                    .swap_key(swap_key)
                    .content(move || action.clone()),
            )
    }
}

pub struct AppTile {
    key: Key,
    app: AppEntry,
    anchor: Anchor,
    is_active: bool,
    is_dimmed: bool,
    is_connected: bool,
    is_tab_stop: bool,
    is_pressed: bool,
    on_activate: EventHandler<AppId>,
    on_connect: EventHandler<AppId>,
    on_walk: EventHandler<(AppId, KeyDownEvent)>,
}

component!(AppTile);

#[allow(dead_code)]
impl AppTile {
    #[track_caller]
    pub fn new(app: AppEntry, anchor: Anchor) -> Self {
        Self {
            key: Key::here(),
            app,
            anchor,
            is_active: false,
            is_dimmed: false,
            is_connected: false,
            is_tab_stop: false,
            is_pressed: false,
            on_activate: Callback::new(|_| {}),
            on_connect: Callback::new(|_| {}),
            on_walk: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn is_connected(mut self, is_connected: bool) -> Self {
        self.is_connected = is_connected;
        self
    }

    pub fn is_tab_stop(mut self, is_tab_stop: bool) -> Self {
        self.is_tab_stop = is_tab_stop;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_activate(mut self, on_activate: impl Fn(AppId) + 'static) -> Self {
        self.on_activate = Callback::new(on_activate);
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(AppId) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_walk(mut self, on_walk: impl Fn((AppId, KeyDownEvent)) + 'static) -> Self {
        self.on_walk = Callback::new(on_walk);
        self
    }
}

impl RenderOnce for AppTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            app,
            anchor,
            is_active,
            is_dimmed,
            is_connected,
            is_tab_stop,
            is_pressed,
            on_activate,
            on_connect,
            on_walk,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let lift = lift_of(should_reduce_motion());
        let card = use_presence(window, cx, is_active, lift);
        let state_word = state_word_of(is_connected);
        let label = format!("{}, {state_word}", app.name);
        let tab_index = tab_index_of(is_tab_stop);
        let tone = tone_of(is_active, is_dimmed);
        let own_tile_look = cn([tile_look(), tone]);
        let anchor_look = anchor_look_of(anchor);
        let own_card_look = cn([card_look(), anchor_look]);
        let app_key = app.id.key();
        let enter_tile = {
            let app = app.clone();
            let on_activate = on_activate.clone();
            move |event: PointerEvent| {
                let is_mouse = event.pointer_type() == "mouse";
                if is_mouse {
                    on_activate.call(app.id);
                }
            }
        };
        let handle_keys = {
            let app = app.clone();
            let on_connect = on_connect.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if !is_connect_key(&key) {
                    on_walk.call((app.id, event));
                    return;
                }
                prevent_default();
                on_connect.call(app.id);
            }
        };
        html::tag()
            .look(Look::new().relative())
            .on_pointer_enter(enter_tile)
            .child(
                html::button()
                    .look(own_tile_look)
                    .data(format!("app-tile={app_key}"), true)
                    .aria_label(label)
                    .tabindex(tab_index)
                    .on_focus_in({
                        let app = app.clone();
                        let on_activate = on_activate.clone();
                        move |_| on_activate.call(app.id)
                    })
                    .on_click({
                        let app = app.clone();
                        move |_| on_activate.call(app.id)
                    })
                    .on_key_down(handle_keys)
                    .child(BrandTile::new().brand(app.brand).size(BrandTileSize::Xxl))
                    .when(is_connected, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().absolute().right_neg_1().top_neg_1())
                                .child(DrawnCheck::new().tone(DrawnCheckTone::Success)),
                        )
                    }),
            )
            .when(card.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([own_card_look, card.look()]))
                        .children(
                            TileCard::new(app)
                                .is_connected(is_connected)
                                .is_pressed(is_pressed)
                                .on_connect(move |event| on_connect.call(event))
                                .roots(window, cx),
                        )
                        .carried(card),
                )
            })
    }
}
