#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, LoaderCircleIcon};

const STEPPER: &str = "group/stepper inline-flex data-[orientation=horizontal]:w-full data-[orientation=horizontal]:flex-row data-[orientation=vertical]:flex-col";

const ITEM: &str = "group/step flex items-center group-data-[orientation=horizontal]/stepper:flex-row group-data-[orientation=vertical]/stepper:flex-col";

const TRIGGER: &str = "inline-flex items-center gap-3 rounded-full text-left outline-none focus-visible:z-10 focus-visible:ring-[3px] focus-visible:ring-ring/25 disabled:pointer-events-none disabled:opacity-50";

const TRIGGER_PRESS: &str =
    "transition-[scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97]";

const STEP_NUMBER: &str = concat!(
    "transition-[scale,opacity,filter] duration-200 ease-(--ease-out-strong) ",
    "group-data-loading/step:scale-60 group-data-loading/step:opacity-0 group-data-loading/step:blur-[2px] ",
    "group-data-[state=completed]/step:scale-60 group-data-[state=completed]/step:opacity-0 group-data-[state=completed]/step:blur-[2px]",
);

const STEP_CHECK: &str = concat!(
    "transition-[scale,opacity,filter] duration-200 ease-(--ease-out-strong) ",
    "absolute size-3.5 scale-60 opacity-0 blur-[2px] ",
    "group-data-[state=completed]/step:scale-100 group-data-[state=completed]/step:opacity-100 group-data-[state=completed]/step:blur-none",
);

const STEP_LOADER: &str = "absolute size-3.5 animate-spin";

const INDICATOR: &str = concat!(
    "relative flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums ",
    "bg-foreground/[0.06] text-muted-foreground transition-colors duration-200 ",
    "data-[state=active]:bg-primary data-[state=active]:text-primary-foreground ",
    "data-[state=completed]:bg-primary data-[state=completed]:text-primary-foreground",
);

const TITLE: &str = "text-[13px] font-medium";

const DESCRIPTION: &str = "text-muted-foreground text-xs";

const SEPARATOR: &str = concat!(
    "bg-foreground/10 relative m-0.5 rounded-full transition-colors duration-300 ",
    "group-data-[orientation=horizontal]/stepper:h-0.5 group-data-[orientation=horizontal]/stepper:w-full group-data-[orientation=horizontal]/stepper:flex-1 ",
    "group-data-[orientation=vertical]/stepper:h-12 group-data-[orientation=vertical]/stepper:w-0.5",
);

const SEPARATOR_FILL: &str = concat!(
    "after:bg-primary after:absolute after:inset-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-(--ease-out-strong) ",
    "group-data-[state=completed]/step:after:duration-300 ",
    "group-data-[orientation=horizontal]/stepper:after:origin-left group-data-[orientation=horizontal]/stepper:rtl:after:origin-right ",
    "group-data-[orientation=horizontal]/stepper:after:scale-x-0 group-data-[orientation=horizontal]/stepper:group-data-[state=completed]/step:after:scale-x-100 ",
    "group-data-[orientation=vertical]/stepper:after:origin-top ",
    "group-data-[orientation=vertical]/stepper:after:scale-y-0 group-data-[orientation=vertical]/stepper:group-data-[state=completed]/step:after:scale-y-100",
);

/// Which way the steps run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperOrientation {
    /// Side by side, the default.
    #[default]
    Horizontal,
    /// One under the other.
    Vertical,
}

impl StepperOrientation {
    /// The value of `data-orientation`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Where a step stands against the active one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    /// The active step.
    Active,
    /// A step before the active one, or one marked completed.
    Completed,
    /// A step after the active one.
    Inactive,
}

impl StepState {
    /// The value of `data-state`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Inactive => "inactive",
        }
    }
}

fn state_of_step(step: usize, active_step: usize, completed: bool) -> StepState {
    let is_before = step < active_step;
    if completed || is_before {
        return StepState::Completed;
    }
    if step == active_step {
        return StepState::Active;
    }
    StepState::Inactive
}

/// The value of `data-loading`: there while the active step loads.
fn loading_mark(is_loading: bool) -> Option<&'static str> {
    if is_loading {
        return Some("true");
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct StepperState {
    active_step: usize,
    orientation: StepperOrientation,
}

/// The stepper around a part, which `use_stepper` reads.
#[derive(Clone, Copy)]
pub struct StepperContext {
    state: Memo<StepperState>,
    held_step: Signal<usize>,
    is_controlled: CopyValue<bool>,
    on_value_change: CopyValue<Option<EventHandler<usize>>>,
}

impl StepperContext {
    /// The active step. Reading it during a render redraws the caller when
    /// it changes.
    pub fn active_step(&self) -> usize {
        let state = self.state.read();
        state.active_step
    }

    /// Which way the steps run.
    pub fn orientation(&self) -> StepperOrientation {
        let state = self.state.read();
        state.orientation
    }

    /// Makes `step` the active one: the stepper keeps it unless the caller
    /// holds the value, and tells `on_value_change`.
    pub fn set_active_step(&self, step: usize) {
        let is_controlled = *self.is_controlled.peek();
        if !is_controlled {
            let mut held_step = self.held_step;
            held_step.set(step);
        }
        let on_value_change = *self.on_value_change.peek();
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(step);
        }
    }
}

/// The stepper around the caller. Panics outside a `Stepper`.
pub fn use_stepper() -> StepperContext {
    try_use_context::<StepperContext>().expect("use_stepper must be used within a Stepper")
}

/// A step as its parts read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepItem {
    /// The step's number.
    pub step: usize,
    /// Where the step stands against the active one.
    pub state: StepState,
    /// Whether the step's trigger ignores the user.
    pub is_disabled: bool,
    /// Whether the step is active and loading.
    pub is_loading: bool,
}

#[derive(Clone, Copy)]
struct StepItemContext(Memo<StepItem>);

/// The step around the caller, which the caller redraws with. Panics
/// outside a `StepperItem`.
pub fn use_step_item() -> StepItem {
    let context = try_use_context::<StepItemContext>()
        .expect("use_step_item must be used within a StepperItem");
    let item = context.0;
    item()
}

/// Numbered steps, each before or after the active one: onboarding, a
/// checkout. `value` holds the active step for the caller, and
/// `default_value` gives the first one. Other attributes reach the `<div>`
/// through `attributes`.
#[component]
pub fn Stepper(
    /// The active step at first, when the caller does not hold it.
    #[props(default)]
    default_value: usize,
    /// The active step, when the caller holds it.
    value: Option<usize>,
    /// Runs with the step a trigger makes active.
    on_value_change: Option<EventHandler<usize>>,
    #[props(default)] orientation: StepperOrientation,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let held_step = use_signal(|| default_value);
    let state = use_memo(use_reactive(
        (&value, &orientation),
        move |(value, orientation)| {
            let held = held_step();
            let active_step = value.unwrap_or(held);
            StepperState {
                active_step,
                orientation,
            }
        },
    ));
    let is_controlled = value.is_some();
    let context = use_context_provider(|| StepperContext {
        state,
        held_step,
        is_controlled: CopyValue::new(is_controlled),
        on_value_change: CopyValue::new(on_value_change),
    });
    let mut latest_control = context.is_controlled;
    latest_control.set(is_controlled);
    let mut latest_handler = context.on_value_change;
    latest_handler.set(on_value_change);
    let orientation_name = orientation.as_str();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[STEPPER, &caller_classes]);

    rsx! {
        div {
            "data-slot": "stepper",
            "data-orientation": orientation_name,
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// One step. It is completed when it comes before the active step, or
/// when `completed` says so, and `loading` shows a spinner while it is
/// active. Other attributes reach the `<div>` through `attributes`.
#[component]
pub fn StepperItem(
    step: usize,
    #[props(default)] completed: bool,
    #[props(default)] disabled: bool,
    #[props(default)] loading: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let stepper = use_stepper();
    let item = use_memo(use_reactive(
        (&step, &completed, &disabled, &loading),
        move |(step, completed, disabled, loading)| {
            let active_step = stepper.active_step();
            let state = state_of_step(step, active_step, completed);
            let is_active = step == active_step;
            let is_loading = loading && is_active;
            StepItem {
                step,
                state,
                is_disabled: disabled,
                is_loading,
            }
        },
    ));
    use_context_provider(|| StepItemContext(item));
    let current = item();
    let state_name = current.state.as_str();
    let loading_value = loading_mark(current.is_loading);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ITEM, &caller_classes]);

    rsx! {
        div {
            "data-slot": "stepper-item",
            "data-state": state_name,
            "data-loading": loading_value,
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// The button that makes its step the active one. Other attributes reach
/// the `<button>` through `attributes`.
#[component]
pub fn StepperTrigger(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let stepper = use_stepper();
    let item = use_step_item();
    let step = item.step;
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TRIGGER, TRIGGER_PRESS, &caller_classes]);

    rsx! {
        button {
            "data-slot": "stepper-trigger",
            r#type: "button",
            disabled: item.is_disabled,
            onclick: move |_| stepper.set_active_step(step),
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// The disc that shows the step's number, which turns into a check once
/// the step is completed, with a spinner over it while the step loads; or
/// `children` in their place. Other attributes reach the `<span>` through
/// `attributes`.
#[component]
pub fn StepperIndicator(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let item = use_step_item();
    let step = item.step;
    let state_name = item.state.as_str();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[INDICATOR, &caller_classes]);

    rsx! {
        span {
            "data-slot": "stepper-indicator",
            "data-state": state_name,
            class: classes,
            ..attributes,
            if let Some(children) = children {
                {children}
            } else {
                span { class: STEP_NUMBER, "{step}" }
                CheckIcon { stroke_width: 2.5, class: STEP_CHECK }
                if item.is_loading {
                    LoaderCircleIcon { class: STEP_LOADER }
                }
            }
        }
    }
}

/// The step's title, an `<h3>`. Other attributes reach it through
/// `attributes`.
#[component]
pub fn StepperTitle(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_classes]);

    rsx! {
        h3 { "data-slot": "stepper-title", class: classes, ..attributes, {children} }
    }
}

/// A line under the step's title. Other attributes reach the `<p>` through
/// `attributes`.
#[component]
pub fn StepperDescription(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_classes]);

    rsx! {
        p { "data-slot": "stepper-description", class: classes, ..attributes, {children} }
    }
}

/// The line between a step and the next, which fills in the primary colour
/// once the step is completed. Other attributes reach the `<div>` through
/// `attributes`.
#[component]
pub fn StepperSeparator(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SEPARATOR, SEPARATOR_FILL, &caller_classes]);

    rsx! {
        div { "data-slot": "stepper-separator", class: classes, ..attributes }
    }
}
