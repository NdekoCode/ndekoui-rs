use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chip::Chip;

use super::cohort_model::{
    COHORT_ROWS, Cohort, Selection, WEEK_AVERAGES, cell_of, format_count, percent_of, week_label_of,
};
use super::data::WEEK_COUNT;

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT);

const FADE_OUT: Transition = Transition::tween(0.12, EASE_OUT);

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CURVE_FADE: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

const BAR: &str = "absolute inset-x-0 bottom-0 rounded-[3px] transition-colors duration-150";

#[derive(Clone, PartialEq)]
struct Comparison {
    label: String,
    color: &'static str,
}

fn comparison_of(delta_points: i32, week: usize) -> Comparison {
    if week == 0 {
        return Comparison {
            label: "Every cohort starts at 100%".to_string(),
            color: "var(--muted-foreground)",
        };
    }
    let average_name = format!("the week {week} average");
    if delta_points > 0 {
        return Comparison {
            label: format!("{delta_points} pts above {average_name}"),
            color: "var(--success)",
        };
    }
    if delta_points < 0 {
        let gap = delta_points.abs();
        return Comparison {
            label: format!("{gap} pts below {average_name}"),
            color: "var(--warning)",
        };
    }
    Comparison {
        label: format!("Level with {average_name}"),
        color: "var(--muted-foreground)",
    }
}

/// How the selected cell compares with the average of every cohort that reached its week.
fn comparison_at(selection: Selection) -> Comparison {
    let (_, cell) = cell_of(selection);
    let average = WEEK_AVERAGES[selection.week];
    let percent = percent_of(cell.rate);
    let average_percent = percent_of(average.rate);
    let delta_points = percent - average_percent;
    comparison_of(delta_points, selection.week)
}

fn bar_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-primary";
    }
    "bg-foreground/12"
}

fn height_of(rate: f64) -> String {
    let percent = rate * 100.0;
    format!("{percent}%")
}

/// The week the curve marks: the selected one while the curve is the selected cohort's, the last
/// one it marked while it fades out.
fn kept_week_of(selection: Selection, cohort_index: usize, last: Option<&usize>) -> usize {
    let is_current = selection.cohort_index == cohort_index;
    if is_current {
        return selection.week;
    }
    let Some(kept) = last else {
        return selection.week;
    };
    *kept
}

fn curve_key_of(selection: &Selection) -> &'static str {
    let cohort = &COHORT_ROWS[selection.cohort_index];
    cohort.id
}

fn bar_of(cohort: &'static Cohort, week: usize, selected_week: Memo<usize>) -> AnyView {
    let Some(cell) = cohort.cells.get(week).copied() else {
        return view! {
            <span class="hairline-border border-foreground/15 h-2 flex-1 rounded-[3px] border-dashed"></span>
        }
        .into_any();
    };
    let average = WEEK_AVERAGES[week];
    let bar_height = height_of(cell.rate);
    let bar_style = format!("height:{bar_height}");
    let line_bottom = height_of(average.rate);
    let line_style = format!("bottom:{line_bottom}");
    let bar_class = move || {
        let is_selected = selected_week.get() == week;
        let tone = bar_tone_of(is_selected);
        cn(&[BAR, tone])
    };
    view! {
        <span class="relative h-full flex-1">
            <span style=bar_style class=bar_class></span>
            <span
                style=line_style
                class="bg-foreground/60 absolute -inset-x-0.5 h-0.5 rounded-full"
            ></span>
        </span>
    }
    .into_any()
}

/// The selected cohort week by week, each bar against the average of every cohort that reached
/// that week.
#[component]
fn CohortCurve(cohort: &'static Cohort, selected_week: Memo<usize>) -> impl IntoView {
    let bars = (0..WEEK_COUNT).map(|week| bar_of(cohort, week, selected_week));
    let bars = bars.collect_view();
    let labels = (0..WEEK_COUNT).map(|week| {
        let short = format!("W{week}");
        view! { <span class="flex-1 text-center">{short}</span> }
    });
    let labels = labels.collect_view();
    view! {
        <div class="flex flex-col gap-1.5">
            <div aria-hidden="true" class="flex h-24 items-end gap-1.5">
                {bars}
            </div>
            <div
                aria-hidden="true"
                class="text-muted-foreground flex gap-1.5 text-[11px] tabular-nums"
            >
                {labels}
            </div>
        </div>
    }
}

/// One cohort's curve, fading in, at rest or fading out.
#[component]
fn CurveRow(
    cohort_index: usize,
    presence: PresenceRow,
    selection: Signal<Selection>,
) -> impl IntoView {
    let presence = use_row_presence(presence, CURVE_FADE);
    let selected_week = Memo::new(move |last: Option<&usize>| {
        let current = selection.get();
        kept_week_of(current, cohort_index, last)
    });
    let cohort = &COHORT_ROWS[cohort_index];
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <CohortCurve cohort=cohort selected_week=selected_week />
        </div>
    }
}

/// The selected cell: its share, how it compares with the average, and its cohort week by week.
#[component]
pub fn CohortPanel(#[prop(into)] selection: Signal<Selection>) -> impl IntoView {
    let picked = Memo::new(move |_| cell_of(selection.get()));
    let comparison = Memo::new(move |_| comparison_at(selection.get()));
    let cohort_line = move || {
        let current = selection.get();
        let (cohort, _) = cell_of(current);
        let week_label = week_label_of(current.week);
        format!("{} cohort · {week_label}", cohort.label)
    };
    let percent = Signal::derive(move || {
        let (_, cell) = picked.get();
        let rounded = percent_of(cell.rate);
        f64::from(rounded)
    });
    let customers_line = move || {
        let (cohort, cell) = picked.get();
        let retained = format_count(cell.retained);
        let size = format_count(cohort.size);
        format!("{retained} of {size} customers still subscribed")
    };
    let comparison_color = Signal::derive(move || comparison.with(|shown| shown.color.to_string()));
    let comparison_label = move || comparison.with(|shown| shown.label.clone());
    let curve_title = move || {
        let (cohort, _) = picked.get();
        format!("{} week by week", cohort.label)
    };
    let curves = use_swap(selection, curve_key_of);
    view! {
        <div class="flex flex-col gap-5">
            <div class="flex flex-col gap-1">
                <p class="text-muted-foreground text-xs">{cohort_line}</p>
                <MotionNumber value=percent suffix="%" class="text-3xl leading-9 font-semibold" />
                <p class="text-muted-foreground text-[13px] text-pretty">{customers_line}</p>
            </div>
            <Chip color=comparison_color class="h-6 px-2 text-xs">
                {comparison_label}
            </Chip>
            <div class="flex flex-col gap-2">
                <p class="text-xs font-medium">{curve_title}</p>
                <div class="relative">
                    <For each=move || curves.rows() key=|row| row.key let:row>
                        <CurveRow
                            cohort_index=row.item.cohort_index
                            presence=row.presence
                            selection=selection
                        />
                    </For>
                </div>
                <p class="text-muted-foreground text-xs text-pretty">
                    "Bars are this cohort, the line on each is the average of every cohort"
                </p>
            </div>
        </div>
    }
}
