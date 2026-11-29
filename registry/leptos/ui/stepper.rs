#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon};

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

/// The stepper around a part, which `use_stepper` reads.
#[derive(Clone, Copy)]
pub struct StepperContext {
    /// The active step.
    pub active_step: Signal<usize>,
    /// Which way the steps run.
    pub orientation: Signal<StepperOrientation>,
    held_step: RwSignal<usize>,
    value: MaybeProp<usize>,
    on_value_change: Option<Callback<usize>>,
}

impl StepperContext {
    /// Makes `step` the active one: the stepper keeps it unless the caller
    /// holds the value, and tells `on_value_change`.
    pub fn set_active_step(self, step: usize) {
        let held_by_caller = self.value.get_untracked();
        let is_controlled = held_by_caller.is_some();
        if !is_controlled {
            self.held_step.set(step);
        }
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.run(step);
        }
    }
}

/// The stepper around the caller. Panics outside a `Stepper`.
pub fn use_stepper() -> StepperContext {
    use_context::<StepperContext>().expect("use_stepper must be used within a Stepper")
}

/// The step around a part, which `use_step_item` reads.
#[derive(Clone, Copy)]
pub struct StepItemContext {
    /// The step's number.
    pub step: usize,
    /// Where the step stands against the active one.
    pub state: Signal<StepState>,
    /// Whether the step's trigger ignores the user.
    pub is_disabled: Signal<bool>,
    /// Whether the step is active and loading.
    pub is_loading: Signal<bool>,
}

/// The step around the caller. Panics outside a `StepperItem`.
pub fn use_step_item() -> StepItemContext {
    use_context::<StepItemContext>().expect("use_step_item must be used within a StepperItem")
}

/// Numbered steps, each before or after the active one: onboarding, a
/// checkout. `value` holds the active step for the caller, and
/// `default_value` gives the first one. Other attributes reach the `<div>`
/// through `attr:`.
#[component]
pub fn Stepper(
    #[prop(optional)] default_value: usize,
    #[prop(into, optional)] value: MaybeProp<usize>,
    #[prop(into, optional)] on_value_change: Option<Callback<usize>>,
    #[prop(into, optional)] orientation: Signal<StepperOrientation>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let held_step = RwSignal::new(default_value);
    let active_step = Signal::derive(move || {
        let held = held_step.get();
        let caller_step = value.get();
        caller_step.unwrap_or(held)
    });
    let stepper = StepperContext {
        active_step,
        orientation,
        held_step,
        value,
        on_value_change,
    };
    let orientation_name = move || {
        let current = orientation.get();
        current.as_str()
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[STEPPER, &caller_classes])
    };

    view! {
        <div data-slot="stepper" data-orientation=orientation_name class=classes>
            <Provider value=stepper>{children()}</Provider>
        </div>
    }
}

/// One step. It is completed when it comes before the active step, or
/// when `completed` says so, and `loading` shows a spinner while it is
/// active. Other attributes reach the `<div>` through `attr:`.
#[component]
pub fn StepperItem(
    step: usize,
    #[prop(into, optional)] completed: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] loading: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let stepper = use_stepper();
    let state = Signal::derive(move || {
        let active_step = stepper.active_step.get();
        let is_completed = completed.get();
        state_of_step(step, active_step, is_completed)
    });
    let is_loading = Signal::derive(move || {
        let active_step = stepper.active_step.get();
        let is_active = step == active_step;
        let loads = loading.get();
        loads && is_active
    });
    let item = StepItemContext {
        step,
        state,
        is_disabled: disabled,
        is_loading,
    };
    let state_name = move || {
        let current = state.get();
        current.as_str()
    };
    let loading_value = move || {
        let loads = is_loading.get();
        loading_mark(loads)
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ITEM, &caller_classes])
    };

    view! {
        <div
            data-slot="stepper-item"
            data-state=state_name
            data-loading=loading_value
            class=classes
        >
            <Provider value=item>{children()}</Provider>
        </div>
    }
}

/// The button that makes its step the active one. Other attributes reach
/// the `<button>` through `attr:`.
#[component]
pub fn StepperTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let stepper = use_stepper();
    let item = use_step_item();
    let step = item.step;
    let is_disabled = item.is_disabled;
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TRIGGER, TRIGGER_PRESS, &caller_classes])
    };

    view! {
        <button
            data-slot="stepper-trigger"
            type="button"
            disabled=move || is_disabled.get()
            on:click=move |_| stepper.set_active_step(step)
            class=classes
        >
            {children()}
        </button>
    }
}

/// The step's number, which turns into a check once the step is completed,
/// with a spinner over it while the step loads.
fn step_marks(item: StepItemContext) -> impl IntoView {
    let is_loading = item.is_loading;

    view! {
        <span class=STEP_NUMBER>{item.step}</span>
        <CheckIcon stroke_width=2.5 class=STEP_CHECK />
        <Show when=move || is_loading.get()>
            <LoaderCircleIcon class=STEP_LOADER />
        </Show>
    }
}

/// The disc that shows the step's number or check, or `children` in their
/// place. Other attributes reach the `<span>` through `attr:`.
#[component]
pub fn StepperIndicator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let item = use_step_item();
    let state = item.state;
    let state_name = move || {
        let current = state.get();
        current.as_str()
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[INDICATOR, &caller_classes])
    };
    let content = match children {
        Some(children) => children().into_any(),
        None => step_marks(item).into_any(),
    };

    view! {
        <span data-slot="stepper-indicator" data-state=state_name class=classes>
            {content}
        </span>
    }
}

/// The step's title, an `<h3>`. Other attributes reach it through `attr:`.
#[component]
pub fn StepperTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TITLE, &caller_classes])
    };

    view! {
        <h3 data-slot="stepper-title" class=classes>
            {children()}
        </h3>
    }
}

/// A line under the step's title. Other attributes reach the `<p>` through
/// `attr:`.
#[component]
pub fn StepperDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    };

    view! {
        <p data-slot="stepper-description" class=classes>
            {children()}
        </p>
    }
}

/// The line between a step and the next, which fills in the primary colour
/// once the step is completed. Other attributes reach the `<div>` through
/// `attr:`.
#[component]
pub fn StepperSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SEPARATOR, SEPARATOR_FILL, &caller_classes])
    };

    view! { <div data-slot="stepper-separator" class=classes></div> }
}
