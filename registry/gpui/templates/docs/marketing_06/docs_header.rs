use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::PRODUCT;

fn home_link_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

fn current_of(is_home: bool) -> Option<&'static str> {
    if is_home {
        return Some("page");
    }
    None
}

pub struct DocsHeader {
    key: Key,
    is_home: bool,
    pressed: Option<&'static str>,
    can_replay: bool,
    on_open_home: EventHandler<()>,
    on_open_menu: EventHandler<()>,
    on_replay: EventHandler<()>,
}

component!(DocsHeader);
ndekoui_gpui::default_new!(DocsHeader);

#[allow(dead_code)]
impl DocsHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_home: false,
            pressed: None,
            can_replay: false,
            on_open_home: Callback::new(|_| {}),
            on_open_menu: Callback::new(|_| {}),
            on_replay: Callback::new(|_| {}),
        }
    }

    pub fn is_home(mut self, is_home: bool) -> Self {
        self.is_home = is_home;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_open_home(mut self, on_open_home: impl Fn(()) + 'static) -> Self {
        self.on_open_home = Callback::new(on_open_home);
        self
    }

    pub fn on_open_menu(mut self, on_open_menu: impl Fn(()) + 'static) -> Self {
        self.on_open_menu = Callback::new(on_open_menu);
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }
}

impl RenderOnce for DocsHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_home,
            pressed,
            can_replay,
            on_open_home,
            on_open_menu,
            on_replay,
            ..
        } = self;

        let is_pressed = pressed == Some("brand");
        let pressed_look = pressed_quiet_of(is_pressed);
        let home_look = cn([home_link_look(), focus_ring(), pressed_look]);
        let open_home = move |_: ClickEvent| {
            prevent_default();
            on_open_home.call(());
        };
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .h(rems(3.5))
                    .flex_shrink_0()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .at_container(px(672.0), |look| look.px_6()),
            )
            .when(!is_home, |parent| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .ml_neg_1p5()
                                .at_container(px(768.0), |look| look.hidden()),
                        )
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Icon)
                        .aria_label("Open the docs menu")
                        .data("sheet-trigger", true)
                        .on_click(move |_| on_open_menu.call(()))
                        .child(MenuIcon::new()),
                )
            })
            .child(
                html::anchor()
                    .look(home_look)
                    .href("#home")
                    .when_some(current_of(is_home), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click(open_home)
                    .child(
                        CompanyMark::new()
                            .seed(PRODUCT.name)
                            .size(CompanyMarkSize::Lg),
                    )
                    .child(PRODUCT.name)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child("Docs"),
                    ),
            )
            .child(
                Badge::new()
                    .look(Look::new().tabular())
                    .variant(BadgeVariant::Secondary)
                    .child(PRODUCT.version),
            )
            .child(div().look(Look::new().flex_1()))
            .child(
                ReplayButton::new()
                    .is_shown(can_replay)
                    .on_replay(move |event| on_replay.call(event))
                    .label("Replay"),
            )
    }
}
