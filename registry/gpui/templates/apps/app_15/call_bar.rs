use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{
    ChevronsUpDownIcon, MicIcon, MicOffIcon, PhoneIcon, PhoneOffIcon, VideoIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger, Side,
};

use super::face::Face;
use super::model::{ME, Office, STATUSES, clock_of, room_of};

fn bar_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .mx_3()
        .mb_3()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn me_button_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_1()
        .pr_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn mic_label_of(has_mic: bool) -> &'static str {
    if has_mic {
        return "Mute yourself";
    }
    "Turn the microphone on"
}

fn camera_label_of(has_camera: bool) -> &'static str {
    if has_camera {
        return "Turn the camera off";
    }
    "Turn the camera on"
}

fn tool_look_of(is_on: bool) -> ButtonVariant {
    if is_on {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

struct MyStatus {
    key: Key,
    office: Signal<Office>,
}

component!(MyStatus);

impl MyStatus {
    #[track_caller]
    pub fn new(office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            office,
        }
    }
}

impl RenderOnce for MyStatus {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { office, .. } = self;

        let office = office;
        let status = office.read().status;
        let room = room_of(office.read().my_room).name;
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(me_button_look())
                    .aria_label(format!("Your status: {}", status.label()))
                    .child(Face::new(status).name(ME))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .block()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(format!("You are in {room}")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .block()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(status.label()),
                            ),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .side(Side::Top)
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(status.label())
                            .on_value_change(move |label: String| {
                                office.write().change_status(&label)
                            })
                            .children(STATUSES.into_iter().map(|choice| {
                                DropdownMenuRadioItem::new()
                                    .key(choice.label())
                                    .value(choice.label())
                                    .close_on_click(true)
                                    .child(div().look(cn([
                                        Look::new().size_2().rounded_full(),
                                        choice.dot(),
                                    ])))
                                    .child(choice.label())
                            })),
                    ),
            )
    }
}

struct CallTools {
    key: Key,
    seconds: u32,
    office: Signal<Office>,
}

roots!(CallTools);

impl CallTools {
    #[track_caller]
    pub fn new(office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            seconds: 0,
            office,
        }
    }

    pub fn seconds(mut self, seconds: u32) -> Self {
        self.seconds = seconds;
        self
    }
}

impl RenderRoots for CallTools {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            seconds, office, ..
        } = self;

        let office = office;
        let has_mic = office.read().has_mic;
        let has_camera = office.read().has_camera;
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .px_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular()
                            .at_container(px(512.0), |look| look.block()),
                    )
                    .child(clock_of(seconds)),
            )
            .child(
                Button::new()
                    .variant(tool_look_of(has_mic))
                    .size(ButtonSize::Icon)
                    .aria_label(mic_label_of(has_mic))
                    .aria_pressed(has_mic)
                    .aria_keyshortcuts("M")
                    .on_click({
                        let office = office.clone();
                        move |_| office.write().toggle_mic()
                    })
                    .map(|parent| {
                        if has_mic {
                            return parent.child(MicIcon::new());
                        }
                        parent.child(MicOffIcon::new())
                    }),
            )
            .child(
                Button::new()
                    .variant(tool_look_of(has_camera))
                    .size(ButtonSize::Icon)
                    .aria_label(camera_label_of(has_camera))
                    .aria_pressed(has_camera)
                    .aria_keyshortcuts("V")
                    .on_click({
                        let office = office.clone();
                        move |_| office.write().toggle_camera()
                    })
                    .child(VideoIcon::new()),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().destructive_ink))
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| office.write().leave_call())
                    .child(PhoneOffIcon::new())
                    .child(
                        div()
                            .look(Look::new().sr_only().at_container(px(512.0), |look| {
                                look.relative()
                                    .w_auto()
                                    .h_auto()
                                    .overflow_visible()
                                    .visible()
                            }))
                            .child("Leave the call"),
                    ),
            )
    }
}

pub struct CallBar {
    key: Key,
    office: Signal<Office>,
}

component!(CallBar);

#[allow(dead_code)]
impl CallBar {
    #[track_caller]
    pub fn new(office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            office,
        }
    }
}

impl RenderOnce for CallBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { office, .. } = self;

        let office = office;
        let call = office.read().call;
        let can_call = office.read().can_call();
        div()
            .look(bar_look())
            .role(Role::Group)
            .aria_label("You")
            .child(MyStatus::new(office))
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_1())
                    .map(|parent| {
                        if let Some(seconds) = call {
                            return parent.children(
                                CallTools::new(office).seconds(seconds).roots(window, cx),
                            );
                        }
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .disabled(!can_call)
                                .on_click(move |_| office.write().join_call())
                                .child(PhoneIcon::new())
                                .child(
                                    div()
                                        .look(Look::new().sr_only().at_container(
                                            px(512.0),
                                            |look| {
                                                look.relative()
                                                    .w_auto()
                                                    .h_auto()
                                                    .overflow_visible()
                                                    .visible()
                                            },
                                        ))
                                        .child("Join the call"),
                                ),
                        )
                    }),
            )
    }
}
