#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusOptions, HtmlElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::LoaderCircleIcon;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{ErrorMatch, FieldError};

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

const SHELL: &str =
    "bg-foreground/[0.035] hairline-ring ring-border w-full max-w-[25rem] min-w-0 rounded-2xl p-1";

const CARD: &str = "bg-card hairline-ring ring-border rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-[color-mix(in_oklab,var(--card),var(--foreground)_3%)]";

const FOOTER: &str = "text-muted-foreground px-6 py-3 text-center text-[13px] text-pretty";

const SUBMIT: &str = "w-full data-working:data-disabled:opacity-100";

const HEAD: &str = "flex flex-col items-center gap-4 text-center";

const DIVIDER: &str = "text-muted-foreground flex items-center gap-3 text-xs before:h-(--hairline) before:flex-1 before:bg-border after:h-(--hairline) after:flex-1 after:bg-border";

const STEP: &str = "[data-auth-step]";

const STEP_TITLE: &str = "h2[tabindex='-1']";

fn focused_step() -> Option<Element> {
    let focused = document().active_element()?;
    focused.closest(STEP).ok()?
}

fn title_to_focus(step_id: &str) -> Option<HtmlElement> {
    let step = document().get_element_by_id(step_id)?;
    let left = focused_step()?;
    let is_same_step = left == step;
    let is_sibling = left.parent_element() == step.parent_element();
    let comes_from_sibling = is_sibling && !is_same_step;
    if !comes_from_sibling {
        return None;
    }
    let title = step.query_selector(STEP_TITLE).ok()??;
    title.dyn_into::<HtmlElement>().ok()
}

fn focus_step_title(step_id: &str) {
    let Some(title) = title_to_focus(step_id) else {
        return;
    };
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = title.focus_with_options(&options);
}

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

fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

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
    ImmediateEffect::new_scoped(move || {
        let is_current = step_key.get() == row_key;
        follow_or_hold(&held_owner, is_current);
    });
    let content_view = content_owner.with(|| content());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    let id = use_id();
    let step_id = id.clone();
    Effect::new(move |_| {
        let step_id = step_id.clone();
        request_animation_frame(move || focus_step_title(&step_id));
    });
    view! {
        <div
            id=id
            data-auth-step=""
            class="flex flex-col gap-6"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {drawn}
        </div>
    }
}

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

#[component]
pub fn AuthCard(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] footer: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let shell = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[SHELL, &extra])
    };
    let footer = footer.map(|footer| view! { <div class=FOOTER>{footer.run()}</div> });
    view! {
        <div data-slot="auth-card" class=shell>
            <div class=CARD>
                <AnimatedSize content_class="relative flex flex-col gap-6">
                    {children()}
                </AnimatedSize>
            </div>
            {footer}
        </div>
    }
}

#[component]
pub fn AuthMark(children: Children) -> impl IntoView {
    view! {
        <span class="keycap-3d text-foreground flex size-11 items-center justify-center rounded-lg [&>svg]:size-5">
            {children()}
        </span>
    }
}

#[component]
pub fn AuthHead(
    #[prop(into, optional)] mark: Option<ViewFn>,
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let head = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[HEAD, &extra])
    };
    let mark = mark.map(|mark| mark.run());
    view! {
        <div class=head>
            {mark}
            <div class="flex flex-col gap-1.5">
                <h2 tabindex="-1" class="text-lg font-semibold text-balance outline-none">
                    {move || title.get()}
                </h2>
                <div class="text-muted-foreground text-[13px] text-pretty">{children()}</div>
            </div>
        </div>
    }
}

#[component]
pub fn AuthDivider(#[prop(into)] label: Signal<String>) -> impl IntoView {
    view! { <div class=DIVIDER>{move || label.get()}</div> }
}

fn kept_error_of(current: Option<String>, last: Option<&String>) -> String {
    if let Some(text) = current {
        return text;
    }
    let Some(kept) = last else {
        return String::new();
    };
    kept.clone()
}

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

fn spinners_of(is_working: bool) -> Vec<&'static str> {
    if is_working {
        return vec!["spinner"];
    }
    Vec::new()
}

fn working_label_of(is_working: bool, label: String, working_label: String) -> String {
    if is_working {
        return working_label;
    }
    label
}

#[component]
fn SpinnerRow(presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <LoaderCircleIcon class="animate-spin" />
        </span>
    }
}

#[component]
fn LabelRow(
    label: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    #[prop(optional)] class: Option<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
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

#[component]
pub fn SubmitButton(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] working_label: Signal<String>,
    #[prop(into)] is_working: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let button_class = Signal::derive(move || {
        let extra = class.get().unwrap_or_default();
        cn(&[SUBMIT, &extra])
    });
    let is_blocked = Signal::derive(move || {
        let is_busy = is_working.get();
        let is_disabled = disabled.get();
        is_busy || is_disabled
    });
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let spinners = Signal::derive(move || spinners_of(is_working.get()));
    let shown_label = Signal::derive(move || {
        let is_busy = is_working.get();
        working_label_of(is_busy, label.get(), working_label.get())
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
            disabled=is_blocked
            focusable_when_disabled=true
            class=button_class
            attr:data-working=move || is_working.get().then_some("true")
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

pub fn use_countdown() -> RwSignal<u32> {
    let seconds = RwSignal::new(0_u32);
    Effect::new(move |_| {
        let current = seconds.get();
        if current == 0 {
            return;
        }
        let tick = move || seconds.set(current - 1);
        let timer = start_timeout(tick, 1000);
        on_cleanup(move || timer.clear());
    });
    seconds
}

pub fn clock_of(total_seconds: u32) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}
