//! The pieces a member row and an invitation row share: the columns of the
//! table, how a row joins and leaves it, the rolling duration, faces with
//! their presence, issue gems, the status chip menu and the swap every
//! changing label uses.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::icons::{
    BookmarkIcon, CheckIcon, CircleAlertIcon, CircleCheckIcon, CircleDashedIcon, CircleIcon,
    ClockIcon, EclipseIcon, EyeIcon, Icon, IconProps, MinusIcon, MoonIcon, ZapIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{IssueType, Member, Presence, STATUS_ORDER, StatusId};

/// The member columns of the card view, kept from xl so switching views
/// moves nothing; phones and tablets keep fewer columns.
pub const TABLE_GRID: &str = "grid grid-cols-[minmax(0,1fr)_auto_2.5rem] md:grid-cols-[minmax(12rem,1fr)_minmax(14rem,1.6fr)_8.5rem_3rem] xl:grid-cols-[minmax(13rem,1fr)_minmax(15rem,1.7fr)_7.5rem_7.5rem_8.5rem_3rem]";

pub const TABLE_ROW_HEIGHT: &str = "min-h-[68px]";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const GLYPH_STROKE: f64 = 2.75;

const STATUS_STROKE: f64 = 2.25;

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_SWAP: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_SWAP: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE: PresenceMotion = PresenceMotion {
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

const ROW_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// The spring `AnimatedSize` resizes with. It starts from rest, so the fade
/// leads and the freed space closes after it at the pace the table follows,
/// instead of snapping shut.
const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    opacity_transition: Some(ROW_OUT),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ROW_IN),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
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
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

const CHIP_TRIGGER: &str = "chip-3d focus-visible:ring-ring/25 inline-flex h-5 shrink-0 cursor-pointer items-center gap-1 overflow-hidden rounded-md px-1.5 text-xs font-medium whitespace-nowrap outline-none focus-visible:ring-[3px]";

const STATUS_FACE: &str = "flex items-center gap-1";

/// How a presence, an issue type or a status reads and looks.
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

fn issue_type_meta_of(issue_type: IssueType) -> Meta {
    match issue_type {
        IssueType::Task => Meta {
            label: "Task",
            color: "var(--info)",
            icon: CheckIcon,
        },
        IssueType::Bug => Meta {
            label: "Bug",
            color: "var(--destructive)",
            icon: CircleAlertIcon,
        },
        IssueType::Story => Meta {
            label: "Story",
            color: "var(--success)",
            icon: BookmarkIcon,
        },
        IssueType::Epic => Meta {
            label: "Epic",
            color: "var(--primary)",
            icon: ZapIcon,
        },
    }
}

fn status_meta_of(status: StatusId) -> Meta {
    match status {
        StatusId::Backlog => Meta {
            label: "Backlog",
            color: "var(--muted-foreground)",
            icon: CircleDashedIcon,
        },
        StatusId::Todo => Meta {
            label: "Todo",
            color: "var(--info)",
            icon: CircleIcon,
        },
        StatusId::InProgress => Meta {
            label: "In progress",
            color: "var(--warning)",
            icon: EclipseIcon,
        },
        StatusId::InReview => Meta {
            label: "In review",
            color: "var(--primary)",
            icon: EyeIcon,
        },
        StatusId::Done => Meta {
            label: "Done",
            color: "var(--success)",
            icon: CircleCheckIcon,
        },
    }
}

fn status_label_of(status: StatusId) -> &'static str {
    let meta = status_meta_of(status);
    meta.label
}

/// The value the status menu carries for a status.
fn status_value_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "backlog",
        StatusId::Todo => "todo",
        StatusId::InProgress => "in-progress",
        StatusId::InReview => "in-review",
        StatusId::Done => "done",
    }
}

fn status_of(value: &str) -> Option<StatusId> {
    let mut matching = STATUS_ORDER
        .into_iter()
        .filter(|status| status_value_of(*status) == value);
    matching.next()
}

/// The swap of a glyph: it scales and blurs in and out.
pub fn icon_swap_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    ICON_SWAP
}

/// The swap of a label: it blurs in and out.
pub fn label_swap_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    LABEL_SWAP
}

/// A table row added or removed: its height opens or closes with the fade,
/// so the rows below slide.
pub fn row_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

pub fn stop(timer: StoredValue<Option<Timer>>) {
    let running = timer.get_value();
    if let Some(running) = running {
        running.clear();
    }
}

/// Runs `task` after `delay_ms`, in place of the task waiting before.
pub fn restart(timer: StoredValue<Option<Timer>>, task: impl FnOnce() + 'static, delay_ms: u64) {
    stop(timer);
    let started = start_timeout(
        move || {
            timer.set_value(None);
            task();
        },
        delay_ms,
    );
    timer.set_value(Some(started));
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

fn glyph_of(icon: Icon, class: &'static str, stroke_width: f64) -> AnyView {
    let props = IconProps::builder()
        .class(class)
        .stroke_width(stroke_width)
        .build();
    icon(props)
}

/// The glyph of a status in the menu, tinted with the status colour.
fn option_glyph_of(status: StatusId) -> AnyView {
    let meta = status_meta_of(status);
    let style = format!("color:{}", meta.color);
    match status {
        StatusId::Backlog => view! { <CircleDashedIcon attr:style=style /> }.into_any(),
        StatusId::Todo => view! { <CircleIcon attr:style=style /> }.into_any(),
        StatusId::InProgress => view! { <EclipseIcon attr:style=style /> }.into_any(),
        StatusId::InReview => view! { <EyeIcon attr:style=style /> }.into_any(),
        StatusId::Done => view! { <CircleCheckIcon attr:style=style /> }.into_any(),
    }
}

fn status_key_of(status: &StatusId) -> &'static str {
    status_value_of(*status)
}

fn status_face_of(status: StatusId) -> impl IntoView {
    let meta = status_meta_of(status);
    let glyph = glyph_of(meta.icon, "size-3", STATUS_STROKE);
    view! {
        {glyph}
        {meta.label}
    }
}

fn status_item_of(status: StatusId) -> impl IntoView + use<> {
    view! {
        <DropdownMenuRadioItem value=status_value_of(status) close_on_click=true>
            {option_glyph_of(status)}
            {status_label_of(status)}
        </DropdownMenuRadioItem>
    }
}

/// The menu's statuses, drawn anew each time the menu opens.
fn status_items() -> impl IntoView {
    let items = STATUS_ORDER.into_iter().map(status_item_of);
    items.collect_view()
}

/// One value of a swap, entering and leaving its place.
#[component]
pub fn SwapSlot(
    class: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    children: Children,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {children()}
        </span>
    }
}

/// Hours and minutes roll as two numbers, but a screen reader hears the
/// duration once.
#[component]
pub fn DurationFigure(
    #[prop(into)] minutes: Signal<u32>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let hours = Signal::derive(move || {
        let parts = duration_parts_of(minutes.get());
        f64::from(parts.hours)
    });
    let rest = Signal::derive(move || {
        let parts = duration_parts_of(minutes.get());
        f64::from(parts.minutes)
    });
    let text = move || format_duration(minutes.get());
    let classes = cn(&[
        "inline-flex items-baseline whitespace-nowrap tabular-nums",
        class,
    ]);
    view! {
        <span class=classes>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">
                <MotionNumber value=hours suffix="h" />
                " "
                <MotionNumber value=rest format=TWO_DIGITS suffix="m" />
            </span>
        </span>
    }
}

/// A face with the person's presence as a small glyph on its corner, read
/// out after the face.
#[component]
pub fn PresenceAvatar(name: &'static str, presence: Presence) -> impl IntoView {
    let meta = presence_meta_of(presence);
    let badge_style = format!("--chip:{}", meta.color);
    let glyph = glyph_of(meta.icon, "size-2.5", GLYPH_STROKE);
    view! {
        <span class="relative inline-flex shrink-0">
            <Avatar class="size-9" seed=name />
            <span class="bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px">
                <span
                    style=badge_style
                    class="chip-3d flex size-4 items-center justify-center rounded-full"
                >
                    {glyph}
                </span>
            </span>
            <span class="sr-only">{meta.label}</span>
        </span>
    }
}

/// The kind of an issue as a small coloured gem.
#[component]
pub fn IssueTypeGem(issue_type: IssueType, #[prop(optional)] class: &'static str) -> impl IntoView {
    let meta = issue_type_meta_of(issue_type);
    let gem_style = format!("--gem:{}", meta.color);
    let glyph = glyph_of(meta.icon, "size-2.5", GLYPH_STROKE);
    let classes = cn(&[
        "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[4px]",
        class,
    ]);
    view! {
        <span style=gem_style class=classes>
            {glyph}
            <span class="sr-only">{meta.label}</span>
        </span>
    }
}

fn status_trigger_label_of(status: StatusId, task_number: &str) -> String {
    let label = status_label_of(status);
    format!("Status of {task_number}: {label}. Change status")
}

fn chip_style_of(status: StatusId) -> String {
    let meta = status_meta_of(status);
    format!("--chip:{}", meta.color)
}

/// The status of a task as an assigned label. Picking another one applies
/// it at once.
#[component]
pub fn StatusChipMenu(
    #[prop(into)] status: Signal<StatusId>,
    task_number: &'static str,
    on_change: Callback<StatusId>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || icon_swap_of(should_reduce_motion.get()));
    let faces = use_swap(status, status_key_of);
    let label = move || status_trigger_label_of(status.get(), task_number);
    let chip_style = move || chip_style_of(status.get());
    let status_value = Signal::derive(move || {
        let value = status_value_of(status.get());
        value.to_string()
    });
    let change_status = move |value: String| {
        let Some(picked) = status_of(&value) else {
            return;
        };
        on_change.run(picked);
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label attr:style=chip_style class=CHIP_TRIGGER>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <SwapSlot class=STATUS_FACE presence=row.presence motion=variants>
                        {status_face_of(row.item)}
                    </SwapSlot>
                </For>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-48">
                <DropdownMenuLabel>"Status"</DropdownMenuLabel>
                <DropdownMenuRadioGroup value=status_value on_value_change=change_status>
                    {status_items()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
