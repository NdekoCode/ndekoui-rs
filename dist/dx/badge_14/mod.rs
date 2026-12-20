use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, ScanIcon};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::scan_cells::ScanCells;
use self::parts::scan_pattern::{BADGE_GAP, CARD_PADDING, GRID, grains_of};
use self::parts::use_hover::use_hover;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

/// Long enough in each state for the pour, the landing and the growing
/// back to be seen whole.
const READY_HOLD_MS: f64 = 1500.0;

const SCANNED_HOLD_MS: f64 = 3700.0;

const REGROW_HOLD_MS: f64 = 1200.0;

const SAMPLE_CODE: &str = "ndekoui-entry-0042";

fn phases() -> Vec<Segment> {
    vec![
        Segment::new("ready", "Ready"),
        Segment::new("scanned", "Scanned"),
    ]
}

fn phase_of(is_scanned: bool) -> &'static str {
    if is_scanned {
        return "scanned";
    }
    "ready"
}

fn status_line_of(is_scanned: bool) -> &'static str {
    if is_scanned {
        return SCANNED_LABEL;
    }
    READY_LABEL
}

/// A scan badge that pours its code into the badge and grows it back, on
/// its own until a pointer rests on it, or from the state switch.
#[component]
pub fn Badge14() -> Element {
    let mut is_scanned = use_signal(|| false);
    let mut announcement = use_signal(String::new);
    let hover = use_hover();
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(READY_HOLD_MS, move || is_scanned.set(true)),
            AutoplayStep::new(SCANNED_HOLD_MS, move || is_scanned.set(false)),
        ],
        AutoplayOptions::new()
            .loop_after(REGROW_HOLD_MS)
            .on_reset(move || is_scanned.set(false))
            .enabled(!hover.is_hovered()),
    );
    let kept = use_kept_height();
    let choose = move |phase: String| {
        let is_scanned_now = phase == "scanned";
        is_scanned.set(is_scanned_now);
        let line = status_line_of(is_scanned_now);
        announcement.set(line.to_string());
    };
    let scanned = is_scanned();
    rsx! {
        div {
            class: "flex w-full max-w-[22rem] flex-col items-center gap-5",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            ScanBadge { value: SAMPLE_CODE, is_scanned: scanned }
            Segments {
                value: phase_of(scanned),
                segments: phases(),
                on_value_change: choose,
                label: "Scan state",
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// One module of the code: 9px, and narrower where the container is too
/// narrow for the whole code.
const UNIT_STYLE: &str = "--u:min(0.5625rem, 3.4cqw)";

/// The badge reads Scanned once most of the grains have landed in it.
const LABEL_AT_MS: u64 = 1100;

/// The tint rises in the badge from the first grain that lands to the
/// last.
const FILL_DELAY_MS: u32 = 400;

const FILL_MS: u32 = 900;

const DRAIN_MS: u32 = 200;

const EASE_IN_OUT: &str = "cubic-bezier(0.77, 0, 0.175, 1)";

const EASE_OUT: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const STILL_FADE: &str = "opacity 200ms linear";

const STATUS_ROW: &str = "flex items-center gap-1.5";

const READY_LABEL: &str = "Ready to scan";

const SCANNED_LABEL: &str = "Scanned";

const CARD_CLASS: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BADGE_CLASS: &str = "data-[scanned=true]:text-success-foreground data-[scanned=true]:ring-success/30 relative z-10 h-6 gap-0 overflow-hidden rounded-full px-2.5 transition-[color,box-shadow] duration-300";

fn card_style() -> String {
    format!("padding:calc(var(--u) * {CARD_PADDING})")
}

fn code_style() -> String {
    format!("width:calc(var(--u) * {GRID})")
}

fn badge_style() -> String {
    format!("margin-top:calc(var(--u) * {BADGE_GAP})")
}

fn landing_delay_of(is_still: bool) -> u64 {
    if is_still {
        return 0;
    }
    LABEL_AT_MS
}

fn status_key_of(is_scanned: bool) -> &'static str {
    if is_scanned {
        return "scanned";
    }
    "ready"
}

fn fill_opacity_of(is_filled: bool) -> u8 {
    if is_filled {
        return 1;
    }
    0
}

fn fill_style_of(is_filled: bool, is_still: bool) -> String {
    if is_still {
        let opacity = fill_opacity_of(is_filled);
        return format!("opacity:{opacity};transition:{STILL_FADE}");
    }
    if is_filled {
        return format!("scale:1 1;transition:scale {FILL_MS}ms {EASE_IN_OUT} {FILL_DELAY_MS}ms");
    }
    format!("scale:1 0;transition:scale {DRAIN_MS}ms {EASE_OUT}")
}

/// True once the grains of a scan have had the time to land. Going back
/// to unscanned is at once.
fn use_landed(is_scanned: bool, landing_ms: u64) -> bool {
    let mut has_landed = use_signal(|| is_scanned);
    let follow = use_reactive(
        (&is_scanned, &landing_ms),
        move |(is_scanned, landing_ms)| {
            let landed = has_landed();
            if !is_scanned {
                if landed {
                    has_landed.set(false);
                }
                return;
            }
            if landed {
                return;
            }
            let timer = start_timeout(move || has_landed.set(true), landing_ms);
            on_cleanup(move || timer.clear());
        },
    );
    use_cleanup_effect(follow);
    let landed = has_landed();
    is_scanned && landed
}

/// What the badge says: ready, or scanned with a check.
#[component]
fn Status(is_scanned: bool, ready_label: &'static str, scanned_label: &'static str) -> Element {
    if is_scanned {
        return rsx! {
            span { class: STATUS_ROW,
                CheckIcon { stroke_width: 2.25 }
                "{scanned_label}"
            }
        };
    }
    rsx! {
        span { class: STATUS_ROW,
            ScanIcon {}
            "{ready_label}"
        }
    }
}

/// A code drawn in cells, with a badge under it. When the code is scanned
/// the cells fall like grains into the badge, which fills with the success
/// tint as they land and then says Scanned; when it is ready again they
/// grow back from the top left corner. Each cell is a transition of its
/// own, so the browser moves them and nothing runs at rest. Under reduced
/// motion the cells fade where they stand. The change is not announced:
/// say it where the scan is handled.
#[component]
fn ScanBadge(
    /// What the code stands for: one text always draws one code. It is a
    /// picture of a code, not one a camera can read.
    #[props(into)]
    value: String,
    /// True once the code was scanned: its cells pour into the badge. Back
    /// to false, they grow back.
    is_scanned: bool,
    /// What the badge says before the scan.
    #[props(default = READY_LABEL)]
    ready_label: &'static str,
    /// What it says once the cells have landed.
    #[props(default = SCANNED_LABEL)]
    scanned_label: &'static str,
    #[props(into)] class: Option<String>,
) -> Element {
    let reduced_motion = use_prefers_reduced_motion();
    let is_still = reduced_motion();
    let draw = use_reactive((&value,), |(value,)| grains_of(&value));
    let grains = use_memo(draw);
    let is_label_scanned = use_landed(is_scanned, landing_delay_of(is_still));
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["@container w-full", &caller_classes]);
    let fill_style = fill_style_of(is_scanned, is_still);
    rsx! {
        div { class: classes,
            div {
                style: UNIT_STYLE,
                class: "mx-auto flex w-fit flex-col items-center",
                div { style: card_style(), class: CARD_CLASS,
                    div { style: code_style(), class: "relative aspect-square",
                        ScanCells {
                            grains: grains(),
                            is_fallen: is_scanned,
                            is_still,
                        }
                    }
                }
                Badge {
                    variant: BadgeVariant::Outline,
                    "data-scanned": "{is_label_scanned}",
                    style: badge_style(),
                    class: BADGE_CLASS,
                    span {
                        "aria-hidden": "true",
                        style: fill_style,
                        class: "bg-success/10 absolute inset-0 origin-bottom",
                    }
                    AnimatedSize {
                        r#as: AnimatedSizeAs::Span,
                        axis: SizeAxis::Width,
                        content_class: "relative flex",
                        Swap { swap_key: status_key_of(is_label_scanned),
                            Status {
                                is_scanned: is_label_scanned,
                                ready_label,
                                scanned_label,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
