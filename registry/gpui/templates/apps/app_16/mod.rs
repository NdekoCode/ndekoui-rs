pub mod data;
pub mod model;
pub mod parts;
pub mod shelf;
pub mod stage;
pub mod top_bar;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::model::Studio;
use self::parts::{PartOptions, PartTabs};
use self::shelf::Shelf;
use self::stage::Stage;
use self::top_bar::TopBar;

fn act_on_key(event: &KeyDownEvent, studio: Signal<Studio>) {
    let key = html::key_of(&event).to_string();
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.control || modifiers.platform;
    if !is_command {
        studio.write().press_key(&key);
        return;
    }
    if !key.eq_ignore_ascii_case("z") {
        return;
    }
    prevent_default();
    if modifiers.shift {
        studio.write().redo();
        return;
    }
    studio.write().undo();
}

pub struct App16 {
    key: Key,
}

component!(App16);
ndekoui_gpui::default_new!(App16);

#[allow(dead_code)]
impl App16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let studio = use_signal(window, cx, Studio::new);
        let message = studio.read().spoken.clone();
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .flex_col()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_key_down({
                let studio = studio.clone();
                move |event: KeyDownEvent| act_on_key(&event, studio)
            })
            .child(TopBar::new(studio))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .at_container(px(768.0), |look| look.flex_row().px_3()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_h_0().min_w_0().flex_1().flex_col())
                            .role(Role::Main)
                            .child(Stage::new(studio))
                            .child(Shelf::new(studio)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .flex()
                                    .h(relative(0.42))
                                    .flex_shrink_0()
                                    .flex_col()
                                    .gap_2()
                                    .rounded_t(theme().radius_2xl)
                                    .pt_2()
                                    .at_container(px(768.0), |look| {
                                        look.ring(theme().hairline, theme().border)
                                            .h_auto()
                                            .w_96()
                                            .flex_row()
                                            .rounded(theme().radius_xl)
                                            .p_3()
                                            .shadow_css(&[BoxShadow::new(
                                                px(0.0),
                                                px(1.0),
                                                black().opacity(0.04),
                                            )
                                            .blur_radius(px(2.0))])
                                    })
                                    .at_container(px(1024.0), |look| look.w(rems(28.0))),
                            )
                            .role(Role::Complementary)
                            .aria_label("Parts of the avatar")
                            .child(PartTabs::new(studio))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_h_0()
                                            .min_w_0()
                                            .flex_1()
                                            .overflow_y_scroll()
                                            .px_2()
                                            .pb_3()
                                            .at_container(px(768.0), |look| look.px_0().pb_0()),
                                    )
                                    .child(PartOptions::new(studio)),
                            ),
                    ),
            )
            .child(
                div().look(
                    Look::new()
                        .h_3()
                        .flex_shrink_0()
                        .below_container(px(768.0), |look| look.hidden()),
                ),
            )
            .child(LiveRegion::new().message(message))
    }
}
