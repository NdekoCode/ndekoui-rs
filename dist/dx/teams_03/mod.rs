use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::start_timeout;
use ndekoui_dioxus::icons::{
    CheckIcon, CircleAlertIcon, CopyIcon, EllipsisIcon, RotateCcwIcon, UserMinusIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use self::parts::people::{Member, Role, member_by_id};
use self::parts::presence_avatar::PresenceAvatar;
use self::parts::role_menu::RoleMenu;
use self::parts::swap::Swap;

const COPIED_RESET_MS: u64 = 1600;

const ARRIVE: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const LEAVE: Transition = Transition::tween(0.12, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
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
            CheckIcon { class: "text-success-foreground" }
        };
    }
    rsx! {
        CopyIcon {}
    }
}

fn member() -> Member {
    member_by_id("sana")
}

/// The task the member is on, from medium screens up.
#[component]
fn CurrentTask() -> Element {
    rsx! {
        div { class: "hidden min-w-0 flex-col items-end gap-0.5 md:flex",
            span { class: "flex min-w-0 items-center gap-1.5",
                span {
                    role: "img",
                    aria_label: "Bug",
                    class: "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px] [--gem:var(--destructive)]",
                    CircleAlertIcon { stroke_width: 2.5, class: "size-2.5" }
                }
                span { class: "text-muted-foreground text-xs tabular-nums", "FRN-152" }
                span { class: "max-w-40 truncate text-[13px]", "Photo sync drops captions" }
            }
            span { class: "text-muted-foreground text-xs",
                "Today "
                span { class: "text-foreground tabular-nums", "2h 05m" }
            }
        }
    }
}

/// The member with their task, their role and a menu of actions.
#[component]
fn MemberDetails(role: Signal<Role>, on_remove: EventHandler<()>) -> Element {
    let member = member();
    let mut role_signal = role;
    let mut is_copied = use_signal(|| false);
    let copied = is_copied();
    let copy_email = move |_| {
        is_copied.set(true);
        start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
    };
    let more_label = format!("More actions for {}", member.name);
    let more_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "text-muted-foreground",
    ]);
    rsx! {
        div { class: "flex items-center gap-3",
            PresenceAvatar { member }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] leading-5 font-medium", "{member.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{member.title}" }
            }
            CurrentTask {}
            RoleMenu {
                role: role(),
                member_name: member.name,
                on_change: move |next| role_signal.set(next),
            }
            DropdownMenu {
                DropdownMenuTrigger { aria_label: more_label, class: more_class, EllipsisIcon {} }
                DropdownMenuContent { align: Align::End, class: "w-52",
                    DropdownMenuItem { close_on_click: false, onclick: copy_email,
                        Swap { swap_key: copied.to_string(), {copy_glyph_of(copied)} }
                        "{copy_label_of(copied)}"
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        onclick: move |_| on_remove.call(()),
                        UserMinusIcon {}
                        "Remove from team"
                    }
                }
            }
        }
    }
}

/// What stays once the member is removed, with a way back.
#[component]
fn RemovedNotice(on_undo: EventHandler<()>) -> Element {
    let member = member();
    rsx! {
        div { class: "flex min-h-9 items-center gap-3",
            p { class: "text-muted-foreground min-w-0 flex-1 text-[13px]",
                span { class: "text-foreground font-medium", "{member.name}" }
                " was removed from Atlas Redesign. Open tasks stay assigned to Sana"
            }
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                onclick: move |_| on_undo.call(()),
                RotateCcwIcon {}
                "Undo"
            }
        }
    }
}

fn content_of(is_removed: bool, role: Signal<Role>, mut removed: Signal<bool>) -> Element {
    if is_removed {
        return rsx! {
            RemovedNotice { on_undo: move |_| removed.set(false) }
        };
    }
    rsx! {
        MemberDetails { role, on_remove: move |_| removed.set(true) }
    }
}

/// The row or its removal notice, entering, at rest or leaving.
#[component]
fn RowState(
    is_removed: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    role: Signal<Role>,
    removed: Signal<bool>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content_of(is_removed, role, removed)}
        }
    }
}

/// One member with presence on the avatar, the current task and time
/// today, a role menu, and removal that turns into Undo.
#[component]
pub fn Teams03() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let role = use_signal(|| member().role);
    let removed = use_signal(|| false);
    let motion = variants_of(should_reduce_motion());
    let list = use_swap(&removed(), |is_removed: &bool| *is_removed);
    let rows = list.rows();
    rsx! {
        div { class: "bg-card hairline-ring ring-border w-full max-w-[36rem] rounded-xl px-3 py-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            AnimatedSize {
                div { aria_live: "polite", class: "relative",
                    for row in rows {
                        RowState {
                            key: "{row.key}",
                            is_removed: row.item,
                            presence: row.presence,
                            motion,
                            role,
                            removed,
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
