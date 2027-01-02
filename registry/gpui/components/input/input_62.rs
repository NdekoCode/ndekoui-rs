use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone)]
struct Message {
    text: &'static str,
    tone: fn() -> Look,
}

fn message_of(match_state: MatchState) -> &'static Message {
    match match_state {
        MatchState::Empty => &Message {
            text: "Type the same password again",
            tone: || Look::new(),
        },
        MatchState::OnTrack => &Message {
            text: "Type the same password again",
            tone: || Look::new(),
        },
        MatchState::Mismatch => &Message {
            text: "Passwords do not match",
            tone: || Look::new().text_color(theme().destructive_ink),
        },
        MatchState::Match => &Message {
            text: "Passwords match",
            tone: || Look::new().text_color(theme().success_foreground),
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

struct MatchGlyph {
    key: Key,
    state: MatchState,
}

component!(MatchGlyph);

impl MatchGlyph {
    #[track_caller]
    pub fn new(state: MatchState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for MatchGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { state, .. } = self;

        if state == MatchState::Match {
            return CheckIcon::new()
                .look(Look::new().text_color(theme().success_foreground).size_4())
                .into_any_element();
        }
        XIcon::new()
            .look(Look::new().text_color(theme().destructive_ink).size_4())
            .into_any_element()
    }
}

pub struct Input62 {
    key: Key,
}

component!(Input62);
ndekoui_gpui::default_new!(Input62);

#[allow(dead_code)]
impl Input62 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input62 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let password = use_signal(window, cx, || "".to_string());
        let confirmation = use_signal(window, cx, || "".to_string());
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
            window,
            cx,
            &swap_items,
            |state: &MatchState| *state,
            PresenceMode::PopLayout,
        );
        let swap_rows = swap.rows();
        let look = cn([
            Look::new().transition(Moves::COLORS, 150, Curve::Default),
            (message.tone)(),
        ]);
        let text = announcement_of(state);
        let change_password = {
            let password = password.clone();
            move |value: String| password.set(value.clone())
        };
        let change_confirmation = {
            let confirmation = confirmation.clone();
            move |value: String| confirmation.set(value.clone())
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_4())
            .child(
                Field::new()
                    .child(FieldLabel::new().child("New password"))
                    .child(
                        Input::new()
                            .r#type("password")
                            .placeholder("At least 12 characters")
                            .value(password())
                            .on_value_change(change_password),
                    ),
            )
            .child(
                Field::new()
                    .invalid(is_mismatch)
                    .child(FieldLabel::new().child("Confirm password"))
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                Input::new()
                                    .look(Look::new().pr_8())
                                    .r#type("password")
                                    .placeholder("Repeat the password")
                                    .value(confirmation())
                                    .on_value_change(change_confirmation),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .pointer_events_none()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .right_2()
                                            .flex()
                                            .items_center(),
                                    )
                                    .data("aria-hidden", true)
                                    .children(swap_rows.into_iter().map(|row| {
                                        SwapRow::new(row.item, row.presence, swap_variants)
                                            .key(match_state_text(row.key))
                                    })),
                            ),
                    )
                    .child(FieldDescription::new().look(look).child(message.text)),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .child(text),
            )
    }
}

struct SwapRow {
    key: Key,
    state: MatchState,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(state: MatchState, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            state,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(MatchGlyph::new(state))
            .carried(presence)
    }
}
