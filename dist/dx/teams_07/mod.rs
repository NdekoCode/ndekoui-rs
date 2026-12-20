use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::start_timeout;
use ndekoui_dioxus::icons::{ArrowLeftIcon, CheckIcon, CopyIcon, InfoIcon, MailIcon};
use ndekoui_dioxus::motion::{CubicBezier, Transition};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::people::{Member, member_by_id, presence_meta_of, role_meta_of};
use self::parts::presence_avatar::{PresenceAvatar, PresenceSize};
use self::parts::swap::Swap;
use self::parts::team_tile::{TeamTile, TileSize};
use self::parts::teams::TEAMS;

const WEEK_MINUTES: u32 = 1885;
const WEEK_TARGET_MINUTES: u32 = 2400;
const COPIED_RESET_MS: u64 = 1600;

const FLIP: Transition = Transition::spring(0.5, 0.0);
const FADE: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FACE: &str = "bg-card hairline-ring ring-border absolute inset-0 flex flex-col rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] [backface-visibility:hidden]";

/// How a face looks: its turn around the vertical axis and its opacity.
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

fn copy_glyph_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon { class: "text-success-foreground size-3.5" }
        };
    }
    rsx! {
        CopyIcon { class: "size-3.5" }
    }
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

/// The transform of a turn, as motion writes it: `none` at rest.
fn transform_of(rotate_y: f64) -> String {
    if rotate_y == 0.0 {
        return "none".to_string();
    }
    format!("rotateY({rotate_y}deg)")
}

/// A face's style, with its transition once the page is live, as motion
/// animates a changed `animate` and draws the first one still.
fn face_style_of(look: FaceLook, transition: Transition, is_live: bool) -> String {
    let opacity = look.opacity;
    let transform = transform_of(look.rotate_y);
    let still = format!("opacity:{opacity};transform:{transform}");
    if !is_live {
        return still;
    }
    let timing = transition.css_timing();
    let turn = timing.transition("transform");
    let fade = timing.transition("opacity");
    format!("{still};transition:{turn}, {fade}")
}

/// Focuses the button that flips the card, once it has mounted.
fn focus_flip_button(button: Option<Rc<MountedData>>) {
    let Some(button) = button else {
        return;
    };
    spawn(async move {
        let _ = button.set_focus(true).await;
    });
}

/// The front of the card: the member, their role, and the two actions.
#[component]
fn FrontFace(on_flip: EventHandler<()>, on_button_mounted: EventHandler<MountedEvent>) -> Element {
    let member = member();
    let role = role_meta_of(member.role);
    let role_style = format!("--chip:{}", role.color);
    let mail = format!("mailto:{}", member.email);
    rsx! {
        div { class: "flex flex-1 flex-col items-center justify-center gap-2 text-center",
            PresenceAvatar { member, size: PresenceSize::Lg }
            div {
                p { class: "text-sm font-medium", "{member.name}" }
                p { class: "text-muted-foreground text-xs", "{member.title}" }
            }
            span {
                style: role_style,
                class: "chip-3d inline-flex h-5 items-center rounded-md px-1.5 text-xs font-medium",
                "{role.label}"
            }
        }
        div { class: "flex gap-2",
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                class: "flex-1",
                href: mail,
                MailIcon {}
                "Message"
            }
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                class: "flex-1",
                onclick: move |_| on_flip.call(()),
                onmounted: move |event| on_button_mounted.call(event),
                InfoIcon {}
                "Details"
            }
        }
    }
}

/// The back of the card: how to reach the member and their week.
#[component]
fn BackFace(on_flip: EventHandler<()>, on_button_mounted: EventHandler<MountedEvent>) -> Element {
    let member = member();
    let mut is_copied = use_signal(|| false);
    let copied = is_copied();
    let share = week_share_of(WEEK_MINUTES, WEEK_TARGET_MINUTES);
    let bar_style = format!("transform:scaleX({share})");
    let presence = presence_meta_of(member.presence);
    let copy_email = move |_| {
        is_copied.set(true);
        start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
    };
    let member_teams = TEAMS
        .iter()
        .filter(|team| team.member_ids.contains(&member.id));
    rsx! {
        div { class: "flex items-center gap-2",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Back to the card",
                onclick: move |_| on_flip.call(()),
                onmounted: move |event| on_button_mounted.call(event),
                class: "text-muted-foreground -ms-1.5",
                ArrowLeftIcon {}
            }
            p { class: "text-[13px] font-medium", "{member.name}" }
            p { class: "text-muted-foreground ms-auto text-xs", "{presence.label}" }
        }
        dl { class: "mt-3 flex flex-1 flex-col gap-3 text-[13px]",
            div { class: "flex items-center justify-between gap-2",
                dt { class: "text-muted-foreground text-xs", "Email" }
                dd { class: "flex min-w-0 items-center gap-1",
                    span { class: "truncate", "{member.email}" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: copy_label_of(copied),
                        onclick: copy_email,
                        class: "text-muted-foreground size-6",
                        Swap { swap_key: copied.to_string(), {copy_glyph_of(copied)} }
                    }
                }
            }
            div { class: "flex items-center justify-between gap-2",
                dt { class: "text-muted-foreground text-xs", "Local time" }
                dd { class: "tabular-nums", "14:32 in Lisbon" }
            }
            div { class: "flex items-center justify-between gap-2",
                dt { class: "text-muted-foreground text-xs", "Teams" }
                dd { class: "flex items-center gap-1",
                    for team in member_teams {
                        span {
                            key: "{team.id}",
                            title: team.name,
                            class: "flex",
                            TeamTile {
                                name: team.name,
                                color: team.color,
                                size: TileSize::Sm,
                            }
                            span { class: "sr-only", "{team.name}" }
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-1.5",
                div { class: "flex items-center justify-between gap-2",
                    dt { class: "text-muted-foreground text-xs", "This week" }
                    dd { class: "tabular-nums",
                        "{format_minutes(WEEK_MINUTES)} "
                        span { class: "text-muted-foreground", "of 40h" }
                    }
                }
                div {
                    aria_hidden: "true",
                    class: "bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full",
                    div {
                        style: bar_style,
                        class: "bg-primary h-full origin-left rounded-full",
                    }
                }
            }
        }
    }
}

/// A member card that flips to their details: contact, local time, teams
/// and their week against the target.
#[component]
pub fn Teams07() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_flipped = use_signal(|| false);
    let mut is_live = use_signal(|| false);
    let mut was_flipped_by_person = use_hook(|| CopyValue::new(false));
    let mut front_button = use_signal(|| None::<Rc<MountedData>>);
    let mut back_button = use_signal(|| None::<Rc<MountedData>>);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || is_live.set(true));
    use_effect(move || {
        let flipped = is_flipped();
        if !*was_flipped_by_person.peek() {
            return;
        }
        if flipped {
            focus_flip_button(back_button.peek().clone());
            return;
        }
        focus_flip_button(front_button.peek().clone());
    });
    let flipped = is_flipped();
    let faces = face_motion_of(flipped, should_reduce_motion());
    let live = is_live();
    let front_style = face_style_of(faces.front, faces.transition, live);
    let back_style = face_style_of(faces.back, faces.transition, live);
    let flip = move |()| {
        was_flipped_by_person.set(true);
        is_flipped.toggle();
    };
    rsx! {
        div { class: "relative h-[17rem] w-full max-w-[18rem] [perspective:1000px]",
            div { style: front_style, inert: flipped, class: FACE,
                FrontFace {
                    on_flip: flip,
                    on_button_mounted: move |event: MountedEvent| front_button.set(Some(event.data())),
                }
            }
            div { style: back_style, inert: !flipped, class: FACE,
                BackFace {
                    on_flip: flip,
                    on_button_mounted: move |event: MountedEvent| back_button.set(Some(event.data())),
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
