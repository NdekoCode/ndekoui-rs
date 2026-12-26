#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::StarIcon;

const ROOT: &str = "relative inline-flex w-fit shrink-0 items-center rounded-md outline-none";

const INTERACTIVE: &str = "focus-visible:ring-ring/25 cursor-pointer touch-manipulation select-none focus-visible:ring-[3px]";

const DISABLED: &str = "pointer-events-none opacity-50";

const STAR: &str = "relative inline-flex shrink-0 px-0.5 transition-[scale] duration-150 ease-(--ease-out-strong) motion-reduce:transition-none";

const STAR_RAISED: &str = "scale-110 motion-reduce:scale-100";

const STAR_BASE: &str = "text-foreground/15 size-full";

const STAR_FILL: &str = "text-warning absolute inset-0 px-0.5";

const HIT_FULL: &str = "absolute inset-0";

const HIT_LEFT: &str = "absolute inset-y-0 left-0 w-1/2";

const HIT_RIGHT: &str = "absolute inset-y-0 right-0 w-1/2";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RatingStep {
    #[default]
    Full,
    Half,
}

impl RatingStep {
    fn amount(self) -> f64 {
        match self {
            Self::Full => 1.0,
            Self::Half => 0.5,
        }
    }

    fn hits(self) -> &'static [(f64, &'static str)] {
        match self {
            Self::Full => &[(1.0, HIT_FULL)],
            Self::Half => &[(0.5, HIT_LEFT), (1.0, HIT_RIGHT)],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RatingSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl RatingSize {
    fn class(self) -> &'static str {
        match self {
            Self::Sm => "h-4 w-5",
            Self::Default => "h-5 w-6",
            Self::Lg => "h-8 w-9",
        }
    }
}

fn plain_number_of(value: f64) -> String {
    let tenths = (value * 10.0).round() / 10.0;
    format!("{tenths}")
}

pub fn rating_text_of(value: f64, max: u32) -> String {
    if value <= 0.0 {
        return "Not rated".to_string();
    }
    let shown = plain_number_of(value);
    format!("{shown} out of {max}")
}

fn clip_of(shown: f64, position: u32) -> String {
    let filled = shown - f64::from(position);
    let share = filled.clamp(0.0, 1.0);
    let hidden = (1.0 - share) * 100.0;
    format!("clip-path:inset(0 {hidden}% 0 0)")
}

fn next_rating_of(key: &str, value: f64, step: f64, max: u32) -> Option<f64> {
    let highest = f64::from(max);
    let next = match key {
        "ArrowRight" | "ArrowUp" => value + step,
        "ArrowLeft" | "ArrowDown" => value - step,
        "Home" => 0.0,
        "End" => highest,
        _ => key.parse::<u32>().ok().map(f64::from)?,
    };
    Some(next.clamp(0.0, highest))
}

fn chosen_of(current: f64, picked: f64) -> f64 {
    if current == picked {
        return 0.0;
    }
    picked
}

fn tone_of(is_disabled: bool) -> &'static str {
    if is_disabled {
        return DISABLED;
    }
    ""
}

fn raised_of(preview: Option<f64>, position: u32) -> &'static str {
    let Some(preview) = preview else {
        return "";
    };
    let is_under_pointer = preview.ceil() == f64::from(position + 1);
    if is_under_pointer {
        return STAR_RAISED;
    }
    ""
}

#[component]
fn Star(
    position: u32,
    #[prop(into)] shown: Signal<f64>,
    size: RatingSize,
    #[prop(into, optional)] raised: Signal<&'static str>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || cn(&[STAR, size.class(), raised.get()]);
    let hits = children.map(|children| children());
    view! {
        <span aria-hidden="true" class=classes>
            <StarIcon fill="currentColor" class=STAR_BASE />
            <span class=STAR_FILL style=move || clip_of(shown.get(), position)>
                <StarIcon fill="currentColor" class="size-full" />
            </span>
            {hits}
        </span>
    }
}

#[component]
pub fn Rating(
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] value: MaybeProp<f64>,
    #[prop(optional)] default_value: f64,
    #[prop(optional, default = 5)] max: u32,
    #[prop(optional)] step: RatingStep,
    #[prop(optional)] size: RatingSize,
    #[prop(optional)] read_only: bool,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_value_change: Option<Callback<f64>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let own_value = RwSignal::new(default_value);
    let preview = RwSignal::new(None::<f64>);
    let current = Signal::derive(move || {
        let held = value.get();
        held.unwrap_or_else(|| own_value.get())
    });
    let text = move || rating_text_of(current.get(), max);
    if read_only {
        let classes = move || {
            let caller_classes = class.get().unwrap_or_default();
            cn(&[ROOT, &caller_classes])
        };
        let stars = (0..max).map(|position| {
            view! { <Star position=position shown=current size=size /> }
        });
        let spoken = move || format!("{}: {}", label.get(), text());
        return view! {
            <span role="img" aria-label=spoken class=classes>
                {stars.collect_view()}
            </span>
        }
        .into_any();
    }
    let commit = Callback::new(move |next: f64| {
        own_value.set(next);
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let at = current.get_untracked();
        let Some(next) = next_rating_of(&key, at, step.amount(), max) else {
            return;
        };
        event.prevent_default();
        commit.run(next);
    };
    let tab_index = move || match disabled.get() {
        true => "-1",
        false => "0",
    };
    let shown = Signal::derive(move || {
        let previewed = preview.get();
        previewed.unwrap_or_else(|| current.get())
    });
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[ROOT, INTERACTIVE, tone_of(disabled.get()), &caller_classes])
    };
    let stars = (0..max).map(move |position| {
        let raised = Signal::derive(move || raised_of(preview.get(), position));
        let hits = step.hits().iter().copied().map(move |(share, hit)| {
            let picked = f64::from(position) + share;
            let choose = move |_: ev::MouseEvent| {
                preview.set(None);
                let at = current.get_untracked();
                commit.run(chosen_of(at, picked));
            };
            view! {
                <span
                    class=hit
                    on:pointerenter=move |_| preview.set(Some(picked))
                    on:click=choose
                ></span>
            }
        });
        view! {
            <Star position=position shown=shown size=size raised=raised>
                {hits.collect_view()}
            </Star>
        }
    });
    view! {
        <span
            role="slider"
            tabindex=tab_index
            aria-label=move || label.get()
            aria-valuemin="0"
            aria-valuemax=max.to_string()
            aria-valuenow=move || current.get().to_string()
            aria-valuetext=text
            aria-disabled=move || disabled.get().to_string()
            class=classes
            on:keydown=press_key
            on:pointerleave=move |_| preview.set(None)
        >
            {stars.collect_view()}
        </span>
    }
    .into_any()
}
