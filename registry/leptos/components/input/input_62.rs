use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn shown_text(text: &'static str) -> Option<&'static str> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

#[component]
fn MatchGlyph(state: MatchState) -> impl IntoView {
    if state == MatchState::Match {
        return view! { <CheckIcon class="text-success-foreground size-4" /> }.into_any();
    }
    view! { <XIcon class="text-destructive-ink size-4" /> }.into_any()
}

/// The confirmation stays quiet while it follows the password and shows a cross
/// or a check once it differs or matches.
#[component]
pub fn Input62() -> impl IntoView {
    let password = RwSignal::new("".to_string());
    let confirmation = RwSignal::new("".to_string());
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = move || swap_variants_of(should_reduce_motion.get());
    let state = move || match_state_of(&password.get(), &confirmation.get());
    let message = move || message_of(state());
    let is_mismatch = move || state() == MatchState::Mismatch;
    let is_match = move || state() == MatchState::Match;
    let shows_glyph = move || is_mismatch() || is_match();
    let swap_items = Signal::derive(move || {
        if shows_glyph() {
            return vec![state()];
        }
        Vec::new()
    });
    let swap = use_presence_list(
        swap_items,
        |state: &MatchState| *state,
        PresenceMode::PopLayout,
    );
    let swap_motion = Signal::derive(swap_variants);
    let value = Signal::derive(move || password.get());
    let invalid = Signal::derive(is_mismatch);
    let value_2 = Signal::derive(move || confirmation.get());
    let class = Signal::derive(move || cn(&["transition-colors", message().tone]));
    let change_password = move |value: String| password.set(value.clone());
    let change_confirmation = move |value: String| confirmation.set(value.clone());
    view! {
        <div class="flex w-full max-w-xs flex-col gap-4">
            <Field>
                <FieldLabel>"New password"</FieldLabel>
                <Input
                    attr:r#type="password"
                    attr:autocomplete="new-password"
                    attr:placeholder="At least 12 characters"
                    value=value
                    on_value_change=change_password
                />
            </Field>
            <Field invalid=invalid>
                <FieldLabel>"Confirm password"</FieldLabel>
                <div class="relative">
                    <Input
                        class="pe-8"
                        attr:r#type="password"
                        attr:autocomplete="new-password"
                        attr:placeholder="Repeat the password"
                        value=value_2
                        on_value_change=change_confirmation
                    />
                    <span
                        aria-hidden="true"
                        class="pointer-events-none absolute inset-y-0 end-2 flex items-center"
                    >
                        <For each=move || swap.rows() key=|row| row.key let:row>
                            <SwapRow state=row.item presence=row.presence motion=swap_motion />
                        </For>
                    </span>
                </div>
                <FieldDescription class=class>{move || message().text}</FieldDescription>
            </Field>
            <span class="sr-only" role="status">
                {move || shown_text(announcement_of(state()))}
            </span>
        </div>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    state: MatchState,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <MatchGlyph state=state />
        </span>
    }
}
