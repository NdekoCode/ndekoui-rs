use leptos::prelude::*;
use ndekoui_leptos::cn;

/// The way the content runs.
#[allow(dead_code, reason = "an app runs its content one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeDirection {
    #[default]
    Horizontal,
    Vertical,
}

impl MarqueeDirection {
    fn track_class(self) -> &'static str {
        match self {
            Self::Horizontal => "w-max motion-safe:animate-marquee motion-reduce:w-full",
            Self::Vertical => "h-max flex-col motion-safe:animate-marquee-y",
        }
    }

    fn copy_class(self) -> &'static str {
        match self {
            Self::Horizontal => "items-center pr-(--marquee-gap)",
            Self::Vertical => "flex-col pb-(--marquee-gap)",
        }
    }

    fn first_copy_reduced_class(self) -> &'static str {
        match self {
            Self::Horizontal => {
                "motion-reduce:w-full motion-reduce:flex-wrap motion-reduce:justify-center motion-reduce:pr-0"
            }
            Self::Vertical => "",
        }
    }

    fn fade_class(self) -> &'static str {
        match self {
            Self::Horizontal => "mask-x-from-85% motion-reduce:mask-none",
            Self::Vertical => "mask-y-from-85%",
        }
    }

    fn root_class(self) -> &'static str {
        match self {
            Self::Horizontal => "",
            Self::Vertical => "flex-col",
        }
    }
}

const PAUSE_CLASS: &str = "group-hover/marquee:[animation-play-state:paused] group-focus-within/marquee:[animation-play-state:paused]";

const REVERSE_CLASS: &str = "[animation-direction:reverse]!";

/// `class` when it applies, and nothing otherwise.
fn class_when(applies: bool, class: &'static str) -> &'static str {
    if applies {
        return class;
    }
    ""
}

fn style_of(gap: f64, duration: Option<f64>) -> String {
    let gap_style = format!("--marquee-gap:{gap}px");
    let Some(seconds) = duration else {
        return gap_style;
    };
    format!("{gap_style};--marquee-duration:{seconds}s")
}

/// The class of one copy. Under reduced motion only the first one shows.
fn copy_class_of(direction: MarqueeDirection, is_repeated: bool) -> String {
    let mut reduced_class = direction.first_copy_reduced_class();
    if is_repeated {
        reduced_class = "motion-reduce:hidden";
    }
    cn(&[
        "flex shrink-0 gap-(--marquee-gap)",
        direction.copy_class(),
        reduced_class,
    ])
}

/// Content that runs past without end. Only the first copy reaches screen
/// readers and the keyboard. Under reduced motion it stays still, and a
/// horizontal one wraps onto several lines.
#[component]
pub fn Marquee(
    children: ChildrenFn,
    #[prop(optional)] direction: MarqueeDirection,
    /// Runs the content the other way.
    #[prop(optional)]
    reverse: bool,
    /// Stops while the pointer or the focus is on it.
    #[prop(default = true)]
    pause_on_hover: bool,
    /// The space between two items, in pixels.
    #[prop(default = 16.0)]
    gap: f64,
    /// How long one loop takes, in seconds: 40 for a row and 60 for a
    /// column when it is not given.
    #[prop(optional)]
    duration: Option<f64>,
    /// How many copies of the content cover one half of the track.
    #[prop(default = 2)]
    repeat: usize,
    /// Fades the content out at both ends.
    #[prop(default = true)]
    fade: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let copy_count = repeat * 2;
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        let fade_class = class_when(fade, direction.fade_class());
        cn(&[
            "group/marquee flex overflow-hidden",
            direction.root_class(),
            fade_class,
            &caller_class,
        ])
    };
    let track_class = cn(&[
        "flex",
        direction.track_class(),
        class_when(reverse, REVERSE_CLASS),
        class_when(pause_on_hover, PAUSE_CLASS),
    ]);

    view! {
        <div style=style_of(gap, duration) class=root_class>
            <div class=track_class>
                {(0..copy_count)
                    .map(|index| {
                        let is_repeated = index > 0;
                        let aria_hidden = is_repeated.then_some("true");
                        view! {
                            <div
                                aria-hidden=aria_hidden
                                inert=is_repeated
                                class=copy_class_of(direction, is_repeated)
                            >
                                {children()}
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
