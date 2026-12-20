use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_entering_presence_list, use_presence,
    use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::{INSTANT, SPRING, row_presence_of};

pub const SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const ERROR_TEXT: &str = "text-destructive-ink pt-0.5 text-xs text-pretty";

const PUSHED: Target = Target {
    x: Some(4.0),
    ..Target::NONE
};

const IN_PLACE: Target = Target {
    x: Some(0.0),
    ..Target::NONE
};

/// A new line starts 4px aside and springs into place; the line it replaces goes at once, as a
/// remounted element does.
const NUDGE: PresenceMotion = PresenceMotion {
    initial: PUSHED,
    animate: IN_PLACE,
    exit: IN_PLACE,
    transition: SPRING,
    delay: 0.0,
    exit_transition: INSTANT,
    exit_delay: 0.0,
};

const STILL: PresenceMotion = PresenceMotion {
    initial: IN_PLACE,
    animate: IN_PLACE,
    exit: IN_PLACE,
    transition: INSTANT,
    delay: 0.0,
    exit_transition: INSTANT,
    exit_delay: 0.0,
};

fn nudge_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL;
    }
    NUDGE
}

pub fn described_by_of(has_error: bool, error_id: &str) -> Option<String> {
    if has_error {
        return Some(error_id.to_string());
    }
    None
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

/// A settings page that follows its own width: one column, the title above, the sections under
/// it. `aside` sits beside the title: the Replay of the demonstration.
#[component]
pub fn SettingsFrame(
    node_ref: NodeRef<Div>,
    title: &'static str,
    #[prop(into)] line: String,
    #[prop(into)] aside: ViewFn,
    children: Children,
) -> impl IntoView {
    view! {
        <div node_ref=node_ref class="bg-background text-foreground @container min-h-dvh w-full">
            <div class="mx-auto flex w-full max-w-3xl flex-col gap-8 px-4 py-8 @2xl:px-6 @2xl:py-10">
                <header class="flex flex-wrap items-start gap-x-3 gap-y-2">
                    <div class="flex min-w-0 flex-1 basis-64 flex-col gap-1">
                        <h1 class="text-2xl font-semibold text-balance @xl:text-3xl">{title}</h1>
                        <p class="text-muted-foreground text-[13px] text-pretty">{line}</p>
                    </div>
                    {aside.run()}
                </header>
                {children()}
            </div>
        </div>
    }
}

/// One titled part of the page: its line under the title, an optional action beside it, then
/// its content.
#[component]
pub fn SettingsSection(
    title: &'static str,
    #[prop(into)] line: ViewFn,
    #[prop(into, optional)] action: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let action = action.map(|action| action.run());
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <div class="flex flex-wrap items-end justify-between gap-x-3 gap-y-2">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h2 id=heading_id class="text-sm font-medium">
                        {title}
                    </h2>
                    <p class="text-muted-foreground text-xs text-pretty">{line.run()}</p>
                </div>
                {action}
            </div>
            {children()}
        </section>
    }
}

/// One drawing of the error, for one refused entry.
#[component]
fn NudgedText(
    id: String,
    text: Memo<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <p id=id class=ERROR_TEXT style=move || presence.style() node_ref=presence.node()>
            {move || text.get()}
        </p>
    }
}

/// The error drawn anew at each refused entry, so it nudges again.
#[component]
fn NudgedLine(id: String, text: Memo<String>, attempts: Signal<u32>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || nudge_of(should_reduce_motion.get()));
    let tries = Signal::derive(move || vec![attempts.get()]);
    let lines = use_entering_presence_list(tries, |count: &u32| *count, PresenceMode::PopLayout);
    let line_id = StoredValue::new(id);
    view! {
        <For each=move || lines.rows() key=|row| row.key let:row>
            <NudgedText
                id=line_id.get_value()
                text=text
                presence=row.presence
                motion=motion
            />
        </For>
    }
}

/// A refusal grows in under its field, nudges 4px, and folds away once the person types again.
/// The field points to it with `aria-describedby` while it shows; a new refusal of the same entry
/// (`attempts`) nudges the line again.
#[component]
pub fn ErrorLine(
    id: String,
    #[prop(into)] error: Signal<Option<String>>,
    #[prop(into)] attempts: Signal<u32>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let presence = use_presence(has_error, motion);
    let shown_error = Memo::new(move |last: Option<&String>| {
        let current = error.get();
        kept_error_of(current, last)
    });
    let line_id = StoredValue::new(id);
    view! {
        <Show when=move || presence.is_mounted()>
            <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
                <NudgedLine id=line_id.get_value() text=shown_error attempts=attempts />
            </div>
        </Show>
    }
}
