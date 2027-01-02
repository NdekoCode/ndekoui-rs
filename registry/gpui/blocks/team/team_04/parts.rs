use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    BookmarkIcon, CheckIcon, CircleAlertIcon, ClockIcon, Icon, MinusIcon, MoonIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{IssueType, Member, Presence, RoleName};

const GEM_STROKE: f64 = 2.5;

const BADGE_STROKE: f64 = 2.75;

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

pub fn role_label_of(role: RoleName) -> &'static str {
    match role {
        RoleName::Manager => "Manager",
        RoleName::Member => "Member",
        RoleName::Viewer => "Viewer",
    }
}

pub fn format_minutes(minutes: usize) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

pub struct TeamTile {
    key: Key,
    name: &'static str,
    color: &'static str,
}

component!(TeamTile);
ndekoui_gpui::default_new!(TeamTile);

#[allow(dead_code)]
impl TeamTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            color: "",
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for TeamTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, color, .. } = self;

        MeshTile::new()
            .look(Look::new().size_10().rounded(theme().radius_xl))
            .seed(name)
            .color(css_color(color))
    }
}

pub struct IssueTypeGem {
    key: Key,
    issue_type: IssueType,
}

component!(IssueTypeGem);

#[allow(dead_code)]
impl IssueTypeGem {
    #[track_caller]
    pub fn new(issue_type: IssueType) -> Self {
        Self {
            key: Key::here(),
            issue_type,
        }
    }
}

impl RenderOnce for IssueTypeGem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { issue_type, .. } = self;

        let meta = issue_type_meta_of(issue_type);
        let gem_style = Look::new().var("gem", css_color(meta.color));
        div()
            .look(cn([
                gem_style,
                Look::new()
                    .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                    .flex()
                    .size_4()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0)),
            ]))
            .role(Role::Image)
            .aria_label(meta.label)
            .child(
                (meta.glyph)
                    .draw()
                    .look(Look::new().size_2p5())
                    .stroke_width(GEM_STROKE as f32)
                    .into_any_element(),
            )
    }
}

pub struct MemberAvatar {
    key: Key,
    member: Member,
    look: Look,
}

component!(MemberAvatar);

#[allow(dead_code)]
impl MemberAvatar {
    #[track_caller]
    pub fn new(member: Member) -> Self {
        Self {
            key: Key::here(),
            member,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MemberAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, look, .. } = self;

        let looks = cn([Look::new().size_7().text_size(px(10.0)), look]);
        Avatar::new().look(looks).seed(member.name)
    }
}

pub struct PresenceAvatar {
    key: Key,
    member: Member,
}

component!(PresenceAvatar);

#[allow(dead_code)]
impl PresenceAvatar {
    #[track_caller]
    pub fn new(member: Member) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for PresenceAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        let presence = presence_meta_of(member.presence);
        let badge_style = Look::new().var("chip", css_color(presence.color));
        div()
            .look(Look::new().relative().flex().flex_shrink_0())
            .child(MemberAvatar::new(member).look(Look::new().size_8().text_size(px(11.0))))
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
                    .data("aria-hidden", true)
                    .child(
                        div()
                            .look(cn([
                                badge_style,
                                Look::new()
                                    .using(|look, vars| {
                                        look.chip_3d(vars.color_or("chip", vars.current()))
                                    })
                                    .flex()
                                    .size_3p5()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full(),
                            ]))
                            .child(
                                (presence.glyph)
                                    .draw()
                                    .look(Look::new().size_2())
                                    .stroke_width(BADGE_STROKE as f32)
                                    .into_any_element(),
                            ),
                    ),
            )
            .child(div().look(Look::new().sr_only()).child(presence.label))
    }
}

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

fn figure_look() -> Look {
    Look::new().relative().flex().overflow_hidden().tabular()
}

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

pub struct SlidingFigure {
    key: Key,
    value: usize,
    format: Callback<usize, String>,
    look: Look,
}

component!(SlidingFigure);

#[allow(dead_code)]
impl SlidingFigure {
    #[track_caller]
    pub fn new(format: impl Fn(usize) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            value: 0,
            format: Callback::new(format),
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SlidingFigure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            format,
            look,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let shown = use_hook(window, cx, || CopyValue::new(shown_of(None, value)));
        let previous = *shown.peek();
        let current = shown_of(Some(&previous), value);
        shown.set(current);
        let motion = slide_motion_of(should_reduce_motion(), current.direction);
        let text = format.call(value);
        let list = use_swap(window, cx, &text, String::clone);
        let rows = list.rows();
        let looks = cn([figure_look(), look]);
        div().look(looks).children(rows.into_iter().map(|row| {
            FigureRow::new(row.presence, motion)
                .key(row.key.to_string())
                .text(row.item.to_string())
        }))
    }
}

struct FigureRow {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FigureRow);

impl FigureRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for FigureRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().whitespace_nowrap(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}
