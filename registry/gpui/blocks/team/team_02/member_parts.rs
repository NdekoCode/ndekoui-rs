use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    BookmarkIcon, CheckIcon, CircleAlertIcon, CircleCheckIcon, CircleDashedIcon, CircleIcon,
    ClockIcon, EclipseIcon, EyeIcon, Icon, MinusIcon, MoonIcon, ZapIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{IssueType, Member, Presence, STATUS_ORDER, StatusId};

pub fn table_grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Fr(1.0), Track::Auto, Track::Rem(2.5)])
        .md(|look| {
            look.grid_columns(&[
                Track::AtLeast(12.0, 1.0),
                Track::AtLeast(14.0, 1.6),
                Track::Rem(8.5),
                Track::Rem(3.0),
            ])
        })
        .xl(|look| {
            look.grid_columns(&[
                Track::AtLeast(13.0, 1.0),
                Track::AtLeast(15.0, 1.7),
                Track::Rem(7.5),
                Track::Rem(7.5),
                Track::Rem(8.5),
                Track::Rem(3.0),
            ])
        })
}

pub fn table_row_height_look() -> Look {
    Look::new().min_h(px(68.0))
}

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

fn chip_trigger_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .h_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn status_face_look() -> Look {
    Look::new().flex().items_center().gap_1()
}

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

pub fn icon_swap_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    ICON_SWAP
}

pub fn label_swap_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    LABEL_SWAP
}

pub fn row_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

pub fn stop(timer: CopyValue<Option<Timer>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(running) = running {
        running.clear();
    }
}

pub fn restart(timer: CopyValue<Option<Timer>>, task: impl FnOnce() + 'static, delay_ms: u64) {
    stop(timer);
    let started = start_timeout(
        {
            let timer = timer.clone();
            move || {
                timer.set(None);
                task();
            }
        },
        delay_ms,
    );
    timer.set(Some(started));
}

#[derive(Clone)]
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

fn glyph_of(icon: Icon, look: Look, stroke_width: f64) -> AnyElement {
    icon.draw()
        .look(look)
        .stroke_width(stroke_width as f32)
        .into_any_element()
}

fn option_glyph_of(status: StatusId) -> AnyElement {
    let meta = status_meta_of(status);
    let style = Look::new().text_color(css_color(meta.color));
    match status {
        StatusId::Backlog => CircleDashedIcon::new().look(style).into_any_element(),
        StatusId::Todo => CircleIcon::new().look(style).into_any_element(),
        StatusId::InProgress => EclipseIcon::new().look(style).into_any_element(),
        StatusId::InReview => EyeIcon::new().look(style).into_any_element(),
        StatusId::Done => CircleCheckIcon::new().look(style).into_any_element(),
    }
}

fn status_face_of(status: StatusId) -> Roots {
    let meta = status_meta_of(status);
    let glyph = glyph_of(meta.icon, Look::new().size_3(), STATUS_STROKE);
    Roots::new().child(glyph).child(meta.label)
}

fn status_key_of(status: &StatusId) -> &'static str {
    status_value_of(*status)
}

pub struct SwapSlot {
    key: Key,
    look: Look,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(SwapSlot);

#[allow(dead_code)]
impl SwapSlot {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            presence,
            motion,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SwapSlot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SwapSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            look,
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .children(children)
            .carried(presence)
    }
}

pub struct DurationFigure {
    key: Key,
    minutes: u32,
    look: Look,
}

component!(DurationFigure);
ndekoui_gpui::default_new!(DurationFigure);

#[allow(dead_code)]
impl DurationFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            minutes: 0,
            look: Look::new(),
        }
    }

    pub fn minutes(mut self, minutes: u32) -> Self {
        self.minutes = minutes;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for DurationFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { minutes, look, .. } = self;

        let parts = duration_parts_of(minutes);
        let hours = f64::from(parts.hours);
        let rest = f64::from(parts.minutes);
        let text = format_duration(minutes);
        let looks = cn([
            Look::new()
                .flex()
                .items_baseline()
                .whitespace_nowrap()
                .tabular(),
            look,
        ]);
        div()
            .look(looks)
            .child(div().look(Look::new().sr_only()).child(text))
            .child(
                html::inline()
                    .look(Look::new())
                    .data("aria-hidden", true)
                    .child(MotionNumber::new().value(hours).suffix("h"))
                    .child(" ")
                    .child(
                        MotionNumber::new()
                            .value(rest)
                            .format(TWO_DIGITS)
                            .suffix("m"),
                    ),
            )
    }
}

pub struct PresenceAvatar {
    key: Key,
    name: &'static str,
    presence: Presence,
}

component!(PresenceAvatar);

#[allow(dead_code)]
impl PresenceAvatar {
    #[track_caller]
    pub fn new(presence: Presence) -> Self {
        Self {
            key: Key::here(),
            name: "",
            presence,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for PresenceAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, presence, .. } = self;

        let meta = presence_meta_of(presence);
        let badge_style = Look::new().var("chip", css_color(meta.color));
        let glyph = glyph_of(meta.icon, Look::new().size_2p5(), GLYPH_STROKE);
        div()
            .look(Look::new().relative().flex().flex_shrink_0())
            .child(Avatar::new().look(Look::new().size_9()).seed(name))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .absolute()
                            .right_neg_0p5()
                            .bottom_neg_0p5()
                            .flex()
                            .rounded_full()
                            .p_px(),
                    )
                    .child(
                        div()
                            .look(cn([
                                badge_style,
                                Look::new()
                                    .using(|look, vars| {
                                        look.chip_3d(vars.color_or("chip", vars.current()))
                                    })
                                    .flex()
                                    .size_4()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full(),
                            ]))
                            .child(glyph),
                    ),
            )
            .child(div().look(Look::new().sr_only()).child(meta.label))
    }
}

pub struct IssueTypeGem {
    key: Key,
    issue_type: IssueType,
    look: Look,
}

component!(IssueTypeGem);

#[allow(dead_code)]
impl IssueTypeGem {
    #[track_caller]
    pub fn new(issue_type: IssueType) -> Self {
        Self {
            key: Key::here(),
            issue_type,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for IssueTypeGem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            issue_type, look, ..
        } = self;

        let meta = issue_type_meta_of(issue_type);
        let gem_style = Look::new().var("gem", css_color(meta.color));
        let glyph = glyph_of(meta.icon, Look::new().size_2p5(), GLYPH_STROKE);
        let looks = cn([
            Look::new()
                .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                .flex()
                .size_4()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(px(4.0)),
            look,
        ]);
        div()
            .look(cn([gem_style, looks]))
            .child(glyph)
            .child(div().look(Look::new().sr_only()).child(meta.label))
    }
}

fn status_trigger_label_of(status: StatusId, task_number: &str) -> String {
    let label = status_label_of(status);
    format!("Status of {task_number}: {label}. Change status")
}

fn chip_style_of(status: StatusId) -> Look {
    let meta = status_meta_of(status);
    Look::new().var("chip", css_color(meta.color))
}

pub struct StatusChipMenu {
    key: Key,
    status: StatusId,
    task_number: &'static str,
    on_change: EventHandler<StatusId>,
}

component!(StatusChipMenu);

#[allow(dead_code)]
impl StatusChipMenu {
    #[track_caller]
    pub fn new(status: StatusId) -> Self {
        Self {
            key: Key::here(),
            status,
            task_number: "",
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn task_number(mut self, task_number: &'static str) -> Self {
        self.task_number = task_number;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(StatusId) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for StatusChipMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            task_number,
            on_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = icon_swap_of(should_reduce_motion());
        let faces = use_swap(window, cx, &status, status_key_of);
        let face_rows = faces.rows();
        let label = status_trigger_label_of(status, task_number);
        let chip_style = chip_style_of(status);
        let status_value = status_value_of(status);
        let change_status = move |value: String| {
            let Some(picked) = status_of(&value) else {
                return;
            };
            on_change.call(picked);
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([chip_style, chip_trigger_look()]))
                    .aria_label(label)
                    .children(face_rows.into_iter().map(|row| {
                        SwapSlot::new(row.presence, variants)
                            .key(row.key)
                            .look(status_face_look())
                            .children(status_face_of(row.item))
                    })),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_48())
                    .child(DropdownMenuLabel::new().child("Status"))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(status_value)
                            .on_value_change(change_status)
                            .children(STATUS_ORDER.into_iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(status_value_of(option))
                                    .value(status_value_of(option))
                                    .close_on_click(true)
                                    .child(option_glyph_of(option))
                                    .child(status_label_of(option))
                            })),
                    ),
            )
    }
}
