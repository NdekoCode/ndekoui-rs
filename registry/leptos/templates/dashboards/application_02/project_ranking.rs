use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;

use super::data::ProjectId;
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

/// A row's rank and figures in the current ranking.
fn ranked_of(rows: &[RankedProject], id: ProjectId) -> Option<(usize, RankedProject)> {
    let rank = rows.iter().position(|row| row.id == id)?;
    Some((rank, rows[rank]))
}

/// A leaving row keeps what it showed last, as motion keeps the last render of a row it plays out.
fn kept_ranked_of(
    found: Option<(usize, RankedProject)>,
    last: Option<&(usize, RankedProject)>,
    first: RankedProject,
) -> (usize, RankedProject) {
    if let Some(found) = found {
        return found;
    }
    let kept = last.copied();
    kept.unwrap_or((0, first))
}

/// The "other" row keeps what it showed last while it leaves.
fn kept_other_of(current: Option<OtherProjects>, last: Option<&OtherProjects>) -> OtherProjects {
    if let Some(current) = current {
        return current;
    }
    let kept = last.copied();
    kept.unwrap_or(NO_OTHER)
}

/// A thin meter whose fill slides into place, so its rounded end never stretches.
#[component]
fn ShareMeter(
    share: Signal<f64>,
    tone: Signal<&'static str>,
    transition: Signal<Transition>,
) -> impl IntoView {
    let class = move || {
        let current_tone = tone.get();
        cn(&["absolute inset-0 rounded-full", current_tone])
    };
    let style = move || {
        let current_share = share.get();
        let current_transition = transition.get();
        meter_style_of(current_share, current_transition)
    };
    view! {
        <span class="bg-foreground/[0.06] relative block h-1 overflow-hidden rounded-full">
            <span class=class style=style></span>
        </span>
    }
}

#[component]
fn RankRow(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] minutes: Signal<u32>,
    #[prop(into)] share: Signal<f64>,
    #[prop(into)] tone: Signal<&'static str>,
    transition: Signal<Transition>,
    #[prop(optional)] is_muted: bool,
) -> impl IntoView {
    let share_amount = Signal::derive(move || percent_amount_of(share.get()));
    let muted = muted_class_of(is_muted);
    let label_class = cn(&["truncate text-[13px] font-medium", muted]);
    view! {
        <div class="grid grid-cols-[2.5rem_minmax(0,1fr)_auto] items-baseline gap-x-2 gap-y-1.5 py-2">
            <MotionNumber value=share_amount suffix="%" class="text-muted-foreground text-xs" />
            <span class=label_class>{move || label.get()}</span>
            <DurationFigure minutes=minutes class="text-[13px]" />
            <span class="col-start-2 col-end-4">
                <ShareMeter share=share tone=tone transition=transition />
            </span>
        </div>
    }
}

/// One ranked project, entering, leaving and moving with the ranking.
#[component]
fn RankedItem(
    id: ProjectId,
    first: RankedProject,
    presence: PresenceRow,
    rows: Signal<Vec<RankedProject>>,
    row_variants: Signal<PresenceMotion>,
    move_transition: Signal<Transition>,
) -> impl IntoView {
    let presence = use_row_presence(presence, row_variants);
    let ranked = Memo::new(move |last: Option<&(usize, RankedProject)>| {
        let found = rows.with(|current| ranked_of(current, id));
        kept_ranked_of(found, last, first)
    });
    let label = Signal::derive(move || ranked.with(|(_, row)| row.name.to_string()));
    let minutes = Signal::derive(move || ranked.with(|(_, row)| row.minutes));
    let share = Signal::derive(move || ranked.with(|(_, row)| row.share));
    let tone = Signal::derive(move || ranked.with(|(rank, _)| meter_tone_of(*rank)));
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <RankRow
                label=label
                minutes=minutes
                share=share
                tone=tone
                transition=move_transition
            />
        </li>
    }
}

/// Shares read as text first: percentage, name, a thin meter, the time. Rows travel when the
/// ranking changes.
#[component]
pub fn ProjectRanking(
    #[prop(into)] rows: Signal<Vec<RankedProject>>,
    #[prop(into)] other: Signal<Option<OtherProjects>>,
    #[prop(into)] empty_line: Signal<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let move_transition = Signal::derive(move || move_transition_of(should_reduce_motion.get()));
    let is_empty = move || rows.with(Vec::is_empty);
    let slide = use_layout_slide();
    let drawn = RwSignal::new(rows.get_untracked());
    // Effects run after mount, and never on the server. The rows are measured where they stand
    // before the page shows the new ranking, then move to their new places.
    Effect::new(move |_| {
        let next = rows.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let transition = move_transition.get_untracked();
        let reduces_motion = should_reduce_motion.get_untracked();
        slide.slide_on_change(transition, reduces_motion);
        drawn.set(next);
    });
    let list = use_presence_list(drawn, |row: &RankedProject| row.id, PresenceMode::Sync);
    let shown_rows = Signal::derive(move || drawn.get());
    let has_other = Signal::derive(move || other.with(Option::is_some));
    let other_presence = use_presence(has_other, row_variants);
    let kept_other = Memo::new(move |last: Option<&OtherProjects>| {
        let current = other.get();
        kept_other_of(current, last)
    });
    let other_label = Signal::derive(move || {
        let count = kept_other.with(|kept| kept.count);
        other_label_of(count)
    });
    let other_minutes = Signal::derive(move || kept_other.with(|kept| kept.minutes));
    let other_share = Signal::derive(move || kept_other.with(|kept| kept.share));
    view! {
        <div class="flex flex-col">
            <Show when=is_empty>
                <p class="text-muted-foreground py-6 text-center text-[13px] text-balance">
                    {move || empty_line.get()}
                </p>
            </Show>
            <ol class="flex flex-col" node_ref=slide.node()>
                <For each=move || list.rows() key=|row| row.key let:row>
                    <RankedItem
                        id=row.key
                        first=row.item
                        presence=row.presence
                        rows=shown_rows
                        row_variants=row_variants
                        move_transition=move_transition
                    />
                </For>
            </ol>
            <Show when=move || other_presence.is_mounted()>
                <div style=move || other_presence.style() node_ref=other_presence.node()>
                    <RankRow
                        label=other_label
                        minutes=other_minutes
                        share=other_share
                        tone=OTHER_TONE
                        transition=move_transition
                        is_muted=true
                    />
                </div>
            </Show>
        </div>
    }
}
