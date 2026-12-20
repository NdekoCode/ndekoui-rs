pub mod data;
pub mod server_stack;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ArrowRightIcon, ArrowUpRightIcon, CheckIcon, CopyIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{ERROR_ID, INCIDENT, SITE};
use self::server_stack::ServerStack;
use self::session::{
    LOOP_AFTER_MS, LoadStatus, RETRY_MS, ServerAction, ServerState, initial, reducer, resting,
    script,
};

const COPIED_FOR_MS: u64 = 1600;

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const LEAD: &str = "text-muted-foreground text-sm text-pretty";

const STATUS_LINK: &str = "text-primary-ink inline-flex shrink-0 items-center gap-1 rounded-sm text-xs font-medium underline-offset-4 hover:underline";

const SUPPORT_LINK: &str =
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline";

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-1 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// `NUDGE`: motion's `x` keyframes, played once over 0.32 seconds.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"ease-in-out"},{"transform":"translateX(-4px)","easing":"ease-in-out"},{"transform":"translateX(4px)","easing":"ease-in-out"},{"transform":"translateX(-2px)","easing":"ease-in-out"},{"transform":"translateX(0px)"}]"#;

const NUDGE_TIMING: &str = r#"{"duration":320}"#;

/// The buttons of the page, each in its own place of the row.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Action {
    Retry,
    Dashboard,
    Continue,
}

const fn retry_state_of(status: LoadStatus) -> MorphState {
    match status {
        LoadStatus::Error => MorphState::Idle,
        LoadStatus::Retrying => MorphState::Busy,
        LoadStatus::Recovered => MorphState::Done,
    }
}

fn retry_labels() -> MorphLabels {
    MorphLabels::new("Try again", "Retrying", "Loaded")
}

fn title_of(state: &ServerState) -> &'static str {
    if state.status == LoadStatus::Recovered {
        return "Back on track";
    }
    if state.failures > 0 {
        return "Still not working";
    }
    "Something went wrong"
}

fn lead_of(state: &ServerState) -> &'static str {
    if state.status == LoadStatus::Recovered {
        return "The page loaded this time. Nothing you entered was lost.";
    }
    if state.failures > 0 {
        return "We tried again and got the same error. Our team has the details, and the ID below helps support find them.";
    }
    "Your invoices are safe. We could not load this page, and our team has been told."
}

fn code_line_of(state: &ServerState) -> String {
    if state.status == LoadStatus::Recovered {
        return "Loaded".to_string();
    }
    let tries = state.attempts + 1;
    if tries == 1 {
        return "Error 500".to_string();
    }
    format!("Error 500 · tried {tries} times")
}

/// `@starting-style` also plays when the page loads, so the lead fades in only once it replaced another.
fn lead_entrance_of(has_changed: bool) -> &'static str {
    if has_changed {
        return "transition-opacity duration-200 starting:opacity-0";
    }
    ""
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy the error ID"
}

fn actions_of(is_recovered: bool) -> Vec<Action> {
    if is_recovered {
        return vec![Action::Continue];
    }
    vec![Action::Retry, Action::Dashboard]
}

/// Whether the value has changed once since the first render.
fn use_has_changed(value: Memo<&'static str>) -> Memo<bool> {
    let first_value = value.get_untracked();
    Memo::new(move |had_changed: Option<&bool>| {
        let is_other = value.get() != first_value;
        let had = had_changed.copied().unwrap_or_default();
        had || is_other
    })
}

/// `element.animate(keyframes, options)`, both written as JSON.
fn animate(element: &Element, keyframes: &str, options: &str) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(element, &keyframes, &options);
}

/// The row of the button a person pressed shakes its head once when a retry fails.
fn use_nudge_on_failure(failures: Memo<i32>) -> NodeRef<Div> {
    let row = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let seen_failures = StoredValue::new(failures.get_untracked());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let count = failures.get();
        let is_still = should_reduce_motion.get();
        let seen = seen_failures.get_value();
        seen_failures.set_value(count);
        let is_new_failure = count > seen;
        if !is_new_failure || is_still {
            return;
        }
        let Some(element) = row.get_untracked() else {
            return;
        };
        animate(&element, NUDGE_KEYFRAMES, NUDGE_TIMING);
    });
    row
}

/// Whether the element `selector` finds in the block holds the focus.
fn has_focus_in(root: NodeRef<Div>, selector: &str) -> bool {
    let Some(root) = root.get_untracked() else {
        return false;
    };
    let found = root.query_selector(selector).ok().flatten();
    let Some(found) = found else {
        return false;
    };
    let active = document().active_element();
    active == Some(found)
}

/// Puts the focus on the element `selector` finds in the block.
fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let found = root.query_selector(selector).ok().flatten();
    let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}

#[component]
fn CopyIdButton(
    #[prop(into)] is_copied: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] on_copy: Callback<()>,
) -> impl IntoView {
    let glyph_key = Signal::derive(move || is_copied.get().to_string());
    let label = move || copy_label_of(is_copied.get());
    let class = Signal::derive(move || {
        let pressed_look = pressed_quiet_of(is_pressed.get());
        cn(&["text-muted-foreground", pressed_look])
    });
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=label
            on_click=move |_| on_copy.run(())
            class=class
        >
            <Swap swap_key=glyph_key>
                <Show when=move || is_copied.get()>
                    <CheckIcon class="size-3.5" />
                </Show>
                <Show when=move || !is_copied.get()>
                    <CopyIcon class="size-3.5" />
                </Show>
            </Swap>
        </Button>
    }
}

fn action_view_of(
    action: Action,
    status: Signal<LoadStatus>,
    is_retry_pressed: Signal<bool>,
    on_retry: Callback<()>,
) -> AnyView {
    match action {
        Action::Retry => {
            let retry_state = Signal::derive(move || retry_state_of(status.get()));
            let retry_class =
                Signal::derive(move || pressed_solid_of(is_retry_pressed.get()).to_string());
            view! {
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Lg
                    attr:data-retry="true"
                    state=retry_state
                    labels=retry_labels()
                    on_click=move |_| on_retry.run(())
                    class=retry_class
                />
            }
            .into_any()
        }
        Action::Dashboard => view! {
            <Button size=ButtonSize::Lg variant=ButtonVariant::Outline href=SITE.home_href>
                "Go to dashboard"
            </Button>
        }
        .into_any(),
        Action::Continue => view! {
            <Button size=ButtonSize::Lg href=SITE.continue_href attr:data-continue="true">
                "Continue to invoices"
                <ArrowRightIcon />
            </Button>
        }
        .into_any(),
    }
}

/// One button of the row, rising in and out of its place.
#[component]
fn ActionSlot(
    action: Action,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    status: Signal<LoadStatus>,
    is_retry_pressed: Signal<bool>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content = action_view_of(action, status, is_retry_pressed, on_retry);
    view! {
        <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
            {content}
        </span>
    }
}

/// A 500 with Try again, the status of the service and an error ID that copies with a check:
/// Try again morphs into Retrying while the lights of the failing server run, falls back with a
/// nudge the first time and turns them green on the second.
#[component]
pub fn ErrorPages02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let pressed = session.pressed;
    let act = session.act;
    let root = session.node_ref;
    let should_reduce_motion = use_prefers_reduced_motion();
    let status = Memo::new(move |_| state.with(|state| state.status));
    let attempts = Memo::new(move |_| state.with(|state| state.attempts));
    let failures = Memo::new(move |_| state.with(|state| state.failures));
    let is_copied = Memo::new(move |_| state.with(|state| state.is_copied));
    let actions_row = use_nudge_on_failure(failures);
    let title = Memo::new(move |_| state.with(title_of));
    let lead = Memo::new(move |_| state.with(lead_of));
    let has_title_changed = use_has_changed(title);
    let is_recovered = Memo::new(move |_| status.get() == LoadStatus::Recovered);
    let is_retrying = Memo::new(move |_| status.get() == LoadStatus::Retrying);
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let presence = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    use_kept_height(root);
    // The server answers a retry on its own, whoever pressed. When the page comes back, the
    // button that held the focus leaves, so the focus goes to Continue.
    Effect::new(move |_| {
        if !is_retrying.get() {
            return;
        }
        let attempt = attempts.get();
        let answer = move || {
            let had_focus = has_focus_in(root, "[data-retry]");
            act.run(ServerAction::Answered { attempt });
            if !had_focus {
                return;
            }
            request_animation_frame(move || focus_in(root, "[data-continue]"));
        };
        let timer = start_timeout(answer, RETRY_MS);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        if !is_copied.get() {
            return;
        }
        let timer = start_timeout(move || act.run(ServerAction::CopyReset), COPIED_FOR_MS);
        on_cleanup(move || timer.clear());
    });
    let copy_id = Callback::new(move |()| {
        spawn_local(async move {
            let has_written = write_text(ERROR_ID).await;
            if !has_written {
                return;
            }
            act.run(ServerAction::Copied);
        });
    });
    let on_retry = Callback::new(move |()| act.run(ServerAction::Retried));
    let status_signal = Signal::from(status);
    let is_retry_pressed = Signal::derive(move || pressed.get() == Some("retry"));
    let is_copy_pressed = Signal::derive(move || pressed.get() == Some("copy"));
    let actions = Signal::derive(move || actions_of(is_recovered.get()));
    let slots = use_presence_list(actions, |action: &Action| *action, PresenceMode::PopLayout);
    let code_line = move || state.with(code_line_of);
    let title_text = Signal::derive(move || title.get().to_string());
    let lead_line = move || {
        let entrance = lead_entrance_of(has_title_changed.get());
        let classes = cn(&[LEAD, entrance]);
        let text = lead.get();
        view! { <p class=classes>{text}</p> }
    };
    let is_folded_open = Signal::derive(move || !is_recovered.get());
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let status_class = cn(&[STATUS_LINK, FOCUS_RING]);
    let support_class = cn(&[SUPPORT_LINK, FOCUS_RING]);
    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=root
                class="bg-background text-foreground @container flex min-h-dvh w-full flex-col"
            >
                <header class="flex min-h-16 items-center gap-3 px-4 @2xl:px-8">
                    <a href=SITE.home_href class=home_class>
                        <CompanyMark seed=SITE.name.to_string() size=CompanyMarkSize::Lg />
                        {SITE.name}
                    </a>
                    <span class="flex-1"></span>
                    <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
                </header>
                <main class="flex flex-1 flex-col items-center px-4 pt-6 pb-16 @2xl:pt-12">
                    <div class="flex w-full max-w-md flex-col items-center gap-7">
                        <ServerStack status=status_signal />
                        <div class="flex flex-col items-center gap-3 text-center">
                            <p class="text-muted-foreground text-xs tabular-nums">{code_line}</p>
                            <h1 class="text-2xl font-semibold @sm:text-3xl">
                                <WordRoll text=title_text />
                            </h1>
                            {lead_line}
                        </div>
                        <div
                            node_ref=actions_row
                            class="flex flex-wrap items-center justify-center gap-2"
                        >
                            <For each=move || slots.rows() key=|row| row.key let:row>
                                <ActionSlot
                                    action=row.item
                                    presence=row.presence
                                    motion=presence
                                    status=status_signal
                                    is_retry_pressed=is_retry_pressed
                                    on_retry=on_retry
                                />
                            </For>
                        </div>
                        <Fold open=is_folded_open class="w-full">
                            <div class=PANEL>
                                <div class="flex items-center gap-3 rounded-lg px-2.5 py-2">
                                    <span
                                        aria-hidden="true"
                                        class="bg-warning size-2 shrink-0 rounded-full"
                                    ></span>
                                    <div class="flex min-w-0 flex-1 flex-col">
                                        <p class="text-[13px] font-medium">{INCIDENT.service}</p>
                                        <p class="text-muted-foreground truncate text-xs">
                                            {INCIDENT.note}
                                        </p>
                                    </div>
                                    <a
                                        href=SITE.status_href
                                        target="_blank"
                                        rel="noreferrer"
                                        class=status_class
                                    >
                                        "Status page"
                                        <ArrowUpRightIcon class="size-3.5" />
                                    </a>
                                </div>
                                <div class="bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-2.5 py-2">
                                    <div class="flex min-w-0 flex-1 flex-col">
                                        <p class="text-muted-foreground text-xs">"Error ID"</p>
                                        <p class="truncate font-mono text-[13px]">{ERROR_ID}</p>
                                    </div>
                                    <CopyIdButton
                                        is_copied=is_copied
                                        is_pressed=is_copy_pressed
                                        on_copy=copy_id
                                    />
                                </div>
                                <p class="text-muted-foreground px-2.5 pt-1.5 pb-1 text-xs text-pretty">
                                    "If it keeps happening, send this ID to "
                                    <a href=SITE.support_href class=support_class>
                                        {SITE.support_address}
                                    </a>
                                    "."
                                </p>
                            </div>
                        </Fold>
                    </div>
                </main>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
