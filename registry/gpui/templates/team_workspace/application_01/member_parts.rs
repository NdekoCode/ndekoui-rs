use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CheckIcon, CircleCheckIcon, CircleDashedIcon, CircleIcon, ClockIcon, EclipseIcon, EyeIcon,
    Icon, MoonIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{BOARD_ORDER, Member, Presence, StatusId, status_icon_of};
use super::task_model::{status_id_of, status_of};

pub fn member_grid_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(2)
        .from_width(px(480.0), |look| look.grid_cols(3))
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

pub fn member_card_height_look() -> Look {
    Look::new().xl(|look| look.min_h(px(84.0)))
}

pub fn figure_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .xl(|look| look.hidden())
}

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

pub fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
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
    let meta = status_chip_meta_of(status);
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
    let meta = status_chip_meta_of(status);
    let glyph = glyph_of(meta.icon, Look::new().size_3(), STATUS_STROKE);
    Roots::new().child(glyph).child(meta.label)
}

fn status_key_of(status: &StatusId) -> &'static str {
    status.value()
}

fn status_label_of(status: StatusId) -> &'static str {
    let meta = status_chip_meta_of(status);
    meta.label
}

struct SwapSlot {
    key: Key,
    look: Look,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(SwapSlot);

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

fn status_trigger_label_of(status: StatusId, task_number: &str) -> String {
    let label = status_label_of(status);
    format!("Status of {task_number}: {label}. Change status")
}

fn chip_style_of(status: StatusId) -> Look {
    let meta = status_chip_meta_of(status);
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
        let variants = swap_variants_of(should_reduce_motion());
        let faces = use_swap(window, cx, &status, status_key_of);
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
                            .children(BOARD_ORDER.into_iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(option.value())
                                    .value(option.value())
                                    .close_on_click(true)
                                    .child(option_glyph_of(option))
                                    .child(status_label_of(option))
                            })),
                    ),
            )
    }
}
