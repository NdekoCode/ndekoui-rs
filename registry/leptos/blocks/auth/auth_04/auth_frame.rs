use leptos::html::Div;
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::motion::{
    Length, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::field::{ErrorMatch, FieldError};

use super::data::PRODUCT_NAME;

const STEP_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const STEP_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const STEP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const STEP_SHOWN: Target = Target {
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
    animate: STEP_SHOWN,
    exit: STEP_HIDDEN,
    transition: STEP_IN,
    delay: 0.0,
    exit_transition: STEP_OUT,
    exit_delay: 0.0,
};

const PROBLEM_VARIANTS: PresenceMotion = PresenceMotion {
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

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @md:p-7";

fn step_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    STEP_VARIANTS
}

fn problem_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PROBLEM_VARIANTS
}

/// The product mark: two waves on a rounded tile.
#[component]
fn ProductMark() -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" aria-hidden="true" class="size-6 shrink-0">
            <rect width="24" height="24" rx="6" class="fill-primary" />
            <path
                d="M5 10q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0"
                fill="none"
                stroke-opacity="0.7"
                stroke-width="1.8"
                stroke-linecap="round"
                class="stroke-primary-foreground"
            />
            <path
                d="M5 15.5q1.75-2.6 3.5 0t3.5 0 3.5 0 3.5 0"
                fill="none"
                stroke-width="1.8"
                stroke-linecap="round"
                class="stroke-primary-foreground"
            />
        </svg>
    }
}

/// A focused page that follows its own width: the window colour, the product mark, one card in
/// the middle. `aside` sits at the end of the top bar; `announcer` is the live region of the
/// page, outside the card that resizes.
#[component]
pub fn AuthFrame(
    node_ref: NodeRef<Div>,
    #[prop(into)] aside: ViewFn,
    footer: &'static str,
    #[prop(into)] announcer: ViewFn,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            node_ref=node_ref
            class="bg-sidebar text-foreground @container flex min-h-dvh w-full flex-col"
        >
            <header class="flex h-14 shrink-0 items-center gap-2 px-4 @xl:px-6">
                <ProductMark />
                <span class="text-sm font-semibold">{PRODUCT_NAME}</span>
                <span class="ms-auto flex items-center">{aside.run()}</span>
            </header>
            <main class="flex flex-1 flex-col items-center px-4 pt-4 pb-16 @xl:justify-center @xl:pt-0">
                <div class="flex w-full max-w-[25rem] flex-col gap-4">
                    <div class=CARD>
                        <AnimatedSize content_class="relative">{children()}</AnimatedSize>
                    </div>
                    <p class="text-muted-foreground px-2 text-center text-xs text-balance">
                        {footer}
                    </p>
                </div>
            </main>
            {announcer.run()}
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

/// The title takes the focus when a person moves to its step, so a screen reader says where they
/// are. The demonstration never moves the focus there.
#[component]
pub fn CardHead(
    #[prop(into)] mark: ViewFn,
    #[prop(into)] title: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            {mark.run()}
            <div class="flex flex-col gap-1.5">
                <h1
                    data-step-heading="true"
                    tabindex="-1"
                    class="text-xl font-semibold text-balance outline-none"
                >
                    {title}
                </h1>
                <div class="text-muted-foreground text-[13px] text-pretty">{children()}</div>
            </div>
        </div>
    }
}

/// The problem shown, or the last one while it folds away.
fn kept_problem_of(current: Option<String>, last: Option<&String>) -> String {
    if let Some(text) = current {
        return text;
    }
    let Some(kept) = last else {
        return String::new();
    };
    kept.clone()
}

/// Rendered inside a `Field`, so the control points to it. It grows in and folds away.
#[component]
pub fn FieldProblem(#[prop(into)] problem: Signal<Option<String>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || problem_variants_of(should_reduce_motion.get()));
    let has_problem = Signal::derive(move || problem.with(Option::is_some));
    let presence = use_presence(has_problem, motion);
    let shown_problem = Memo::new(move |last: Option<&String>| {
        let current = problem.get();
        kept_problem_of(current, last)
    });
    view! {
        <Show when=move || presence.is_mounted()>
            <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
                <FieldError matching=ErrorMatch::Always class="pt-1.5">
                    {move || shown_problem.get()}
                </FieldError>
            </div>
        </Show>
    }
}
