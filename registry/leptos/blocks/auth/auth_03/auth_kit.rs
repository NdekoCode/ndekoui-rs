use leptos::attr::custom::custom_attribute;
use leptos::html::H1;
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::LoaderCircleIcon;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{ErrorMatch, FieldError};

const PRODUCT_NAME: &str = "Tidewell";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const STEP_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const STEP_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const STEP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FOLDED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const UNFOLDED: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const STEP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: STEP_HIDDEN,
    animate: SHOWN,
    exit: STEP_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const ERROR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FOLDED,
    animate: UNFOLDED,
    exit: FOLDED,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-7";

fn step_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    STEP_VARIANTS
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn error_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ERROR_VARIANTS
}

#[component]
fn BrandMark() -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" aria-hidden="true" class="size-6 shrink-0">
            <rect width="24" height="24" rx="6" class="fill-primary" />
            <path
                d="M5 10q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0"
                fill="none"
                stroke="white"
                stroke-opacity="0.7"
                stroke-width="1.8"
                stroke-linecap="round"
            />
            <path
                d="M5 15.5q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0"
                fill="none"
                stroke="white"
                stroke-width="1.8"
                stroke-linecap="round"
            />
        </svg>
    }
}

/// A focused page: the window colour, the mark and its name, one card in
/// the middle.
#[component]
pub fn AuthFrame(footer: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col">
            <header class="flex h-14 shrink-0 items-center gap-2 px-4 sm:px-6">
                <BrandMark />
                <span class="text-sm font-semibold">{PRODUCT_NAME}</span>
            </header>
            <main class="flex flex-1 flex-col items-center px-4 pt-4 pb-16 sm:justify-center sm:pt-0">
                <div class="flex w-full max-w-[25rem] flex-col gap-4">
                    <div class=CARD>
                        <AnimatedSize content_class="relative">{children()}</AnimatedSize>
                    </div>
                    <p class="text-muted-foreground px-2 text-center text-xs text-balance">
                        {footer}
                    </p>
                </div>
            </main>
        </div>
    }
}

/// Lets a step follow its signals while it is the current one, and holds it
/// still once the next step takes its place.
fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

/// One step, entering, at rest or leaving.
#[component]
fn StepRow(
    row_key: &'static str,
    step_key: Signal<&'static str>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    content: ChildrenFn,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content_owner = Owner::new();
    let held_owner = content_owner.clone();
    // Runs as soon as the step changes, before the content's own effects,
    // so the leaving step never draws the next step's state.
    ImmediateEffect::new_scoped(move || {
        let is_current = step_key.get() == row_key;
        follow_or_hold(&held_owner, is_current);
    });
    let content_view = content_owner.with(|| content());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <div class="flex flex-col gap-6" style=move || presence.style() node_ref=presence.node()>
            {drawn}
        </div>
    }
}

/// The card resizes around it while one step gives way to the next.
#[component]
pub fn StepSwap(
    #[prop(into)] step_key: Signal<&'static str>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || step_variants_of(should_reduce_motion.get()));
    let list = use_swap(step_key, |key: &&'static str| *key);
    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            <StepRow
                row_key=row.key
                step_key=step_key
                presence=row.presence
                motion=motion
                content=children.clone()
            />
        </For>
    }
}

/// The step's mark: its icon on a raised tile.
#[component]
pub fn MarkTile(children: Children) -> impl IntoView {
    view! {
        <span class="keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg">
            {children()}
        </span>
    }
}

/// The step's mark, title and lead. With `auto_focus_title` the title takes
/// the focus when the step opens, so screen readers hear where they are.
#[component]
pub fn CardHead(
    #[prop(into)] mark: ViewFn,
    title: &'static str,
    #[prop(optional)] auto_focus_title: bool,
    children: Children,
) -> impl IntoView {
    let title_ref = NodeRef::<H1>::new();
    Effect::new(move |_| {
        if !auto_focus_title {
            return;
        }
        let Some(heading) = title_ref.get() else {
            return;
        };
        let _ = heading.focus();
    });
    view! {
        <div class="flex flex-col gap-4">
            {mark.run()}
            <div class="flex flex-col gap-1.5">
                <h1
                    node_ref=title_ref
                    tabindex="-1"
                    class="text-xl font-semibold text-balance outline-none"
                >
                    {title}
                </h1>
                <p class="text-muted-foreground text-[13px] text-pretty">{children()}</p>
            </div>
        </div>
    }
}

/// The error shown, or the last one while it folds away.
fn kept_error_of(current: Option<String>, last: Option<&String>) -> String {
    if let Some(text) = current {
        return text;
    }
    let Some(kept) = last else {
        return String::new();
    };
    kept.clone()
}

/// Rendered inside a `Field`, so the error is tied to its control. It grows
/// in and folds away.
#[component]
pub fn ErrorPresence(#[prop(into)] error: Signal<Option<String>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || error_variants_of(should_reduce_motion.get()));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let presence = use_presence(has_error, motion);
    let shown_error = Memo::new(move |last: Option<&String>| {
        let current = error.get();
        kept_error_of(current, last)
    });
    view! {
        <Show when=move || presence.is_mounted()>
            <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
                <FieldError matching=ErrorMatch::Always class="pt-1.5">
                    {move || shown_error.get()}
                </FieldError>
            </div>
        </Show>
    }
}

/// The working spinner, as a list of none or one.
fn spinners_of(is_working: bool) -> Vec<&'static str> {
    if is_working {
        return vec!["spinner"];
    }
    Vec::new()
}

fn working_label_of(is_working: bool, label: &'static str, working_label: &'static str) -> String {
    if is_working {
        return working_label.to_string();
    }
    label.to_string()
}

/// The spinner, entering and leaving its place.
#[component]
fn SpinnerRow(presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <LoaderCircleIcon class="animate-spin" />
        </span>
    }
}

/// One label, entering and leaving its place.
#[component]
fn LabelRow(
    label: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    #[prop(optional)] class: Option<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    // A plain attribute: `class=` writes an empty one for a label without a class.
    view! {
        <span
            {..custom_attribute("class", class)}
            style=move || presence.style()
            node_ref=presence.node()
        >
            {label}
        </span>
    }
}

/// Becomes its working state in place: a spinner joins the label and the
/// pill resizes to it.
#[component]
pub fn SubmitButton(
    label: &'static str,
    working_label: &'static str,
    #[prop(into)] is_working: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let spinners = Signal::derive(move || spinners_of(is_working.get()));
    let shown_label = Signal::derive(move || {
        let is_busy = is_working.get();
        working_label_of(is_busy, label, working_label)
    });
    let spinner_rows = use_presence_list(
        spinners,
        |spinner: &&'static str| *spinner,
        PresenceMode::PopLayout,
    );
    let label_rows = use_swap(shown_label, String::clone);
    view! {
        <Button
            r#type="submit"
            size=ButtonSize::Lg
            disabled=is_working
            focusable_when_disabled=true
            class="w-full data-disabled:opacity-100 sm:w-auto"
        >
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="relative flex items-center gap-2"
            >
                <For each=move || spinner_rows.rows() key=|row| row.key let:row>
                    <SpinnerRow presence=row.presence motion=variants />
                </For>
                <For each=move || label_rows.rows() key=|row| row.key.clone() let:row>
                    <LabelRow label=row.item presence=row.presence motion=variants />
                </For>
            </AnimatedSize>
        </Button>
    }
}

/// A label that swaps in place as its text changes, the box resizing to it.
#[component]
pub fn SwapLabel(#[prop(into)] text: Signal<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let rows = use_swap(text, String::clone);
    view! {
        <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width content_class="relative flex">
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <LabelRow
                    label=row.item
                    presence=row.presence
                    motion=variants
                    class="tabular-nums"
                />
            </For>
        </AnimatedSize>
    }
}

/// Counts down once a second while it is above zero. Setting the seconds
/// starts it again.
pub fn use_countdown() -> RwSignal<u32> {
    let seconds = RwSignal::new(0_u32);
    Effect::new(move |_| {
        let current = seconds.get();
        if current == 0 {
            return;
        }
        let tick = move || seconds.update(|left| *left -= 1);
        let timer = start_timeout(tick, 1000);
        on_cleanup(move || timer.clear());
    });
    seconds
}

/// The seconds as a clock, as `0:30`.
pub fn clock_of(total_seconds: u32) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}
