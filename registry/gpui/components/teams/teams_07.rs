use gpui::FocusHandle;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::icons::{ArrowLeftIcon, CheckIcon, CopyIcon, InfoIcon, MailIcon};
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::people::{Member, member_by_id, presence_meta_of, role_meta_of};
use super::parts::presence_avatar::{PresenceAvatar, PresenceSize};
use super::parts::swap::Swap;
use super::parts::team_tile::{TeamTile, TileSize};
use super::parts::teams::TEAMS;

const WEEK_MINUTES: u32 = 1885;
const WEEK_TARGET_MINUTES: u32 = 2400;
const COPIED_RESET_MS: u64 = 1600;

const FLIP: Transition = Transition::spring(0.5, 0.0);
const FADE: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

fn face_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FaceLook {
    rotate_y: f64,
    opacity: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FaceMotion {
    front: FaceLook,
    back: FaceLook,
    transition: Transition,
}

fn member() -> Member {
    member_by_id("leo")
}

fn format_minutes(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

fn week_share_of(minutes: u32, target: u32) -> f64 {
    let share = f64::from(minutes) / f64::from(target);
    share.min(1.0)
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Email copied";
    }
    "Copy email"
}

fn copy_glyph_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return CheckIcon::new()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .size_3p5(),
            )
            .into_any_element();
    }
    CopyIcon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
}

fn face_motion_of(is_flipped: bool, should_reduce_motion: bool) -> FaceMotion {
    if should_reduce_motion {
        return reduced_faces_of(is_flipped);
    }
    flipped_faces_of(is_flipped)
}

fn flipped_faces_of(is_flipped: bool) -> FaceMotion {
    if is_flipped {
        return FaceMotion {
            front: FaceLook {
                rotate_y: -180.0,
                opacity: 1.0,
            },
            back: FaceLook {
                rotate_y: 0.0,
                opacity: 1.0,
            },
            transition: FLIP,
        };
    }
    FaceMotion {
        front: FaceLook {
            rotate_y: 0.0,
            opacity: 1.0,
        },
        back: FaceLook {
            rotate_y: 180.0,
            opacity: 1.0,
        },
        transition: FLIP,
    }
}

fn reduced_faces_of(is_flipped: bool) -> FaceMotion {
    if is_flipped {
        return FaceMotion {
            front: FaceLook {
                rotate_y: 0.0,
                opacity: 0.0,
            },
            back: FaceLook {
                rotate_y: 0.0,
                opacity: 1.0,
            },
            transition: FADE,
        };
    }
    FaceMotion {
        front: FaceLook {
            rotate_y: 0.0,
            opacity: 1.0,
        },
        back: FaceLook {
            rotate_y: 0.0,
            opacity: 0.0,
        },
        transition: FADE,
    }
}

/// A turn around the vertical axis: the face narrows, and is gone once it shows its back.
#[track_caller]
fn use_face_look(
    window: &mut Window,
    cx: &mut App,
    look: FaceLook,
    transition: Transition,
) -> Look {
    let turn = use_moving_value(window, cx, look.rotate_y, &transition, 0.0);
    let opacity = use_moving_value(window, cx, look.opacity, &transition, 0.0);
    let facing = turn.to_radians().cos();
    let is_turned_away = facing <= 0.0;
    let width = facing.max(0.0);
    Look::new()
        .scale_x(width as f32)
        .opacity(opacity as f32)
        .when(is_turned_away, Look::invisible)
}

fn focus_flip_button(button: Option<FocusHandle>) {
    let Some(button) = button else {
        return;
    };
    spawn(async move {
        control::focus(&button);
    });
}

struct FrontFace {
    key: Key,
    on_flip: EventHandler<()>,
    on_button_mounted: EventHandler<FocusHandle>,
}

roots!(FrontFace);

impl FrontFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_flip: Callback::new(|_| {}),
            on_button_mounted: Callback::new(|_| {}),
        }
    }

    pub fn on_flip(mut self, on_flip: impl Fn(()) + 'static) -> Self {
        self.on_flip = Callback::new(on_flip);
        self
    }

    pub fn on_button_mounted(mut self, on_button_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_button_mounted = Callback::new(on_button_mounted);
        self
    }
}

impl RenderRoots for FrontFace {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            on_flip,
            on_button_mounted,
            ..
        } = self;

        let member = member();
        let role = role_meta_of(member.role);
        let role_style = Look::new().var("chip", css_color(role.color));
        let mail = format!("mailto:{}", member.email);
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .text_center(),
                    )
                    .child(PresenceAvatar::new(member).size(PresenceSize::Lg))
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(member.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(member.title),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([
                                role_style,
                                Look::new()
                                    .using(|look, vars| {
                                        look.chip_3d(vars.color_or("chip", vars.current()))
                                    })
                                    .flex()
                                    .h_5()
                                    .items_center()
                                    .rounded(theme().radius_md)
                                    .px_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            ]))
                            .child(role.label),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Button::new()
                            .look(Look::new().flex_1())
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .href(mail)
                            .child(MailIcon::new())
                            .child("Message"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().flex_1())
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_flip.call(()))
                            .on_mounted(move |event| on_button_mounted.call(event))
                            .child(InfoIcon::new())
                            .child("Details"),
                    ),
            )
    }
}

struct BackFace {
    key: Key,
    on_flip: EventHandler<()>,
    on_button_mounted: EventHandler<FocusHandle>,
}

roots!(BackFace);

impl BackFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_flip: Callback::new(|_| {}),
            on_button_mounted: Callback::new(|_| {}),
        }
    }

    pub fn on_flip(mut self, on_flip: impl Fn(()) + 'static) -> Self {
        self.on_flip = Callback::new(on_flip);
        self
    }

    pub fn on_button_mounted(mut self, on_button_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_button_mounted = Callback::new(on_button_mounted);
        self
    }
}

impl RenderRoots for BackFace {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            on_flip,
            on_button_mounted,
            ..
        } = self;

        let member = member();
        let is_copied = use_signal(window, cx, || false);
        let copied = is_copied();
        let share = week_share_of(WEEK_MINUTES, WEEK_TARGET_MINUTES);
        let bar_style = Look::new().scale_x(share as f32);
        let presence = presence_meta_of(member.presence);
        let copy_email = move |_| {
            is_copied.set(true);
            start_timeout(
                {
                    let is_copied = is_copied.clone();
                    move || is_copied.set(false)
                },
                COPIED_RESET_MS,
            );
        };
        let member_teams = TEAMS
            .iter()
            .filter(|team| team.member_ids.contains(&member.id));
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_neg_1p5(),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Back to the card")
                            .on_click(move |_| on_flip.call(()))
                            .on_mounted(move |event| on_button_mounted.call(event))
                            .child(ArrowLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(member.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(presence.label),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_3()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Email"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_1())
                                    .child(div().look(Look::new().truncate()).child(member.email))
                                    .child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .size_6(),
                                            )
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(copy_label_of(copied))
                                            .on_click(copy_email)
                                            .child(
                                                Swap::new()
                                                    .swap_key(copied.to_string())
                                                    .content(move || copy_glyph_of(copied)),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Local time"),
                            )
                            .child(div().look(Look::new().tabular()).child("14:32 in Lisbon")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Teams"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .children(member_teams.map(|team| {
                                        html::tag()
                                            .key(team.id)
                                            .look(Look::new().flex())
                                            .title(team.name)
                                            .child(
                                                TeamTile::new()
                                                    .name(team.name)
                                                    .color(team.color)
                                                    .size(TileSize::Sm),
                                            )
                                            .child(
                                                div().look(Look::new().sr_only()).child(team.name),
                                            )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("This week"),
                                    )
                                    .child(
                                        html::inline()
                                            .look(Look::new().tabular())
                                            .child(format!("{} ", format_minutes(WEEK_MINUTES)))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground),
                                                    )
                                                    .child("of 40h"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.06))
                                            .h_1p5()
                                            .overflow_hidden()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true)
                                    .child(
                                        div().look(cn([
                                            bar_style,
                                            Look::new()
                                                .bg(theme().primary)
                                                .h_full()
                                                .origin(0.0, 0.5)
                                                .rounded_full(),
                                        ])),
                                    ),
                            ),
                    ),
            )
    }
}

pub struct Teams07 {
    key: Key,
}

component!(Teams07);
ndekoui_gpui::default_new!(Teams07);

#[allow(dead_code)]
impl Teams07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_flipped = use_signal(window, cx, || false);
        let was_flipped_by_person = use_hook(window, cx, || CopyValue::new(false));
        let front_button = use_signal(window, cx, || None::<FocusHandle>);
        let back_button = use_signal(window, cx, || None::<FocusHandle>);
        use_effect(window, cx, {
            let back_button = back_button.clone();
            let front_button = front_button.clone();
            let is_flipped = is_flipped.clone();
            let was_flipped_by_person = was_flipped_by_person.clone();
            move || {
                let flipped = is_flipped();
                if !*was_flipped_by_person.peek() {
                    return;
                }
                if flipped {
                    focus_flip_button(back_button.peek().clone());
                    return;
                }
                focus_flip_button(front_button.peek().clone());
            }
        });
        let flipped = is_flipped();
        let faces = face_motion_of(flipped, should_reduce_motion());
        let front_style = use_face_look(window, cx, faces.front, faces.transition);
        let back_style = use_face_look(window, cx, faces.back, faces.transition);
        let flip = move |()| {
            was_flipped_by_person.set(true);
            is_flipped.toggle();
        };
        div()
            .look(Look::new().relative().h(rems(17.0)).w_full().max_w_72())
            .child(
                html::tag()
                    .look(cn([front_style, face_look()]))
                    .inert(flipped)
                    .children(
                        FrontFace::new()
                            .on_flip(flip)
                            .on_button_mounted(move |event: FocusHandle| {
                                front_button.set(Some(event))
                            })
                            .roots(window, cx),
                    ),
            )
            .child(
                html::tag()
                    .look(cn([back_style, face_look()]))
                    .inert(!flipped)
                    .children(
                        BackFace::new()
                            .on_flip(flip)
                            .on_button_mounted(move |event: FocusHandle| {
                                back_button.set(Some(event))
                            })
                            .roots(window, cx),
                    ),
            )
    }
}
