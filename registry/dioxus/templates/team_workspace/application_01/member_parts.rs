//! The pieces a member card and an invitation row share: the column
//! template, the rolling duration, faces with their presence, the status
//! chip menu and the swap every changing label uses.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CheckIcon, CircleCheckIcon, CircleDashedIcon, CircleIcon, ClockIcon, EclipseIcon, EyeIcon,
    Icon, IconProps, MinusIcon, MoonIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{BOARD_ORDER, Member, Presence, StatusId, status_icon_of};
use super::task_model::{status_id_of, status_of};

/// One column template for the labels, every member card and every
/// invitation, so the dividers line up from xl.
pub const MEMBER_GRID: &str = "grid grid-cols-3 xl:grid-cols-[minmax(13rem,1fr)_minmax(15rem,1.7fr)_7.5rem_7.5rem_8.5rem_3rem]";

pub const MEMBER_CARD_HEIGHT: &str = "xl:min-h-[84px]";

pub const FIGURE_LABEL: &str = "text-muted-foreground text-xs xl:hidden";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const GLYPH_STROKE: f64 = 2.75;

const STATUS_STROKE: f64 = 2.25;

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const CHIP_TRIGGER: &str = "chip-3d focus-visible:ring-ring/25 inline-flex h-5 shrink-0 cursor-pointer items-center gap-1 overflow-hidden rounded-md px-1.5 text-xs font-medium whitespace-nowrap outline-none focus-visible:ring-[3px]";

const STATUS_FACE: &str = "flex items-center gap-1";

/// How a presence or a status reads and looks.
struct Meta {
    label: &'static str,
    color: &'static str,
    icon: Icon,
}

fn presence_meta_of(presence: Presence) -> Meta {
    match presence {
        Presence::Tracking => Meta {
            label: "Tracking time",
            color: "var(--primary)",
            icon: ClockIcon,
        },
        Presence::Online => Meta {
            label: "Online",
            color: "var(--success)",
            icon: CheckIcon,
        },
        Presence::Away => Meta {
            label: "Away",
            color: "var(--warning)",
            icon: MoonIcon,
        },
        Presence::Offline => Meta {
            label: "Offline",
            color: "var(--muted-foreground)",
            icon: MinusIcon,
        },
    }
}

fn status_chip_meta_of(status: StatusId) -> Meta {
    let meta = status_of(status);
    let icon = status_icon_of(status);
    Meta {
        label: meta.name,
        color: meta.color,
        icon,
    }
}

/// The swap of a glyph or a label: it scales and blurs in and out.
pub fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

/// The hours and the minutes of a duration.
struct DurationParts {
    hours: u32,
    minutes: u32,
}

fn duration_parts_of(total_minutes: u32) -> DurationParts {
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    DurationParts { hours, minutes }
}

pub fn format_duration(total_minutes: u32) -> String {
    let parts = duration_parts_of(total_minutes);
    let hours = parts.hours;
    let minutes = parts.minutes;
    format!("{hours}h {minutes:02}m")
}

/// The time tracked today on the task the member holds.
pub fn worked_today_of(member: &Member) -> u32 {
    let Some(task) = member.task else {
        return 0;
    };
    let entry = member.activity.iter().find(|item| item.task_id == task.id);
    let Some(entry) = entry else {
        return 0;
    };
    entry.minutes
}

pub fn total_today_of(member: &Member) -> u32 {
    let minutes = member.activity.iter().map(|entry| entry.minutes);
    minutes.sum()
}

fn glyph_of(icon: Icon, class: &'static str, stroke_width: f64) -> Element {
    let props = IconProps {
        class: Some(class.to_string()),
        stroke_width: Some(stroke_width),
        ..IconProps::default()
    };
    icon(props)
}

/// The glyph of a status in the menu, tinted with the status colour.
fn option_glyph_of(status: StatusId) -> Element {
    let meta = status_chip_meta_of(status);
    let style = format!("color:{}", meta.color);
    match status {
        StatusId::Backlog => rsx! {
            CircleDashedIcon { style }
        },
        StatusId::Todo => rsx! {
            CircleIcon { style }
        },
        StatusId::InProgress => rsx! {
            EclipseIcon { style }
        },
        StatusId::InReview => rsx! {
            EyeIcon { style }
        },
        StatusId::Done => rsx! {
            CircleCheckIcon { style }
        },
    }
}

fn status_face_of(status: StatusId) -> Element {
    let meta = status_chip_meta_of(status);
    let glyph = glyph_of(meta.icon, "size-3", STATUS_STROKE);
    rsx! {
        {glyph}
        "{meta.label}"
    }
}

fn status_key_of(status: &StatusId) -> &'static str {
    status.value()
}

fn status_label_of(status: StatusId) -> &'static str {
    let meta = status_chip_meta_of(status);
    meta.label
}

/// One value of a swap, entering and leaving its place.
#[component]
fn SwapSlot(
    class: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Element,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// Hours and minutes roll as two numbers, but a screen reader hears the
/// duration once.
#[component]
pub fn DurationFigure(minutes: u32, #[props(default)] class: &'static str) -> Element {
    let parts = duration_parts_of(minutes);
    let hours = f64::from(parts.hours);
    let rest = f64::from(parts.minutes);
    let text = format_duration(minutes);
    let classes = cn(&[
        "inline-flex items-baseline whitespace-nowrap tabular-nums",
        class,
    ]);
    rsx! {
        span { class: classes,
            span { class: "sr-only", "{text}" }
            span { aria_hidden: "true",
                MotionNumber { value: hours, suffix: "h" }
                " "
                MotionNumber { value: rest, format: TWO_DIGITS, suffix: "m" }
            }
        }
    }
}

/// A face with the person's presence as a small glyph on its corner, read
/// out after the face.
#[component]
pub fn PresenceAvatar(name: &'static str, presence: Presence) -> Element {
    let meta = presence_meta_of(presence);
    let badge_style = format!("--chip:{}", meta.color);
    let glyph = glyph_of(meta.icon, "size-2.5", GLYPH_STROKE);
    rsx! {
        span { class: "relative inline-flex shrink-0",
            Avatar { class: "size-9", seed: name }
            span { class: "bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px",
                span {
                    style: badge_style,
                    class: "chip-3d flex size-4 items-center justify-center rounded-full",
                    {glyph}
                }
            }
            span { class: "sr-only", "{meta.label}" }
        }
    }
}

fn status_trigger_label_of(status: StatusId, task_number: &str) -> String {
    let label = status_label_of(status);
    format!("Status of {task_number}: {label}. Change status")
}

fn chip_style_of(status: StatusId) -> String {
    let meta = status_chip_meta_of(status);
    format!("--chip:{}", meta.color)
}

/// The status of a task as an assigned label. Picking another one applies
/// it at once.
#[component]
pub fn StatusChipMenu(
    status: StatusId,
    task_number: &'static str,
    on_change: EventHandler<StatusId>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let faces = use_swap(&status, status_key_of);
    let face_rows = faces.rows();
    let label = status_trigger_label_of(status, task_number);
    let chip_style = chip_style_of(status);
    let status_value = status.value();
    let change_status = move |value: String| {
        let Some(picked) = status_id_of(&value) else {
            return;
        };
        on_change.call(picked);
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: label, style: chip_style, class: CHIP_TRIGGER,
                for row in face_rows {
                    SwapSlot {
                        key: "{row.key}",
                        class: STATUS_FACE,
                        presence: row.presence,
                        motion: variants,
                        {status_face_of(row.item)}
                    }
                }
            }
            DropdownMenuContent { class: "w-48",
                DropdownMenuLabel { "Status" }
                DropdownMenuRadioGroup { value: status_value, on_value_change: change_status,
                    for option in BOARD_ORDER {
                        DropdownMenuRadioItem {
                            key: "{option.value()}",
                            value: option.value(),
                            close_on_click: true,
                            {option_glyph_of(option)}
                            "{status_label_of(option)}"
                        }
                    }
                }
            }
        }
    }
}
