use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, ScanIcon};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::scan_cells::ScanCells;
use super::parts::scan_pattern::{BADGE_GAP, CARD_PADDING, GRID, grains_of};
use super::parts::use_hover::use_hover;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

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
pub fn Badge14() -> impl IntoView {
    let is_scanned = RwSignal::new(false);
    let announcement = RwSignal::new(String::new());
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(READY_HOLD_MS, move || is_scanned.set(true)),
        AutoplayStep::new(SCANNED_HOLD_MS, move || is_scanned.set(false)),
    ];
    let is_enabled = Signal::derive(move || !is_hovered.get());
    let options = AutoplayOptions::new()
        .loop_after(REGROW_HOLD_MS)
        .on_reset(move || is_scanned.set(false))
        .enabled(is_enabled);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let choose = Callback::new(move |phase: String| {
        let is_scanned_now = phase == "scanned";
        is_scanned.set(is_scanned_now);
        let line = status_line_of(is_scanned_now);
        announcement.set(line.to_string());
    });
    let scanned = Signal::derive(move || is_scanned.get());
    let value = Signal::derive(move || phase_of(is_scanned.get()).to_string());
    let message = Signal::derive(move || announcement.get());
    view! {
        <div
            node_ref=autoplay.node_ref
            class="flex w-full max-w-[22rem] flex-col items-center gap-5"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <ScanBadge value=SAMPLE_CODE is_scanned=scanned />
            <Segments value=value segments=phases() on_value_change=choose label="Scan state" />
            <LiveRegion message=message />
        </div>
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
fn use_landed(is_scanned: Signal<bool>, landing_ms: Signal<u64>) -> Signal<bool> {
    let has_landed = RwSignal::new(is_scanned.get_untracked());
    Effect::new(move |_| {
        let scanned = is_scanned.get();
        let landed = has_landed.get();
        if !scanned {
            if landed {
                has_landed.set(false);
            }
            return;
        }
        if landed {
            return;
        }
        let delay = landing_ms.get();
        let timer = start_timeout(move || has_landed.set(true), delay);
        on_cleanup(move || timer.clear());
    });
    Signal::derive(move || {
        let scanned = is_scanned.get();
        let landed = has_landed.get();
        scanned && landed
    })
}

/// What the badge says: ready, or scanned with a check.
#[component]
fn Status(
    is_scanned: Signal<bool>,
    ready_label: &'static str,
    scanned_label: &'static str,
) -> impl IntoView {
    move || {
        if is_scanned.get() {
            return view! {
                <span class=STATUS_ROW>
                    <CheckIcon stroke_width=2.25 />
                    {scanned_label}
                </span>
            }
            .into_any();
        }
        view! {
            <span class=STATUS_ROW>
                <ScanIcon />
                {ready_label}
            </span>
        }
        .into_any()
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
    #[prop(into)]
    value: String,
    /// True once the code was scanned: its cells pour into the badge. Back
    /// to false, they grow back.
    #[prop(into)]
    is_scanned: Signal<bool>,
    /// What the badge says before the scan.
    #[prop(default = READY_LABEL)]
    ready_label: &'static str,
    /// What it says once the cells have landed.
    #[prop(default = SCANNED_LABEL)]
    scanned_label: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_still = use_prefers_reduced_motion();
    let grains = grains_of(&value);
    let landing_ms = Signal::derive(move || landing_delay_of(is_still.get()));
    let is_label_scanned = use_landed(is_scanned, landing_ms);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["@container w-full", &caller_classes])
    };
    let fill_style = move || {
        let is_filled = is_scanned.get();
        let stands_still = is_still.get();
        fill_style_of(is_filled, stands_still)
    };
    let scanned_attribute = move || is_label_scanned.get().to_string();
    let swap_key = Signal::derive(move || status_key_of(is_label_scanned.get()).to_string());
    view! {
        <div class=classes>
            <div style=UNIT_STYLE class="mx-auto flex w-fit flex-col items-center">
                <div style=card_style() class=CARD_CLASS>
                    <div style=code_style() class="relative aspect-square">
                        <ScanCells grains=grains is_fallen=is_scanned is_still=is_still />
                    </div>
                </div>
                <Badge
                    variant=BadgeVariant::Outline
                    attr:data-scanned=scanned_attribute
                    attr:style=badge_style()
                    class=BADGE_CLASS
                >
                    <span
                        aria-hidden="true"
                        style=fill_style
                        class="bg-success/10 absolute inset-0 origin-bottom"
                    ></span>
                    <AnimatedSize
                        r#as=AnimatedSizeAs::Span
                        axis=SizeAxis::Width
                        content_class="relative flex"
                    >
                        <Swap swap_key=swap_key>
                            <Status
                                is_scanned=is_label_scanned
                                ready_label=ready_label
                                scanned_label=scanned_label
                            />
                        </Swap>
                    </AnimatedSize>
                </Badge>
            </div>
        </div>
    }
}
