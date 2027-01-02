use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CandlestickChartIcon, Icon, ListIcon, ListOrderedIcon, PauseIcon, PlayIcon, ReceiptIcon,
    WalletIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::format::{money_of, signed_money_of};
use super::looks::move_look_of;
use super::model::{Desk, PANES, Pane};

fn tab_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_5())
}

fn tab_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn icon_of(pane: Pane) -> Icon {
    match pane {
        Pane::Markets => ListIcon,
        Pane::Chart => CandlestickChartIcon,
        Pane::Book => ListOrderedIcon,
        Pane::Trade => ReceiptIcon,
        Pane::Account => WalletIcon,
    }
}

fn running_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause prices";
    }
    "Resume prices"
}

/// Wide enough to push the badge to a line of its own on a narrow desk.
const NARROW_BASIS: f32 = 0.8;

struct Figure {
    key: Key,
    label: &'static str,
    value: String,
    value_look: Look,
    look: Look,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
            value_look: Look::new(),
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn value_look(mut self, value_look: Look) -> Self {
        self.value_look = value_look;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Figure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            value_look,
            look,
            ..
        } = self;

        div()
            .look(cn([
                Look::new().flex().flex_col().line_height(relative(1.25)),
                look,
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                        value_look,
                    ]))
                    .child(value),
            )
    }
}

pub struct DeskHeader {
    key: Key,
    desk: Signal<Desk>,
}

component!(DeskHeader);

#[allow(dead_code)]
impl DeskHeader {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for DeskHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let equity = money_of(desk.read().equity());
        let power = money_of(desk.read().buying_power());
        let gain = desk.read().open_gain();
        let realized = desk.read().realized;
        let is_running = desk.read().is_running;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_1p5()
                    .rounded(theme().radius_lg)
                    .px_3()
                    .py_2()
                    .at_container(px(512.0), |look| look.flex_nowrap()),
            )
            .child(div().look(Look::new().sr_only()).child("Trading desk"))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_basis(relative(NARROW_BASIS))
                            .items_center()
                            .gap_5()
                            .overflow_hidden()
                            .at_container(px(512.0), |look| look.flex_basis(px(0.0))),
                    )
                    .child(Figure::new().label("Equity").value(equity))
                    .child(
                        Figure::new()
                            .label("Open gain")
                            .value(signed_money_of(gain))
                            .value_look(move_look_of(gain >= 0)),
                    )
                    .child(
                        Figure::new()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(672.0), |look| look.flex()),
                            )
                            .label("Closed gain")
                            .value(signed_money_of(realized))
                            .value_look(move_look_of(realized >= 0)),
                    )
                    .child(
                        Figure::new()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(672.0), |look| look.flex()),
                            )
                            .label("Buying power")
                            .value(power),
                    ),
            )
            .child(
                Badge::new()
                    .look(
                        Look::new()
                            .order(9999)
                            .at_container(px(512.0), |look| look.order(0)),
                    )
                    .variant(BadgeVariant::Secondary)
                    .child("Simulated prices"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label(running_label_of(is_running))
                    .on_click(move |_| desk.write().toggle_running())
                    .map(|parent| {
                        if is_running {
                            return parent.child(PauseIcon::new());
                        }
                        parent.child(PlayIcon::new())
                    }),
            )
    }
}

pub struct PaneTabs {
    key: Key,
    desk: Signal<Desk>,
}

component!(PaneTabs);

#[allow(dead_code)]
impl PaneTabs {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for PaneTabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let shown = desk.read().pane;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .flex()
                    .flex_shrink_0()
                    .gap_1()
                    .rounded(theme().radius_lg)
                    .px_1()
                    .py_1()
                    .at_container(px(1024.0), |look| look.hidden()),
            )
            .role(Role::Navigation)
            .aria_label("Panels")
            .children(PANES.into_iter().map(|pane| {
                html::button()
                    .key(pane.label())
                    .look(cn([tab_look(), tab_look_of(pane == shown)]))
                    .aria_pressed(pane == shown)
                    .on_click({
                        let desk = desk.clone();
                        let pane = pane.clone();
                        move |_| desk.write().show_pane(pane)
                    })
                    .child(icon_of(pane).draw().into_any_element())
                    .child(pane.label())
            }))
    }
}
