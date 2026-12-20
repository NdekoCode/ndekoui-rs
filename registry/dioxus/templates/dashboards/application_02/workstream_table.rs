use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;

use super::data::{Health, Lead};
use super::health_figures::{Totals, WorkstreamRow, percent_amount_of};

const TABLE_GRID: &str = "grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 px-4 sm:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)_2.75rem_2.75rem_3.5rem_minmax(5.5rem,1fr)_6rem]";

const WIDE_CELL: &str = "hidden sm:flex";

const FIGURE_CELL: &str = "hidden justify-end text-[13px] sm:flex";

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

fn first_name_of(lead: &Lead) -> &'static str {
    let mut words = lead.name.split(' ');
    let first_name = words.next();
    first_name.unwrap_or(lead.name)
}

fn quiet_class_of(is_quiet: bool) -> String {
    if is_quiet {
        return "text-muted-foreground".to_string();
    }
    String::new()
}

/// The fill slides in from the left, as motion writes `x`: `none` once it fills the meter.
fn fill_transform_of(share: f64) -> String {
    let hidden_share = 1.0 - share;
    if hidden_share == 0.0 {
        return "none".to_string();
    }
    let hidden_percent = hidden_share * 100.0;
    format!("translateX(-{hidden_percent}%)")
}

fn fill_style_of(share: f64, transition: Transition) -> String {
    let transform = fill_transform_of(share);
    let timing = transition.css_timing();
    let glide = timing.transition("transform");
    format!("transform:{transform};transition:{glide}")
}

fn phone_line_of(row: &WorkstreamRow) -> String {
    let lead_first_name = first_name_of(row.lead);
    format!("{} of {} done · {lead_first_name}", row.done, row.planned)
}

#[component]
fn Figure(value: u32, #[props(default)] is_quiet: bool) -> Element {
    let shown = f64::from(value);
    let class = quiet_class_of(is_quiet);
    rsx! {
        MotionNumber { value: shown, class }
    }
}

#[component]
fn ProgressCell(share: f64, transition: Transition) -> Element {
    let share_amount = percent_amount_of(share);
    let fill_style = fill_style_of(share, transition);
    let class = cn(&[WIDE_CELL, "items-center gap-2"]);
    rsx! {
        div { role: "cell", class,
            span { class: "bg-foreground/[0.08] relative block h-1 min-w-0 flex-1 overflow-hidden rounded-full",
                span {
                    class: "bg-primary absolute inset-0 rounded-full",
                    style: fill_style,
                }
            }
            MotionNumber {
                value: share_amount,
                suffix: "%",
                class: "text-muted-foreground w-9 justify-end text-xs",
            }
        }
    }
}

#[component]
fn LeadCell(lead: &'static Lead) -> Element {
    let class = cn(&[WIDE_CELL, "min-w-0 items-center gap-2"]);
    let first_name = first_name_of(lead);
    rsx! {
        div { role: "cell", class,
            Avatar { class: "size-6", seed: "{lead.name}" }
            span { class: "truncate text-[13px]", "{first_name}" }
        }
    }
}

#[component]
fn HealthChip(health: Health) -> Element {
    let meta = health.meta();
    rsx! {
        Chip { color: meta.color,
            span {
                "aria-hidden": "true",
                class: "size-1.5 rounded-full bg-(--chip)",
            }
            "{meta.label}"
        }
    }
}

/// One workstream, entering and leaving in place when the filter or the sprint changes.
#[component]
fn WorkstreamItem(
    row: WorkstreamRow,
    presence: PresenceRow,
    row_variants: PresenceMotion,
    transition: Transition,
) -> Element {
    let presence = use_row_presence(presence, row_variants);
    let is_block_free = row.blocked == 0;
    let phone_line = phone_line_of(&row);
    let row_class = cn(&[TABLE_GRID, "min-h-12 py-2.5"]);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { role: "row", class: row_class,
                div { role: "cell", class: "flex min-w-0 flex-col gap-0.5",
                    span { class: "truncate text-[13px] font-medium", "{row.name}" }
                    span { class: "text-muted-foreground text-xs tabular-nums sm:hidden",
                        "{phone_line}"
                    }
                }
                LeadCell { lead: row.lead }
                div { role: "cell", class: FIGURE_CELL,
                    Figure { value: row.done }
                }
                div { role: "cell", class: FIGURE_CELL,
                    Figure { value: row.open }
                }
                div { role: "cell", class: FIGURE_CELL,
                    Figure { value: row.blocked, is_quiet: is_block_free }
                }
                ProgressCell { share: row.share, transition }
                div { role: "cell", class: "flex justify-end sm:justify-start",
                    HealthChip { health: row.health }
                }
            }
        }
    }
}

/// One grid for the header, the rows and the totals, so the figures line up. Rows enter and
/// leave in place. The children show under the rows while the table is empty.
#[component]
pub fn WorkstreamTable(
    rows: Vec<WorkstreamRow>,
    #[props(!optional)] totals: Option<Totals>,
    is_empty: bool,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let row_variants = row_variants_of(reduces_motion);
    let transition = move_transition_of(reduces_motion);
    let list = use_presence_list(&rows, |row: &WorkstreamRow| row.id, PresenceMode::Sync);
    let items = list.rows();
    let header_class = cn(&[
        TABLE_GRID,
        "hairline-b border-border text-muted-foreground h-9 text-xs font-medium",
    ]);
    let totals_class = cn(&[
        TABLE_GRID,
        "hairline-t border-border min-h-11 py-2.5 font-medium",
    ]);
    rsx! {
        div {
            role: "table",
            "aria-label": "Workstreams",
            class: "flex flex-col",
            div { role: "rowgroup",
                div { role: "row", class: header_class,
                    span { role: "columnheader", "Workstream" }
                    span { role: "columnheader", class: WIDE_CELL, "Lead" }
                    span { role: "columnheader", class: FIGURE_CELL, "Done" }
                    span { role: "columnheader", class: FIGURE_CELL, "Open" }
                    span { role: "columnheader", class: FIGURE_CELL, "Blocked" }
                    span { role: "columnheader", class: WIDE_CELL, "Progress" }
                    span {
                        role: "columnheader",
                        class: "flex justify-end sm:justify-start",
                        "Health"
                    }
                }
            }
            div { role: "rowgroup", class: "hairline-divide-y divide-border",
                for item in items {
                    WorkstreamItem {
                        key: "{item.key}",
                        row: item.item,
                        presence: item.presence,
                        row_variants,
                        transition,
                    }
                }
            }
            if is_empty {
                {children}
            }
            if let Some(totals) = totals {
                div { role: "rowgroup",
                    div { role: "row", class: totals_class,
                        span { role: "rowheader", class: "text-[13px]", "All workstreams" }
                        span { role: "cell", class: WIDE_CELL }
                        div { role: "cell", class: FIGURE_CELL,
                            Figure { value: totals.done }
                        }
                        div { role: "cell", class: FIGURE_CELL,
                            Figure { value: totals.open }
                        }
                        div { role: "cell", class: FIGURE_CELL,
                            Figure { value: totals.blocked }
                        }
                        ProgressCell { share: totals.share, transition }
                        span {
                            role: "cell",
                            class: "text-muted-foreground flex justify-end text-xs tabular-nums sm:justify-start",
                            "{totals.done} of {totals.planned}"
                        }
                    }
                }
            }
        }
    }
}
