use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_entering_presence_list, use_presence,
    use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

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

/// A settings page that follows its own width: one column, the title above, the sections under
/// it. `mark` and `on_mounted` let the session find the block; `aside` sits beside the title:
/// the Replay of the demonstration.
#[component]
pub fn SettingsFrame(
    mark: Option<String>,
    on_mounted: EventHandler<MountedEvent>,
    title: &'static str,
    #[props(into)] line: String,
    aside: Element,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-ndekoui-autoplay": mark,
            onmounted: move |event| on_mounted.call(event),
            class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex w-full max-w-3xl flex-col gap-8 px-4 py-8 @2xl:px-6 @2xl:py-10",
                header { class: "flex flex-wrap items-start gap-x-3 gap-y-2",
                    div { class: "flex min-w-0 flex-1 basis-64 flex-col gap-1",
                        h1 { class: "text-2xl font-semibold text-balance @xl:text-3xl",
                            "{title}"
                        }
                        p { class: "text-muted-foreground text-[13px] text-pretty",
                            "{line}"
                        }
                    }
                    {aside}
                }
                {children}
            }
        }
    }
}

/// One titled part of the page: its line under the title, an optional action beside it, then
/// its content.
#[component]
pub fn SettingsSection(
    title: &'static str,
    line: Element,
    action: Option<Element>,
    children: Element,
) -> Element {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    rsx! {
        section { "aria-labelledby": labelled_by, class: "flex flex-col gap-3",
            div { class: "flex flex-wrap items-end justify-between gap-x-3 gap-y-2",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h2 { id: heading_id, class: "text-sm font-medium", "{title}" }
                    p { class: "text-muted-foreground text-xs text-pretty", {line} }
                }
                {action}
            }
            {children}
        }
    }
}

/// One drawing of the error, for one refused entry.
#[component]
fn NudgedText(id: String, text: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        p {
            id: "{id}",
            class: ERROR_TEXT,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}

/// The error drawn anew at each refused entry, so it nudges again.
#[component]
fn NudgedLine(id: String, text: String, attempts: u32) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = nudge_of(should_reduce_motion());
    let tries = [attempts];
    let lines = use_entering_presence_list(&tries, |count: &u32| *count, PresenceMode::PopLayout);
    let rows = lines.rows();
    rsx! {
        for row in rows {
            NudgedText {
                key: "{row.key}",
                id: id.clone(),
                text: text.clone(),
                presence: row.presence,
                motion,
            }
        }
    }
}

/// A refusal grows in under its field, nudges 4px, and folds away once the person types again.
/// The field points to it with `aria-describedby` while it shows; a new refusal of the same entry
/// (`attempts`) nudges the line again.
#[component]
pub fn ErrorLine(id: String, error: Option<String>, attempts: u32) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let has_error = error.is_some();
    let presence = use_presence(has_error, motion);
    // The error folds away with the last words it showed.
    let mut kept_error = use_hook(|| CopyValue::new(String::new()));
    if let Some(text) = error {
        kept_error.set(text);
    }
    let shown_error = kept_error.cloned();
    rsx! {
        if presence.is_mounted() {
            div {
                class: "overflow-hidden",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                NudgedLine { id, text: shown_error, attempts }
            }
        }
    }
}
