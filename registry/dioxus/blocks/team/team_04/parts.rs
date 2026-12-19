//! The pieces the team page shares: faces with their presence, issue
//! glyphs, the team tile, the row collapse and the sliding figure.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BookmarkIcon, CheckIcon, CircleAlertIcon, ClockIcon, Icon, IconProps, MinusIcon, MoonIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{IssueType, Member, Presence, Role};

const GEM_STROKE: f64 = 2.5;

const BADGE_STROKE: f64 = 2.75;

/// How a presence or an issue type reads and looks.
struct Meta {
    label: &'static str,
    color: &'static str,
    glyph: Icon,
}

fn presence_meta_of(presence: Presence) -> Meta {
    match presence {
        Presence::Tracking => Meta {
            label: "Tracking time",
            color: "var(--primary)",
            glyph: ClockIcon,
        },
        Presence::Online => Meta {
            label: "Online",
            color: "var(--success)",
            glyph: CheckIcon,
        },
        Presence::Away => Meta {
            label: "Away",
            color: "var(--warning)",
            glyph: MoonIcon,
        },
        Presence::Offline => Meta {
            label: "Offline",
            color: "var(--muted-foreground)",
            glyph: MinusIcon,
        },
    }
}

fn issue_type_meta_of(issue_type: IssueType) -> Meta {
    match issue_type {
        IssueType::Task => Meta {
            label: "Task",
            color: "var(--info)",
            glyph: CheckIcon,
        },
        IssueType::Bug => Meta {
            label: "Bug",
            color: "var(--destructive)",
            glyph: CircleAlertIcon,
        },
        IssueType::Story => Meta {
            label: "Story",
            color: "var(--success)",
            glyph: BookmarkIcon,
        },
    }
}

pub fn role_label_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "Manager",
        Role::Member => "Member",
        Role::Viewer => "Viewer",
    }
}

pub fn format_minutes(minutes: usize) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

/// The team's picture, drawn from its name in its colour.
#[component]
pub fn TeamTile(name: &'static str, color: &'static str) -> Element {
    rsx! {
        MeshTile { seed: name, color, class: "size-10 rounded-xl" }
    }
}

/// The kind of an issue as a small coloured gem.
#[component]
pub fn IssueTypeGem(issue_type: IssueType) -> Element {
    let meta = issue_type_meta_of(issue_type);
    let gem_style = format!("--gem:{}", meta.color);
    let glyph_props = IconProps {
        class: Some("size-2.5".to_string()),
        stroke_width: Some(GEM_STROKE),
        ..IconProps::default()
    };
    rsx! {
        span {
            role: "img",
            aria_label: meta.label,
            style: gem_style,
            class: "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px]",
            {(meta.glyph)(glyph_props)}
        }
    }
}

/// A member's face.
#[component]
pub fn MemberAvatar(member: Member, #[props(default)] class: &'static str) -> Element {
    let classes = cn(&["size-7 text-[10px]", class]);
    rsx! {
        Avatar { class: classes, seed: member.name }
    }
}

/// A face with the person's presence as a small glyph on its corner, read
/// out after the name.
#[component]
pub fn PresenceAvatar(member: Member) -> Element {
    let presence = presence_meta_of(member.presence);
    let badge_style = format!("--chip:{}", presence.color);
    let glyph_props = IconProps {
        class: Some("size-2".to_string()),
        stroke_width: Some(BADGE_STROKE),
        ..IconProps::default()
    };
    rsx! {
        span { class: "relative inline-flex shrink-0",
            MemberAvatar { member, class: "size-8 text-[11px]" }
            span {
                aria_hidden: "true",
                class: "bg-card absolute -end-0.5 -bottom-0.5 flex rounded-full p-px",
                span {
                    style: badge_style,
                    class: "chip-3d flex size-3.5 items-center justify-center rounded-full",
                    {(presence.glyph)(glyph_props)}
                }
            }
            span { class: "sr-only", "{presence.label}" }
        }
    }
}

/// The spring `AnimatedSize` resizes with, so rows close at the pace their
/// list follows.
const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ARRIVE_OPACITY: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE_OPACITY: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ARRIVE_OPACITY),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(LEAVE_OPACITY),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const ROW_FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: ARRIVE_OPACITY,
    delay: 0.0,
    exit_transition: LEAVE_OPACITY,
    exit_delay: 0.0,
};

pub fn row_collapse_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE_VARIANTS;
    }
    ROW_VARIANTS
}

const SHIFT_PX: f64 = 8.0;

const SLIDE_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const FIGURE: &str = "relative inline-flex overflow-hidden tabular-nums";

const SLIDE_FADE: PresenceMotion = PresenceMotion {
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
    transition: SLIDE_TRANSITION,
    delay: 0.0,
    exit_transition: SLIDE_TRANSITION,
    exit_delay: 0.0,
};

/// The new figure comes in from the side the value moved towards, and the
/// old one leaves on the other.
fn slide_variants_of(direction: f64) -> PresenceMotion {
    let offset = direction * SHIFT_PX;
    let enter = Target {
        opacity: Some(0.0),
        y: Some(offset),
        ..Target::NONE
    };
    let visible = Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    };
    let exit = Target {
        opacity: Some(0.0),
        y: Some(-offset),
        ..Target::NONE
    };
    PresenceMotion {
        initial: enter,
        animate: visible,
        exit,
        transition: SLIDE_TRANSITION,
        delay: 0.0,
        exit_transition: SLIDE_TRANSITION,
        exit_delay: 0.0,
    }
}

fn slide_motion_of(should_reduce_motion: bool, direction: f64) -> PresenceMotion {
    if should_reduce_motion {
        return SLIDE_FADE;
    }
    slide_variants_of(direction)
}

fn direction_of(previous: usize, next: usize) -> f64 {
    if next > previous {
        return 1.0;
    }
    -1.0
}

/// The figure shown and the way it last moved.
#[derive(Clone, Copy, PartialEq)]
struct Shown {
    value: usize,
    direction: f64,
}

fn shown_of(previous: Option<&Shown>, value: usize) -> Shown {
    let Some(previous) = previous else {
        return Shown {
            value,
            direction: 1.0,
        };
    };
    if previous.value == value {
        return *previous;
    }
    let direction = direction_of(previous.value, value);
    Shown { value, direction }
}

/// A figure that changed under the person's choice: it slides in the
/// direction of the change.
#[component]
pub fn SlidingFigure(
    value: usize,
    format: Callback<usize, String>,
    #[props(default)] class: &'static str,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut shown = use_hook(|| CopyValue::new(shown_of(None, value)));
    let previous = *shown.peek();
    let current = shown_of(Some(&previous), value);
    shown.set(current);
    let motion = slide_motion_of(should_reduce_motion(), current.direction);
    let text = format.call(value);
    let list = use_swap(&text, String::clone);
    let rows = list.rows();
    let classes = cn(&[FIGURE, class]);
    rsx! {
        span { class: classes,
            for row in rows {
                FigureRow {
                    key: "{row.key}",
                    text: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// One figure, entering, at rest or leaving.
#[component]
fn FigureRow(text: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "whitespace-nowrap",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}
