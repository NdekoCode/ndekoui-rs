pub mod create_key;
pub mod data;
pub mod hold_button;
pub mod key_rows;
pub mod session;
pub mod settings_frame;

use gpui::ClickEvent;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::icons::{KeyIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::create_key::CreateSlot;
use self::data::{ApiKey, IDLE_AFTER_DAYS, WORKSPACE_NAME};
use self::key_rows::{KeyList, MONEY_FORMAT};
use self::session::{
    CREATE_MS, CreateStatus, KeysAction, KeysState, LOOP_AFTER_MS, initial, reducer, resting,
    script,
};
use self::settings_frame::{SettingsFrame, SettingsSection, surface_look};

const KEY_NAME: &str = "[data-key-name]";

const CREATE_KEY: &str = "[data-create-key]";

const SECRET_COPY: &str = "[data-secret-copy]";

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn total_spend_of(keys: &[ApiKey]) -> f64 {
    let cents: u32 = keys.iter().map(|key| key.spend_cents).sum();
    let total = f64::from(cents);
    total / 100.0
}

fn keys_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "key";
    }
    "keys"
}

fn demo_hold_of(is_autoplaying: bool, holding_id: &Option<String>) -> Option<String> {
    if is_autoplaying {
        return holding_id.clone();
    }
    None
}

fn row_toggle_of(id: &str) -> String {
    format!("[data-row-toggle=\"{id}\"]")
}

fn neighbour_of<'a>(keys: &'a [ApiKey], id: &str) -> Option<&'a ApiKey> {
    let Some(index) = keys.iter().position(|key| key.id == id) else {
        return keys.first();
    };
    let after = keys.get(index + 1);
    if after.is_some() {
        return after;
    }
    let before_index = index.checked_sub(1)?;
    keys.get(before_index)
}

fn focus_after_revoke_of(keys: &[ApiKey], id: &str) -> String {
    let Some(neighbour) = neighbour_of(keys, id) else {
        return CREATE_KEY.to_string();
    };
    row_toggle_of(&neighbour.id)
}

fn secret_value_of(state: &KeysState) -> Option<String> {
    let secret = state.secret.as_ref()?;
    if secret.value.is_empty() {
        return None;
    }
    Some(secret.value.clone())
}

fn secret_key_id_of(state: &KeysState) -> Option<String> {
    let secret = state.secret.as_ref()?;
    Some(secret.key_id.clone())
}

struct EmptyKeys {
    key: Key,
}

component!(EmptyKeys);

impl EmptyKeys {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptyKeys {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .py_10()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_10()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(KeyIcon::new().look(Look::new().size_5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("No API keys"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .max_w_80()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Create a key to call the Tidewell API from your own servers"),
            )
    }
}

pub struct Settings04 {
    key: Key,
}

component!(Settings04);
ndekoui_gpui::default_new!(Settings04);

#[allow(dead_code)]
impl Settings04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let count = state.keys.len();
        let is_empty = count == 0;
        let is_slot_closed = state.status == CreateStatus::Closed;
        let shows_empty = is_empty && is_slot_closed;
        let is_create_disabled = !is_slot_closed;
        let count_value = count as f64;
        let keys_word = keys_word_of(count);
        let total_spend = total_spend_of(&state.keys);
        let demo_holding_id = demo_hold_of(is_autoplaying, &state.holding_id);
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let is_create_pressed = pressed == Some("create");
        let create_look = pressed_solid_of(is_create_pressed);
        let own_surface_look = cn([surface_look(), Look::new().overflow_hidden()]);
        let frame_line = format!(
            "Keys let your own servers call the Tidewell API for {WORKSPACE_NAME}. Each one reaches only what its access allows."
        );
        let footnote = format!(
            "Keys that make no request for {IDLE_AFTER_DAYS} days are flagged as idle. Revoking asks for a two-second hold, so it never happens by accident."
        );

        let open_create = {
            let session = session.clone();
            move |_: ClickEvent| {
                session.act(KeysAction::CreateOpened);
                focus_later(KEY_NAME);
            }
        };

        let close_create = {
            let session = session.clone();
            move |_: ()| {
                let is_editing = session.state().status == CreateStatus::Editing;
                if !is_editing {
                    return;
                }
                session.act(KeysAction::CreateClosed);
                focus_later(CREATE_KEY);
            }
        };

        let reveal_created = {
            let session = session.clone();
            move || {
                session.act(KeysAction::KeyCreated);
                focus_later(SECRET_COPY);
            }
        };

        let submit = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                let current = session.state();
                let after = reducer(&current, &KeysAction::CreateSubmitted);
                session.act(KeysAction::CreateSubmitted);
                if after.status != CreateStatus::Creating {
                    focus_later(KEY_NAME);
                    return;
                }
                timeouts.schedule(reveal_created, CREATE_MS);
            }
        };

        let copy = {
            let session = session.clone();
            move |_: ()| {
                let current = session.state();
                let Some(value) = secret_value_of(&current) else {
                    return;
                };
                spawn({
                    let session = session.clone();
                    async move {
                        let has_written = write_text(value).await;
                        if !has_written {
                            session.act(KeysAction::CopyFailed);
                            return;
                        }
                        session.act(KeysAction::SecretCopied);
                    }
                });
            }
        };

        let hide = {
            let session = session.clone();
            move |_: ()| {
                let current = session.state();
                let key_id = secret_key_id_of(&current);
                session.act(KeysAction::SecretHidden);
                if let Some(key_id) = key_id {
                    let selector = row_toggle_of(&key_id);
                    focus_later(&selector);
                }
            }
        };

        let toggle = {
            let session = session.clone();
            move |id: String| session.act(KeysAction::RowToggled { id })
        };

        let revoke = {
            let session = session.clone();
            move |id: String| {
                let current = session.state();
                let target = focus_after_revoke_of(&current.keys, &id);
                session.act(KeysAction::Revoked { id });
                focus_later(&target);
            }
        };

        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };

        ClockGate::new().is_active(session.is_in_view()).child(
            SettingsFrame::new()
                .probe(session.probe())
                .title("API keys")
                .line(frame_line)
                .aside(
                    ReplayButton::new()
                        .is_shown(can_replay)
                        .on_replay(replay)
                        .label("Replay")
                        .into_any_element(),
                )
                .child(
                    SettingsSection::new()
                        .title("Keys")
                        .line(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_1p5()
                                        .gap_y_1()
                                        .tabular(),
                                )
                                .child(
                                    html::inline()
                                        .child(MotionNumber::new().value(count_value))
                                        .child(format!(" {keys_word}")),
                                )
                                .child(div().look(Look::new()).data("aria-hidden", true).child("·"))
                                .child(
                                    html::inline()
                                        .child(
                                            MotionNumber::new()
                                                .value(total_spend)
                                                .format(MONEY_FORMAT),
                                        )
                                        .child(" this month"),
                                )
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Illustrative"),
                                )
                                .into_any_element(),
                        )
                        .action(
                            Button::new()
                                .look(create_look)
                                .r#type("button")
                                .data("create-key", true)
                                .disabled(is_create_disabled)
                                .focusable_when_disabled(true)
                                .on_click(open_create)
                                .child(PlusIcon::new())
                                .child("Create key")
                                .into_any_element(),
                        )
                        .child(
                            div()
                                .look(own_surface_look)
                                .child(
                                    CreateSlot::new(state.clone())
                                        .pressed(pressed)
                                        .on_action(move |action: KeysAction| session.act(action))
                                        .on_submit(submit)
                                        .on_close(close_create)
                                        .on_copy(copy)
                                        .on_hide(hide),
                                )
                                .child(
                                    KeyList::new(state.keys.clone())
                                        .open_id(state.open_id.clone())
                                        .pressed(pressed)
                                        .demo_holding_id(demo_holding_id)
                                        .on_toggle(toggle)
                                        .on_revoke(revoke),
                                )
                                .when(shows_empty, |parent| parent.child(EmptyKeys::new())),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(footnote),
                )
                .child(LiveRegion::new().message(message)),
        )
    }
}
