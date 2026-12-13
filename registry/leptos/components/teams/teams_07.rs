use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ArrowLeftIcon, CheckIcon, CopyIcon, InfoIcon, MailIcon};
use ndekoui_leptos::motion::{CubicBezier, Transition};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn copy_glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5" /> }.into_any()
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

/// Focuses the first button of a face, the one that flips the card.
fn focus_flip_button(face: NodeRef<Div>) {
    let Some(face) = face.get_untracked() else {
        return;
    };
    let found = face.query_selector("button");
    let Some(button) = found.ok().flatten() else {
        return;
    };
    let Ok(button) = button.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = button.focus();
}

/// The front of the card: the member, their role, and the two actions.
#[component]
fn FrontFace(on_flip: Callback<()>) -> impl IntoView {
    let member = member();
    let role = role_meta_of(member.role);
    let role_style = format!("--chip:{}", role.color);
    let mail = format!("mailto:{}", member.email);
    view! {
        <div class="flex flex-1 flex-col items-center justify-center gap-2 text-center">
            <PresenceAvatar member=member size=PresenceSize::Lg />
            <div>
                <p class="text-sm font-medium">{member.name}</p>
                <p class="text-muted-foreground text-xs">{member.title}</p>
            </div>
            <span
                style=role_style
                class="chip-3d inline-flex h-5 items-center rounded-md px-1.5 text-xs font-medium"
            >
                {role.label}
            </span>
        </div>
        <div class="flex gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="flex-1" href=mail>
                <MailIcon />
                "Message"
            </Button>
            <Button
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                class="flex-1"
                on_click=move |_| on_flip.run(())
            >
                <InfoIcon />
                "Details"
            </Button>
        </div>
    }
}

/// The back of the card: how to reach the member and their week.
#[component]
fn BackFace(on_flip: Callback<()>) -> impl IntoView {
    let member = member();
    let is_copied = RwSignal::new(false);
    let share = week_share_of(WEEK_MINUTES, WEEK_TARGET_MINUTES);
    let bar_style = format!("transform:scaleX({share})");
    let presence = presence_meta_of(member.presence);
    let copy_key = Signal::derive(move || is_copied.get().to_string());
    let copy_email = move |_| {
        is_copied.set(true);
        start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
    };
    let team_tiles = TEAMS
        .iter()
        .filter(|team| team.member_ids.contains(&member.id))
        .map(|team| {
            view! {
                <span title=team.name class="flex">
                    <TeamTile name=team.name color=team.color size=TileSize::Sm />
                    <span class="sr-only">{team.name}</span>
                </span>
            }
        })
        .collect_view();
    view! {
        <div class="flex items-center gap-2">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Back to the card"
                on_click=move |_| on_flip.run(())
                class="text-muted-foreground -ms-1.5"
            >
                <ArrowLeftIcon />
            </Button>
            <p class="text-[13px] font-medium">{member.name}</p>
            <p class="text-muted-foreground ms-auto text-xs">{presence.label}</p>
        </div>
        <dl class="mt-3 flex flex-1 flex-col gap-3 text-[13px]">
            <div class="flex items-center justify-between gap-2">
                <dt class="text-muted-foreground text-xs">"Email"</dt>
                <dd class="flex min-w-0 items-center gap-1">
                    <span class="truncate">{member.email}</span>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=move || copy_label_of(is_copied.get())
                        on_click=copy_email
                        class="text-muted-foreground size-6"
                    >
                        <Swap swap_key=copy_key>{move || copy_glyph_of(is_copied.get())}</Swap>
                    </Button>
                </dd>
            </div>
            <div class="flex items-center justify-between gap-2">
                <dt class="text-muted-foreground text-xs">"Local time"</dt>
                <dd class="tabular-nums">"14:32 in Lisbon"</dd>
            </div>
            <div class="flex items-center justify-between gap-2">
                <dt class="text-muted-foreground text-xs">"Teams"</dt>
                <dd class="flex items-center gap-1">{team_tiles}</dd>
            </div>
            <div class="flex flex-col gap-1.5">
                <div class="flex items-center justify-between gap-2">
                    <dt class="text-muted-foreground text-xs">"This week"</dt>
                    <dd class="tabular-nums">
                        {format_minutes(WEEK_MINUTES)} " "
                        <span class="text-muted-foreground">"of 40h"</span>
                    </dd>
                </div>
                <div aria-hidden="true" class="bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full">
                    <div style=bar_style class="bg-primary h-full origin-left rounded-full"></div>
                </div>
            </div>
        </dl>
    }
}

/// A member card that flips to their details: contact, local time, teams
/// and their week against the target.
#[component]
pub fn Teams07() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_flipped = RwSignal::new(false);
    let is_live = RwSignal::new(false);
    let was_flipped_by_person = StoredValue::new(false);
    let front_ref = NodeRef::<Div>::new();
    let back_ref = NodeRef::<Div>::new();
    let faces =
        Signal::derive(move || face_motion_of(is_flipped.get(), should_reduce_motion.get()));
    let front_style = move || {
        let motion = faces.get();
        face_style_of(motion.front, motion.transition, is_live.get())
    };
    let back_style = move || {
        let motion = faces.get();
        face_style_of(motion.back, motion.transition, is_live.get())
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_live.set(true));
    Effect::new(move |_| {
        let flipped = is_flipped.get();
        if !was_flipped_by_person.get_value() {
            return;
        }
        if flipped {
            focus_flip_button(back_ref);
            return;
        }
        focus_flip_button(front_ref);
    });
    let flip = Callback::new(move |()| {
        was_flipped_by_person.set_value(true);
        is_flipped.update(|current| *current = !*current);
    });
    view! {
        <div class="relative h-[17rem] w-full max-w-[18rem] [perspective:1000px]">
            <div
                style=front_style
                inert=move || is_flipped.get()
                class=FACE
                node_ref=front_ref
            >
                <FrontFace on_flip=flip />
            </div>
            <div
                style=back_style
                inert=move || !is_flipped.get()
                class=FACE
                node_ref=back_ref
            >
                <BackFace on_flip=flip />
            </div>
        </div>
    }
}
