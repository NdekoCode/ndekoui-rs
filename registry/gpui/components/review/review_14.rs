use gpui::{Empty, FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    CircleDashedIcon, CircleIcon, EyeIcon, EyeOffIcon, FileIcon, FileInputIcon, KeyIcon,
    PencilIcon, TriangleAlertIcon,
};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html, page};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::parts::settled_line::SettledLine;
use super::parts::shake::use_shake;
use super::parts::use_focus_hand_off::use_focus_hand_off;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SecretPhase {
    Editing,
    Saving,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixStatus {
    Empty,
    Typing,
    Right,
    Wrong,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretRequestPress {
    Save,
    Reveal,
    Paste,
    Replace,
}

#[derive(Clone)]
struct SecretActions {
    save: Callback<()>,
    toggle_reveal: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct SecretRequestHandle {
    actions: CopyValue<Option<SecretActions>>,
}

impl SecretRequestHandle {
    pub fn save(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.save.call(());
    }

    pub fn toggle_reveal(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.toggle_reveal.call(());
    }
}

#[track_caller]
fn use_secret_request_handle(window: &mut Window, cx: &mut App) -> SecretRequestHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    SecretRequestHandle { actions }
}

const SAVING_MS: u64 = 700;

const LAST_CHARACTERS: usize = 4;

const MIN_LENGTH: usize = 20;

const NAME: &str = "LEDGER_API_KEY";

const PURPOSE: &str = "Lets Reviewer read your test invoices while it checks the totals";

const DESTINATION: &str = ".env.local";

const EXPECTED_PREFIX: &str = "kl_test_";

const PASTE_BLOCKED: &str = "Paste is blocked here, type the key or press Control V";

fn prefix_status_of(value: &str, expected_prefix: &str) -> PrefixStatus {
    if value.is_empty() {
        return PrefixStatus::Empty;
    }
    if value.starts_with(expected_prefix) {
        return PrefixStatus::Right;
    }
    if expected_prefix.starts_with(value) {
        return PrefixStatus::Typing;
    }
    PrefixStatus::Wrong
}

fn status_key_of(status: PrefixStatus) -> &'static str {
    match status {
        PrefixStatus::Empty => "empty",
        PrefixStatus::Typing => "typing",
        PrefixStatus::Right => "right",
        PrefixStatus::Wrong => "wrong",
    }
}

fn spoken_word_of(status: PrefixStatus, expected_prefix: &str) -> String {
    if status == PrefixStatus::Right {
        return "The prefix is right".to_string();
    }
    if status == PrefixStatus::Wrong {
        return format!("Wrong prefix, it should start with {expected_prefix}");
    }
    String::new()
}

fn save_state_of(phase: SecretPhase) -> MorphState {
    if phase == SecretPhase::Saving {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn view_of(phase: SecretPhase) -> &'static str {
    if phase == SecretPhase::Saved {
        return "saved";
    }
    "form"
}

fn input_type_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide the key";
    }
    "Show the key"
}

fn field_ring_of(status: PrefixStatus) -> Look {
    if status == PrefixStatus::Right {
        return Look::new().ring_color(theme().success.opacity(0.5));
    }
    Look::new()
}

fn masked_end_of(last_four: &str) -> String {
    format!("••••{last_four}")
}

fn last_four_of(secret: &str) -> String {
    let count = secret.chars().count();
    let skipped = count.saturating_sub(LAST_CHARACTERS);
    secret.chars().skip(skipped).collect()
}

fn is_savable_of(value: &str) -> bool {
    let status = prefix_status_of(value, EXPECTED_PREFIX);
    let is_right = status == PrefixStatus::Right;
    let is_long_enough = value.chars().count() >= MIN_LENGTH;
    is_right && is_long_enough
}

fn read_clipboard() -> Option<String> {
    let item = page::clipboard()?;
    item.text()
}

struct WrongPrefix {
    key: Key,
    expected_prefix: &'static str,
}

component!(WrongPrefix);

impl WrongPrefix {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            expected_prefix: "",
        }
    }

    pub fn expected_prefix(mut self, expected_prefix: &'static str) -> Self {
        self.expected_prefix = expected_prefix;
        self
    }
}

impl RenderOnce for WrongPrefix {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            expected_prefix, ..
        } = self;

        let shake = use_shake(window, cx);
        div()
            .look(
                Look::new()
                    .text_color(theme().destructive_ink)
                    .flex()
                    .items_center()
                    .gap_1p5(),
            )
            .child(TriangleAlertIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
            .child(
                html::inline()
                    .child("Wrong prefix, it should start with ")
                    .child(
                        div()
                            .look(Look::new().font_family(MONO))
                            .child(expected_prefix),
                    ),
            )
            .carried(shake.mover())
    }
}

fn check_line_of(status: PrefixStatus, expected_prefix: &'static str) -> AnyElement {
    match status {
        PrefixStatus::Right => div()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5(),
            )
            .child(
                DrawnCheck::new()
                    .look(Look::new().size_4())
                    .tone(DrawnCheckTone::Success)
                    .entrance(DrawnCheckEntrance::Draw),
            )
            .child("Prefix is right")
            .into_any_element(),
        PrefixStatus::Wrong => WrongPrefix::new()
            .expected_prefix(expected_prefix)
            .into_any_element(),
        PrefixStatus::Typing => div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5(),
            )
            .child(CircleIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
            .child("Matching so far")
            .into_any_element(),
        PrefixStatus::Empty => div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5(),
            )
            .child(CircleDashedIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
            .child(
                html::inline().child("Should start with ").child(
                    div()
                        .look(Look::new().font_family(MONO))
                        .child(expected_prefix),
                ),
            )
            .into_any_element(),
    }
}

#[derive(Clone, Debug, PartialEq)]
enum SecretFace {
    Form,
    Saved(String),
}

fn face_key_of(face: &SecretFace) -> &'static str {
    match face {
        SecretFace::Form => "form",
        SecretFace::Saved(_) => "saved",
    }
}

fn face_of(phase: SecretPhase, last_four: String) -> SecretFace {
    if phase == SecretPhase::Saved {
        return SecretFace::Saved(last_four);
    }
    SecretFace::Form
}

struct SecretForm {
    key: Key,
    value: String,
    on_value_change: EventHandler<String>,
    phase: SecretPhase,
    is_revealed: bool,
    pressed: Option<SecretRequestPress>,
    on_save: EventHandler<()>,
    on_toggle_reveal: EventHandler<()>,
    on_paste: EventHandler<()>,
    on_input_mounted: EventHandler<FocusHandle>,
}

component!(SecretForm);

impl SecretForm {
    #[track_caller]
    pub fn new(phase: SecretPhase) -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_value_change: Callback::new(|_| {}),
            phase,
            is_revealed: false,
            pressed: None,
            on_save: Callback::new(|_| {}),
            on_toggle_reveal: Callback::new(|_| {}),
            on_paste: Callback::new(|_| {}),
            on_input_mounted: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn is_revealed(mut self, is_revealed: bool) -> Self {
        self.is_revealed = is_revealed;
        self
    }

    pub fn pressed(mut self, pressed: SecretRequestPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_toggle_reveal(mut self, on_toggle_reveal: impl Fn(()) + 'static) -> Self {
        self.on_toggle_reveal = Callback::new(on_toggle_reveal);
        self
    }

    pub fn on_paste(mut self, on_paste: impl Fn(()) + 'static) -> Self {
        self.on_paste = Callback::new(on_paste);
        self
    }

    pub fn on_input_mounted(mut self, on_input_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_input_mounted = Callback::new(on_input_mounted);
        self
    }
}

impl RenderOnce for SecretForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            phase,
            is_revealed,
            pressed,
            on_save,
            on_toggle_reveal,
            on_paste,
            on_input_mounted,
            ..
        } = self;

        let input_id = use_id(window, cx);
        let label_for = input_id.clone();
        let status = prefix_status_of(&value, EXPECTED_PREFIX);
        let is_busy = phase == SecretPhase::Saving;
        let is_savable = is_savable_of(&value);
        let is_right = status == PrefixStatus::Right;
        let is_long_enough = value.chars().count() >= MIN_LENGTH;
        let needs_more = is_right && !is_long_enough;
        let is_wrong = status == PrefixStatus::Wrong;
        let ring = field_ring_of(status);
        let input_look = cn([Look::new().pr_9().font_family(MONO), ring]);
        let is_reveal_pressed = pressed == Some(SecretRequestPress::Reveal);
        let reveal_pressed = pressed_quiet_of(is_reveal_pressed);
        let reveal_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .absolute()
                .right_0p5()
                .top_0p5()
                .size_7(),
            reveal_pressed,
        ]);
        let is_paste_pressed = pressed == Some(SecretRequestPress::Paste);
        let paste_look = pressed_quiet_of(is_paste_pressed);
        let is_save_pressed = pressed == Some(SecretRequestPress::Save);
        let save_look = pressed_solid_of(is_save_pressed);
        let save_from_key = {
            let on_save = on_save.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                let is_composing = html::is_composing(&event);
                if is_enter && !is_composing {
                    prevent_default();
                    on_save.call(());
                }
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_3p5().p_4())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_8()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(KeyIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .font_family(MONO)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(NAME),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(PURPOSE),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_1p5()
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Saved to")
                    .child(
                        Badge::new()
                            .look(Look::new().font_family(MONO))
                            .variant(BadgeVariant::Outline)
                            .child(FileIcon::new())
                            .child(DESTINATION),
                    )
                    .child("on this machine, never in the chat"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(label_for)
                            .child("Paste the key"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_2())
                            .child(
                                div()
                                    .look(Look::new().relative().min_w_0().flex_1())
                                    .child(
                                        Input::new()
                                            .look(input_look)
                                            .id(input_id)
                                            .r#type(input_type_of(is_revealed))
                                            .value(value)
                                            .disabled(is_busy)
                                            .data("hand-off", true)
                                            .aria_invalid(is_wrong)
                                            .on_value_change(move |text: String| {
                                                on_value_change.call(text)
                                            })
                                            .on_key_down(save_from_key)
                                            .on_mounted(move |event: FocusHandle| {
                                                on_input_mounted.call(event)
                                            }),
                                    )
                                    .child(
                                        Button::new()
                                            .look(reveal_look)
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(reveal_label_of(is_revealed))
                                            .aria_pressed(is_revealed)
                                            .on_click(move |_| on_toggle_reveal.call(()))
                                            .child(
                                                Swap::new()
                                                    .swap_key(is_revealed.to_string())
                                                    .content(move || {
                                                        Roots::new()
                                                            .when(is_revealed, |parent| {
                                                                parent.child(EyeOffIcon::new())
                                                            })
                                                            .when(!is_revealed, |parent| {
                                                                parent.child(EyeIcon::new())
                                                            })
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(paste_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Default)
                                    .disabled(is_busy)
                                    .on_click(move |_| on_paste.call(()))
                                    .child(FileInputIcon::new())
                                    .child("Paste"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_5()
                                    .items_center()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(status_key_of(status))
                                    .content(move || check_line_of(status, EXPECTED_PREFIX)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        MorphButton::new()
                            .look(save_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .state(save_state_of(phase))
                            .labels(MorphLabels::new("Save", "Saving", "Saved"))
                            .disabled(!is_savable)
                            .on_click(move |_| on_save.call(())),
                    )
                    .when(needs_more, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("The key looks short, add the rest"),
                        )
                    }),
            )
    }
}

struct FaceRow {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div().look(presence.look()).child(content).carried(presence)
    }
}

struct SecretRequest {
    key: Key,
    value: String,
    on_value_change: EventHandler<String>,
    reset_token: u32,
    handle: SecretRequestHandle,
    pressed: Option<SecretRequestPress>,
    is_demonstrating: bool,
}

component!(SecretRequest);

impl SecretRequest {
    #[track_caller]
    pub fn new(handle: SecretRequestHandle) -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_value_change: Callback::new(|_| {}),
            reset_token: 0,
            handle,
            pressed: None,
            is_demonstrating: false,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn reset_token(mut self, reset_token: u32) -> Self {
        self.reset_token = reset_token;
        self
    }

    pub fn pressed(mut self, pressed: SecretRequestPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }
}

impl RenderOnce for SecretRequest {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            reset_token,
            handle,
            pressed,
            is_demonstrating,
            ..
        } = self;

        let phase = use_signal(window, cx, || SecretPhase::Editing);
        let is_revealed = use_signal(window, cx, || false);
        let last_four = use_signal(window, cx, String::new);
        let notice = use_signal(window, cx, String::new);
        let seen_token = use_signal(window, cx, || reset_token);
        let input = use_signal(window, cx, || None::<FocusHandle>);
        let timeouts = use_timeouts(window, cx);
        let view_name = view_of(phase()).to_string();
        let hand_off = use_focus_hand_off(window, cx, view_name);
        use_reactive_effect(window, cx, (reset_token,), move |(reset_token,)| {
            let seen = *seen_token.peek();
            if seen == reset_token {
                return;
            }
            seen_token.set(reset_token);
            timeouts.clear_all();
            phase.set(SecretPhase::Editing);
            is_revealed.set(false);
            last_four.set(String::new());
        });
        let current_value = value.clone();
        let save = use_callback(window, cx, {
            let on_value_change = on_value_change.clone();
            move |_: ()| {
                let is_busy = *phase.peek() == SecretPhase::Saving;
                if is_busy {
                    return;
                }
                let is_savable = is_savable_of(&current_value);
                if !is_savable {
                    let warning =
                        format!("Check the key first, it should start with {EXPECTED_PREFIX}");
                    notice.set(warning);
                    return;
                }
                let kept = last_four_of(&current_value);
                last_four.set(kept);
                is_revealed.set(false);
                phase.set(SecretPhase::Saving);
                let finish = {
                    let on_value_change = on_value_change.clone();
                    move || {
                        hand_off.mark_if_focus_inside();
                        on_value_change.call(String::new());
                        phase.set(SecretPhase::Saved);
                        let saved = format!("Saved to {DESTINATION}");
                        notice.set(saved);
                    }
                };
                timeouts.schedule(finish, SAVING_MS);
            }
        });
        let replace = use_callback(window, cx, {
            let on_value_change = on_value_change.clone();
            move |_: ()| {
                hand_off.mark_if_focus_inside();
                on_value_change.call(String::new());
                last_four.set(String::new());
                phase.set(SecretPhase::Editing);
                notice.set("Paste the new key".to_string());
            }
        });
        let toggle_reveal = use_callback(window, cx, move |_: ()| is_revealed.toggle());
        let paste = use_callback(window, cx, {
            let on_value_change = on_value_change.clone();
            move |_: ()| {
                let Some(text) = read_clipboard() else {
                    notice.set(PASTE_BLOCKED.to_string());
                    return;
                };
                let pasted = text.trim().to_string();
                on_value_change.call(pasted);
                let field = input.peek().clone();
                if let Some(field) = field {
                    control::focus(&field);
                }
            }
        });
        let kept = handle.actions;
        kept.set(Some(SecretActions {
            save: save.clone(),
            toggle_reveal: toggle_reveal.clone(),
        }));
        let face = face_of(phase(), last_four());
        let faces = use_swap(window, cx, &face, face_key_of);
        let rows = faces.rows();
        let status = prefix_status_of(&value, EXPECTED_PREFIX);
        let spoken = spoken_word_of(status, EXPECTED_PREFIX);
        let spoken_status = spoken_unless(is_demonstrating, &spoken).to_string();
        let current_notice = notice();
        let spoken_notice = spoken_unless(is_demonstrating, &current_notice).to_string();
        let is_replace_pressed = pressed == Some(SecretRequestPress::Replace);
        let content_of = move |face: SecretFace| {
            let SecretFace::Saved(kept) = face else {
                return SecretForm::new(phase())
                    .value(value.clone())
                    .on_value_change({
                        let on_value_change = on_value_change.clone();
                        move |event| on_value_change.call(event)
                    })
                    .is_revealed(is_revealed())
                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                    .on_save({
                        let save = save.clone();
                        move |event| save.call(event)
                    })
                    .on_toggle_reveal({
                        let toggle_reveal = toggle_reveal.clone();
                        move |event| toggle_reveal.call(event)
                    })
                    .on_paste({
                        let paste = paste.clone();
                        move |event| paste.call(event)
                    })
                    .on_input_mounted(move |data: FocusHandle| input.set(Some(data)))
                    .into_any_element();
            };
            let masked = masked_end_of(&kept);
            SettledLine::new()
                .icon(
                    DrawnCheck::new()
                        .tone(DrawnCheckTone::Success)
                        .entrance(DrawnCheckEntrance::Draw)
                        .into_any_element(),
                )
                .action_label("Replace")
                .action_icon(PencilIcon::new().into_any_element())
                .on_action({
                    let replace = replace.clone();
                    move |event| replace.call(event)
                })
                .is_action_pressed(is_replace_pressed)
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child("Saved to "),
                )
                .child(
                    div()
                        .look(cn([Look::new()
                            .font_family(MONO)
                            .font_weight(FontWeight::MEDIUM)]))
                        .child(DESTINATION),
                )
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(", ending in "),
                )
                .child(
                    div()
                        .look(cn([Look::new()
                            .font_family(MONO)
                            .font_weight(FontWeight::MEDIUM)
                            .tabular()]))
                        .child(masked),
                )
                .into_any_element()
        };
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .container()
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .track_focus(&hand_off.focus_scope())
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(content_of(row.item))
            })))
            .child(LiveRegion::new().message(spoken_status))
            .child(LiveRegion::new().message(spoken_notice))
    }
}

const FAKE_KEY: &str = "kl_test_not-a-real-key-9f3a";

const WRONG_START: &str = "pk_te";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn resting_value_of(is_resting: bool) -> String {
    if is_resting {
        return FAKE_KEY.to_string();
    }
    String::new()
}

struct SecretDemo {
    key: Key,
    is_resting: bool,
}

component!(SecretDemo);

impl SecretDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_resting: false,
        }
    }

    pub fn is_resting(mut self, is_resting: bool) -> Self {
        self.is_resting = is_resting;
        self
    }
}

impl RenderOnce for SecretDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_resting, .. } = self;

        let value = use_signal(window, cx, || resting_value_of(is_resting));
        let round = use_signal(window, cx, || 0_u32);
        let card = use_secret_request_handle(window, cx);
        let (pressed, press) = use_press::<SecretRequestPress>(window, cx);
        let reset_demo = {
            let value = value.clone();
            move || {
                value.set(String::new());
                *round.write() += 1;
            }
        };
        let wrong_typing = TypingOptions {
            start_after: 1400.0,
            character_ms: 150.0,
        };
        let key_typing = TypingOptions {
            start_after: 500.0,
            character_ms: 85.0,
        };
        let mut steps = typing_steps(
            WRONG_START,
            {
                let value = value.clone();
                move |text| value.set(text)
            },
            wrong_typing,
        );
        steps.push(AutoplayStep::new(1700.0, {
            let value = value.clone();
            move || value.set(String::new())
        }));
        steps.extend(typing_steps(
            FAKE_KEY,
            {
                let value = value.clone();
                move |text| value.set(text)
            },
            key_typing,
        ));
        steps.extend([
            AutoplayStep::new(900.0, {
                let press = press.clone();
                move || press.call(SecretRequestPress::Reveal)
            }),
            AutoplayStep::new(PRESS_LEAD, move || card.toggle_reveal()),
            AutoplayStep::new(1700.0, {
                let press = press.clone();
                move || press.call(SecretRequestPress::Reveal)
            }),
            AutoplayStep::new(PRESS_LEAD, move || card.toggle_reveal()),
            AutoplayStep::new(700.0, move || press.call(SecretRequestPress::Save)),
            AutoplayStep::new(PRESS_LEAD, move || card.save()),
            AutoplayStep::new(3000.0, hold),
        ]);
        let options = AutoplayOptions::new()
            .loop_after(2000.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h_64()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                SecretRequest::new(card)
                    .value(value())
                    .on_value_change(move |text: String| value.set(text))
                    .reset_token(round())
                    .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                    .is_demonstrating(demo.is_autoplaying()),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

pub struct Review14 {
    key: Key,
}

component!(Review14);
ndekoui_gpui::default_new!(Review14);

#[allow(dead_code)]
impl Review14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_resting = should_reduce_motion();
        SecretDemo::new()
            .key(is_resting.to_string())
            .is_resting(is_resting)
    }
}
