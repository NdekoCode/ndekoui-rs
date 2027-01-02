use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::{clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Presence {
    Online,
    Away,
    Hidden,
}

impl Presence {
    fn parse(value: &str) -> Self {
        match value {
            "away" => Self::Away,
            "hidden" => Self::Hidden,
            _ => Self::Online,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Away => "away",
            Self::Hidden => "hidden",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Away => "Away",
            Self::Hidden => "Shown as offline",
        }
    }

    fn dot(self) -> Look {
        match self {
            Self::Online => Look::new().bg(theme().success),
            Self::Away => Look::new().bg(theme().warning),
            Self::Hidden => Look::new().bg(theme().muted_foreground.opacity(0.6)),
        }
    }
}

fn presence_segments() -> Vec<Segment> {
    vec![
        Segment::new("online", "Online"),
        Segment::new("away", "Away"),
        Segment::new("hidden", "Hidden"),
    ]
}

fn length_segments() -> Vec<Segment> {
    vec![
        Segment::new("25", "25 min"),
        Segment::new("50", "50 min"),
        Segment::new("90", "90 min"),
    ]
}

fn seconds_of(length: &str) -> u32 {
    let minutes: u32 = length.parse().unwrap_or(25);
    minutes * 60
}

fn hint_of(presence: Presence, seconds_left: u32) -> String {
    if seconds_left > 0 {
        let clock = clock_of(seconds_left);
        return format!("Focusing, {clock} left");
    }
    presence.label().to_string()
}

fn dot_of(presence: Presence, is_focusing: bool) -> Look {
    if is_focusing {
        return Look::new().bg(theme().info);
    }
    presence.dot()
}

fn face_dot_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().card)
        .absolute()
        .right_neg_0p5()
        .bottom_neg_0p5()
        .size_2p5()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn section_look() -> Look {
    Look::new().flex().flex_col().gap_2()
}

fn heading_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

pub struct UserMenu12 {
    key: Key,
}

component!(UserMenu12);
ndekoui_gpui::default_new!(UserMenu12);

#[allow(dead_code)]
impl UserMenu12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_signal(window, cx, || Presence::Online);
        let length = use_signal(window, cx, || "25".to_string());
        let is_muted = use_signal(window, cx, || true);
        let seconds_left = use_countdown(window, cx);
        let is_focusing = seconds_left() > 0;
        let hint = hint_of(presence(), seconds_left());
        let face_dot = cn([face_dot_look(), dot_of(presence(), is_focusing)]);
        FaceStage::new().child(
            Popover::new()
                .child(
                    PopoverTrigger::new()
                        .look(face_trigger_look())
                        .child(
                            Face::new()
                                .name("Tove Amsel")
                                .hint(hint)
                                .child(div().look(face_dot)),
                        )
                        .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                )
                .child(
                    PopoverContent::new()
                        .look(Look::new().flex().w_72().flex_col().gap_4().p_3())
                        .align(Align::Start)
                        .child(
                            div()
                                .look(section_look())
                                .child(div().look(heading_look()).child("Presence"))
                                .child(
                                    Segments::new()
                                        .look(Look::new().w_full())
                                        .label("Presence")
                                        .value(presence().value())
                                        .segments(presence_segments())
                                        .item_look(Look::new().flex_1())
                                        .on_value_change(move |value: String| {
                                            presence.set(Presence::parse(&value))
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .look(section_look())
                                .child(div().look(heading_look()).child("Focus"))
                                .map(|parent| {
                                    if is_focusing {
                                        return parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().info.opacity(0.1))
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_3()
                                                        .rounded(theme().radius_lg)
                                                        .p_3(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().info_foreground)
                                                                .text_lg()
                                                                .line_height(rems(1.75))
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .tabular(),
                                                        )
                                                        .child(clock_of(seconds_left())),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Outline)
                                                        .on_click(move |_| seconds_left.set(0))
                                                        .child("End focus"),
                                                ),
                                        );
                                    }
                                    parent
                                        .child(
                                            Segments::new()
                                                .look(Look::new().w_full())
                                                .label("Length of the focus")
                                                .value(length())
                                                .segments(length_segments())
                                                .item_look(Look::new().flex_1())
                                                .on_value_change({
                                                    let length = length.clone();
                                                    move |value: String| length.set(value)
                                                }),
                                        )
                                        .child(
                                            Button::new()
                                                .look(Look::new().w_full())
                                                .on_click(move |_| {
                                                    seconds_left.set(seconds_of(&length()))
                                                })
                                                .child("Start focus"),
                                        )
                                }),
                        )
                        .child(
                            html::label()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .text_size(px(13.0)),
                                )
                                .child("Hold notifications while I focus")
                                .child(
                                    Switch::new()
                                        .checked(is_muted())
                                        .on_checked_change(move |next: bool| is_muted.set(next)),
                                ),
                        ),
                ),
        )
    }
}
