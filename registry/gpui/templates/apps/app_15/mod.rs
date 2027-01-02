pub mod call_bar;
pub mod data;
pub mod dom;
pub mod face;
pub mod floor;
pub mod model;
pub mod people;
pub mod room_panel;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::call_bar::CallBar;
use self::floor::Floor;
use self::model::{Office, room_of};
use self::people::People;
use self::room_panel::{RoomPanel, close_room};

const TICK_MS: u64 = 1_000;

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .z(10)
        .h(relative(0.7))
        .rounded_t(theme().radius_2xl)
        .shadow_lg()
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .at_container(px(1024.0), |look| {
            look.ring(theme().hairline, theme().border)
                .relative()
                .z(0)
                .my_3()
                .mr_3()
                .h_auto()
                .w_80()
                .flex_shrink_0()
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
        .starting(|look| look.translate_y(rems(1.0)).opacity(0.0))
}

fn side_look_of(is_people: bool) -> Look {
    if is_people {
        return Look::new().flex();
    }
    Look::new()
        .hidden()
        .at_container(px(768.0), |look| look.flex())
}

fn floor_look_of(is_people: bool) -> Look {
    if is_people {
        return Look::new()
            .hidden()
            .at_container(px(768.0), |look| look.flex());
    }
    Look::new().flex()
}

fn panel_look_of(has_picked: bool) -> Look {
    if has_picked {
        return Look::new();
    }
    Look::new()
        .hidden()
        .at_container(px(1024.0), |look| look.block())
}

fn act_on_key(event: &KeyDownEvent, office: Signal<Office>) {
    if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
        return;
    }
    let key = html::key_of(&event).to_string();
    match key.as_str() {
        "m" | "M" => office.write().toggle_mic(),
        "v" | "V" => office.write().toggle_camera(),
        "Escape" => close_room(office),
        _ => {}
    }
}

pub struct App15 {
    key: Key,
}

component!(App15);
ndekoui_gpui::default_new!(App15);

#[allow(dead_code)]
impl App15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let office = use_signal(window, cx, Office::new);
        let tab = use_signal(window, cx, || "floor".to_string());
        use_cleanup_effect(window, cx, {
            let office = office.clone();
            move || {
                let timer = start_interval(
                    {
                        let office = office.clone();
                        move || office.write().tick()
                    },
                    TICK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let is_people = tab() == "people";
        let selected = office.read().selected;
        let has_picked = office.read().has_picked;
        let present = office.read().present_text();
        let message = office.read().spoken.clone();
        let choose = {
            let office = office.clone();
            let tab = tab.clone();
            move |id: String| {
                tab.set(id);
                office.write().close();
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_key_down({
                let office = office.clone();
                move |event: KeyDownEvent| act_on_key(&event, office)
            })
            .child(
                div()
                    .look(Look::new().relative().flex().h_full())
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .w_full()
                                    .flex_shrink_0()
                                    .flex_col()
                                    .gap_3()
                                    .px_1()
                                    .pt_3()
                                    .at_container(px(768.0), |look| look.w_64()),
                                side_look_of(is_people),
                            ]))
                            .role(Role::Complementary)
                            .aria_label("People")
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2p5().px_3())
                                    .child(
                                        CompanyMark::new()
                                            .look(Look::new().size_7().rounded(theme().radius_md))
                                            .seed("Lantern Office"),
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
                                                            .font_weight(FontWeight::SEMIBOLD),
                                                    )
                                                    .child("Lantern Office"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(present),
                                            ),
                                    ),
                            )
                            .child(People::new(office))
                            .child(
                                div().look(
                                    Look::new()
                                        .h(rems(7.0))
                                        .flex_shrink_0()
                                        .at_container(px(768.0), |look| look.hidden()),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .pb(rems(7.0))
                                    .at_container(px(768.0), |look| look.pb_0()),
                                floor_look_of(is_people),
                            ]))
                            .role(Role::Main)
                            .child(Floor::new(office))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .at_container(px(768.0), |look| look.block()),
                                    )
                                    .child(CallBar::new(office)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .bottom_0()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .at_container(px(768.0), |look| look.hidden()),
                            )
                            .child(
                                Segments::new()
                                    .look(Look::new().self_center())
                                    .label("View")
                                    .value(tab())
                                    .segments(vec![
                                        Segment::new("floor", "Floor"),
                                        Segment::new("people", "People"),
                                    ])
                                    .on_value_change(choose),
                            )
                            .child(CallBar::new(office)),
                    )
                    .when_some(selected, |parent, id| {
                        parent.child(
                            div()
                                .look(cn([panel_look(), panel_look_of(has_picked)]))
                                .role(Role::Complementary)
                                .aria_label("Room")
                                .child(RoomPanel::new(room_of(id), office)),
                        )
                    }),
            )
            .child(LiveRegion::new().message(message))
    }
}
