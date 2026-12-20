use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;

use super::duration_figure::DurationFigure;
use super::weekly_figures::{OtherProjects, RankedProject};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ROW_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const MOVE_TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

const OTHER_TONE: &str = "bg-foreground/15";

/// The "other" row before there ever was one.
const NO_OTHER: OtherProjects = OtherProjects {
    count: 0,
    minutes: 0,
    share: 0.0,
};

/// A ranked project with its place, which a leaving row keeps.
#[derive(Clone, Copy, PartialEq)]
struct RankedEntry {
    rank: usize,
    project: RankedProject,
}

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_VARIANTS
}

fn move_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MOVE_TRANSITION
}

fn meter_tone_of(rank: usize) -> &'static str {
    if rank == 0 {
        return "bg-primary";
    }
    "bg-foreground/25"
}

fn other_label_of(count: usize) -> String {
    if count == 1 {
        return "1 other project".to_string();
    }
    format!("{count} other projects")
}

fn percent_amount_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

fn muted_class_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "text-muted-foreground font-normal";
    }
    ""
}

/// The fill slides in from the left, as motion writes `x`: `none` once it fills the meter.
fn meter_transform_of(share: f64) -> String {
    let hidden_share = 1.0 - share;
    if hidden_share == 0.0 {
        return "none".to_string();
    }
    let hidden_percent = hidden_share * 100.0;
    format!("translateX(-{hidden_percent}%)")
}

fn meter_style_of(share: f64, transition: Transition) -> String {
    let transform = meter_transform_of(share);
    let timing = transition.css_timing();
    let glide = timing.transition("transform");
    format!("transform:{transform};transition:{glide}")
}

fn entries_of(rows: &[RankedProject]) -> Vec<RankedEntry> {
    let mut entries = Vec::new();
    for (rank, project) in rows.iter().enumerate() {
        entries.push(RankedEntry {
            rank,
            project: *project,
        });
    }
    entries
}

/// The ids of the ranked projects in order, which the slide follows.
fn layout_of(rows: &[RankedProject]) -> String {
    let ids: Vec<&str> = rows.iter().map(|row| row.id.value()).collect();
    ids.join(" ")
}

/// The "other" row keeps what it showed last while it leaves.
fn kept_other_of(current: Option<OtherProjects>, last: OtherProjects) -> OtherProjects {
    let Some(current) = current else {
        return last;
    };
    current
}

/// A thin meter whose fill slides into place, so its rounded end never stretches.
#[component]
fn ShareMeter(share: f64, tone: &'static str, transition: Transition) -> Element {
    let class = cn(&["absolute inset-0 rounded-full", tone]);
    let style = meter_style_of(share, transition);
    rsx! {
        span { class: "bg-foreground/[0.06] relative block h-1 overflow-hidden rounded-full",
            span { class, style }
        }
    }
}

#[component]
fn RankRow(
    #[props(into)] label: String,
    minutes: u32,
    share: f64,
    tone: &'static str,
    transition: Transition,
    #[props(default)] is_muted: bool,
) -> Element {
    let share_amount = percent_amount_of(share);
    let muted = muted_class_of(is_muted);
    let label_class = cn(&["truncate text-[13px] font-medium", muted]);
    rsx! {
        div { class: "grid grid-cols-[2.5rem_minmax(0,1fr)_auto] items-baseline gap-x-2 gap-y-1.5 py-2",
            MotionNumber {
                value: share_amount,
                suffix: "%",
                class: "text-muted-foreground text-xs",
            }
            span { class: label_class, "{label}" }
            DurationFigure { minutes, class: "text-[13px]" }
            span { class: "col-start-2 col-end-4",
                ShareMeter { share, tone, transition }
            }
        }
    }
}

/// One ranked project, entering, leaving and moving with the ranking.
#[component]
fn RankedItem(
    entry: RankedEntry,
    presence: PresenceRow,
    row_variants: PresenceMotion,
    move_transition: Transition,
) -> Element {
    let presence = use_row_presence(presence, row_variants);
    let project = entry.project;
    let tone = meter_tone_of(entry.rank);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            RankRow {
                label: project.name,
                minutes: project.minutes,
                share: project.share,
                tone,
                transition: move_transition,
            }
        }
    }
}

/// Shares read as text first: percentage, name, a thin meter, the time. Rows travel when the
/// ranking changes.
#[component]
pub fn ProjectRanking(
    rows: Vec<RankedProject>,
    #[props(!optional)] other: Option<OtherProjects>,
    empty_line: String,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let row_variants = row_variants_of(reduces_motion);
    let move_transition = move_transition_of(reduces_motion);
    let is_empty = rows.is_empty();
    let layout = layout_of(&rows);
    let slide = use_layout_slide();
    // Measures the rows before the list below changes the page.
    slide.follow(&layout, &move_transition, reduces_motion);
    let entries = entries_of(&rows);
    let list = use_presence_list(
        &entries,
        |entry: &RankedEntry| entry.project.id.value(),
        PresenceMode::Sync,
    );
    let items = list.rows();
    let has_other = other.is_some();
    let other_presence = use_presence(has_other, row_variants);
    let mut kept_other = use_hook(|| CopyValue::new(NO_OTHER));
    let last_other = kept_other.cloned();
    let shown_other = kept_other_of(other, last_other);
    kept_other.set(shown_other);
    let other_label = other_label_of(shown_other.count);
    rsx! {
        div { class: "flex flex-col",
            if is_empty {
                p { class: "text-muted-foreground py-6 text-center text-[13px] text-balance",
                    "{empty_line}"
                }
            }
            ol {
                class: "flex flex-col",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for item in items {
                    RankedItem {
                        key: "{item.key}",
                        entry: item.item,
                        presence: item.presence,
                        row_variants,
                        move_transition,
                    }
                }
            }
            if other_presence.is_mounted() {
                div {
                    style: other_presence.style(),
                    "data-ndekoui-presence": other_presence.mark(),
                    onmounted: move |event| other_presence.on_mounted(event),
                    RankRow {
                        label: other_label,
                        minutes: shown_other.minutes,
                        share: shown_other.share,
                        tone: OTHER_TONE,
                        transition: move_transition,
                        is_muted: true,
                    }
                }
            }
        }
    }
}
