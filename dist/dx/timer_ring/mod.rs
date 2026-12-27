use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::number_text;

const VIEW_BOX: &str = "0 0 36 36";

const CENTRE: f64 = 18.0;

const RING: &str = "pointer-events-none shrink-0 -rotate-90";

const ARC: &str = "stroke-current transition-[stroke-dashoffset] ease-linear [stroke-dashoffset:var(--ring-gap)] starting:[stroke-dashoffset:var(--ring-gap-from,var(--ring-gap))]";

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimerRingSize {
    #[default]
    Inline,
    Around,
}

impl TimerRingSize {
    fn class(self) -> &'static str {
        match self {
            Self::Inline => "size-3.5",
            Self::Around => "absolute inset-0 size-full",
        }
    }

    fn stroke_width(self) -> f64 {
        match self {
            Self::Inline => 5.0,
            Self::Around => 2.5,
        }
    }
}

fn gap_of(share: f64) -> String {
    let bounded = share.clamp(0.0, 1.0);
    let gap = 1.0 - bounded;
    number_text(gap)
}

fn arc_style_of(share: f64, seconds: f64, from: Option<f64>) -> String {
    let gap = gap_of(share);
    let style = format!("--ring-gap:{gap};transition-duration:{seconds}s");
    let Some(from) = from else {
        return style;
    };
    let gap_from = gap_of(from);
    format!("{style};--ring-gap-from:{gap_from}")
}

#[component]
pub fn TimerRing(
    share: f64,
    from: Option<f64>,
    #[props(default)] seconds: f64,
    #[props(default)] size: TimerRingSize,
    #[props(into)] arc_id: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let stroke_width = size.stroke_width();
    let radius = CENTRE - stroke_width / 2.0;
    let caller_class = class.unwrap_or_default();
    let ring_class = cn(&[RING, size.class(), &caller_class]);
    let arc_style = arc_style_of(share, seconds, from);

    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": VIEW_BOX,
            "fill": "none",
            "stroke-width": "{stroke_width}",
            class: ring_class,
            circle {
                "cx": "{CENTRE}",
                "cy": "{CENTRE}",
                "r": "{radius}",
                class: "stroke-current opacity-20",
            }
            circle {
                id: arc_id,
                "cx": "{CENTRE}",
                "cy": "{CENTRE}",
                "r": "{radius}",
                "pathLength": "1",
                "stroke-dasharray": "1",
                style: arc_style,
                class: ARC,
            }
        }
    }
}
