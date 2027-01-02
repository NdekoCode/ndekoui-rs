use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

pub struct PageHeader {
    key: Key,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_menu: EventHandler<()>,
}

component!(PageHeader);
ndekoui_gpui::default_new!(PageHeader);

#[allow(dead_code)]
impl PageHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_open_menu: Callback::new(|_| {}),
        }
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }

    pub fn on_open_menu(mut self, on_open_menu: impl Fn(()) + 'static) -> Self {
        self.on_open_menu = Callback::new(on_open_menu);
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            can_replay,
            on_replay,
            on_open_menu,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h_12()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3(),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .at_container(px(768.0), |look| look.hidden()),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .data("menu-open", true)
                    .aria_label("Open the sections")
                    .aria_haspopup("dialog")
                    .on_click(move |_| on_open_menu.call(()))
                    .child(MenuIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .pl_1()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Overview"),
            )
            .child(
                Badge::new()
                    .variant(BadgeVariant::Secondary)
                    .child("Illustrative data"),
            )
            .child(
                div().look(Look::new().ml_auto()).child(
                    ReplayButton::new()
                        .is_shown(can_replay)
                        .on_replay(move |event| on_replay.call(event))
                        .label("Replay"),
                ),
            )
    }
}
