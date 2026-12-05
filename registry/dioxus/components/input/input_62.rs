use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum MatchState {
    Empty,
    OnTrack,
    Mismatch,
    Match,
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

struct Message {
    text: &'static str,
    tone: &'static str,
}

fn message_of(match_state: MatchState) -> &'static Message {
    match match_state {
        MatchState::Empty => &Message {
            text: "Type the same password again",
            tone: "",
        },
        MatchState::OnTrack => &Message {
            text: "Type the same password again",
            tone: "",
        },
        MatchState::Mismatch => &Message {
            text: "Passwords do not match",
            tone: "text-destructive-ink",
        },
        MatchState::Match => &Message {
            text: "Passwords match",
            tone: "text-success-foreground",
        },
    }
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn match_state_of(password: &str, confirmation: &str) -> MatchState {
    if confirmation.encode_utf16().count() == 0 {
        return MatchState::Empty;
    }
    if confirmation == password {
        return MatchState::Match;
    }
    let is_still_typing = password.starts_with(confirmation);
    if is_still_typing {
        return MatchState::OnTrack;
    }
    MatchState::Mismatch
}

fn announcement_of(state: MatchState) -> &'static str {
    let is_settled = state == MatchState::Match;
    let is_wrong = state == MatchState::Mismatch;
    let is_worth_announcing = is_settled || is_wrong;
    if !is_worth_announcing {
        return "";
    }
    message_of(state).text
}

fn match_state_text(match_state: MatchState) -> &'static str {
    match match_state {
        MatchState::Empty => "empty",
        MatchState::OnTrack => "on-track",
        MatchState::Mismatch => "mismatch",
        MatchState::Match => "match",
    }
}

#[component]
fn MatchGlyph(state: MatchState) -> Element {
    if state == MatchState::Match {
        return rsx! {
            CheckIcon { class: "text-success-foreground size-4" }
        };
    }
    rsx! {
        XIcon { class: "text-destructive-ink size-4" }
    }
}

/// The confirmation stays quiet while it follows the password and shows a cross
/// or a check once it differs or matches.
#[component]
pub fn Input62() -> Element {
    let mut password = use_signal(|| "".to_string());
    let mut confirmation = use_signal(|| "".to_string());
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = swap_variants_of(should_reduce_motion());
    let state = match_state_of(&password(), &confirmation());
    let message = message_of(state);
    let is_mismatch = state == MatchState::Mismatch;
    let is_match = state == MatchState::Match;
    let shows_glyph = is_mismatch || is_match;
    let mut swap_items = Vec::new();
    if shows_glyph {
        swap_items.push(state);
    }
    let swap = use_presence_list(
        &swap_items,
        |state: &MatchState| *state,
        PresenceMode::PopLayout,
    );
    let swap_rows = swap.rows();
    let class = cn(&["transition-colors", message.tone]);
    let text = announcement_of(state);
    let change_password = move |value: String| password.set(value.clone());
    let change_confirmation = move |value: String| confirmation.set(value.clone());
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-4",
            Field {
                FieldLabel { "New password" }
                Input {
                    r#type: "password",
                    autocomplete: "new-password",
                    placeholder: "At least 12 characters",
                    value: "{password()}",
                    on_value_change: change_password,
                }
            }
            Field { invalid: is_mismatch,
                FieldLabel { "Confirm password" }
                div { class: "relative",
                    Input {
                        class: "pe-8",
                        r#type: "password",
                        autocomplete: "new-password",
                        placeholder: "Repeat the password",
                        value: "{confirmation()}",
                        on_value_change: change_confirmation,
                    }
                    span {
                        aria_hidden: "true",
                        class: "pointer-events-none absolute inset-y-0 end-2 flex items-center",
                        for row in swap_rows {
                            SwapRow {
                                key: "{match_state_text(row.key)}",
                                state: row.item,
                                presence: row.presence,
                                motion: swap_variants,
                            }
                        }
                    }
                }
                FieldDescription { class, "{message.text}" }
            }
            span { class: "sr-only", role: "status", {text} }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(state: MatchState, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            MatchGlyph { state }
        }
    }
}
