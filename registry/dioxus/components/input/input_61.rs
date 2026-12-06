use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::TriangleAlertIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

/// Sends whether Caps Lock is on at each key and pointer press of the page,
/// until it receives anything. Dioxus's events carry no Caps Lock state.
const WATCH_CAPS_LOCK: &str = r#"
const kinds = ['keydown', 'keyup', 'pointerdown'];
function read(event) {
  dioxus.send(event.getModifierState('CapsLock'));
}
for (const kind of kinds) {
  document.addEventListener(kind, read, true);
}
await dioxus.recv();
for (const kind of kinds) {
  document.removeEventListener(kind, read, true);
}
"#;

const LINE: &str = "flex h-5 items-center gap-1.5";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LINE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LINE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LINE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

fn line_tone_of(shows_warning: bool) -> &'static str {
    if shows_warning {
        return "text-warning-foreground";
    }
    ""
}

fn status_of(shows_warning: bool) -> &'static str {
    if shows_warning {
        return "Caps Lock is on";
    }
    ""
}

/// The page's Caps Lock state, read at each press. Dropping it stops
/// listening.
struct CapsLockWatch {
    script: Eval,
}

impl CapsLockWatch {
    fn start() -> Self {
        let script = document::eval(WATCH_CAPS_LOCK);
        Self { script }
    }

    /// The state at the next press, or `None` once the page stops sending.
    async fn next(&mut self) -> Option<bool> {
        let received = self.script.recv::<bool>().await;
        received.ok()
    }
}

impl Drop for CapsLockWatch {
    fn drop(&mut self) {
        // Any message stops the listeners, and a page already gone has
        // nothing left to stop.
        let _ = self.script.send(false);
    }
}

fn hint_line_of(shows_warning: bool) -> Element {
    if shows_warning {
        return rsx! {
            TriangleAlertIcon { class: "size-3.5" }
            Kbd { "Caps Lock" }
            "is on"
        };
    }
    rsx! { "Use 12 or more characters" }
}

/// A password field that warns, below it, while Caps Lock is on.
#[component]
pub fn Input61() -> Element {
    let mut is_caps_lock_on = use_signal(|| false);
    let mut is_focused = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let line_motion = line_variants_of(should_reduce_motion());
    let is_on = is_caps_lock_on();
    let has_focus = is_focused();
    let shows_warning = is_on && has_focus;
    let swap = use_swap(&shows_warning, |shows_warning: &bool| *shows_warning);
    let rows = swap.rows();
    // Effects run after mount, and never on the server. The task, and its
    // listeners with it, ends with the component.
    use_effect(move || {
        spawn(async move {
            let mut watch = CapsLockWatch::start();
            while let Some(is_on) = watch.next().await {
                is_caps_lock_on.set(is_on);
            }
        });
    });
    let mark_focused = move |_| is_focused.set(true);
    let mark_blurred = move |_| is_focused.set(false);
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Password" }
            Input {
                r#type: "password",
                autocomplete: "current-password",
                placeholder: "Enter your password",
                onfocus: mark_focused,
                onblur: mark_blurred,
            }
            FieldDescription { class: "relative flex",
                for row in rows {
                    LineRow {
                        key: "{row.key}",
                        shows_warning: row.item,
                        presence: row.presence,
                        motion: line_motion,
                    }
                }
            }
            span { class: "sr-only", role: "status", {status_of(shows_warning)} }
        }
    }
}

/// One hint line, entering and leaving its place.
#[component]
fn LineRow(shows_warning: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let class = cn(&[LINE, line_tone_of(shows_warning)]);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {hint_line_of(shows_warning)}
        }
    }
}
