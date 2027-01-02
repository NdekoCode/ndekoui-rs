pub mod data;
pub mod license_card;
pub mod session;
pub mod settings_frame;

use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{License, LicenseId, WORKSPACE_NAME};
use self::license_card::LicenseCard;
use self::session::{
    COPIED_MS, LOOP_AFTER_MS, LicenseAction, REGENERATE_MS, RETURN_GAPS_MS, initial, key_text_of,
    license_of, reducer, resting, returns_of, script,
};
use self::settings_frame::{SettingsFrame, SettingsSection};

fn keep_key_of(id: LicenseId) -> String {
    format!("[data-keep-key=\"{}\"]", id.value())
}

fn regenerate_of(id: LicenseId) -> String {
    format!("[data-regenerate=\"{}\"]", id.value())
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct Settings06 {
    key: Key,
}

component!(Settings06);
ndekoui_gpui::default_new!(Settings06);

#[allow(dead_code)]
impl Settings06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings06 {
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
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let frame_line = format!(
            "The keys that unlock the Tidewell apps {WORKSPACE_NAME} pays for. Show one again whenever you need it."
        );

        let reveal = {
            let session = session.clone();
            move |id: LicenseId| session.act(LicenseAction::RevealToggled { id })
        };

        let copy = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |license: License| {
                let text = key_text_of(&license.groups);
                let id = license.id;
                spawn({
                    let session = session.clone();
                    let timeouts = timeouts.clone();
                    async move {
                        let has_written = write_text(text).await;
                        if !has_written {
                            session.act(LicenseAction::CopyFailed);
                            return;
                        }
                        session.act(LicenseAction::Copied { id });
                        timeouts.schedule(move || session.act(LicenseAction::CopyFaded), COPIED_MS);
                    }
                });
            }
        };

        let toggle_regenerate = {
            let session = session.clone();
            move |id: LicenseId| {
                let current = session.state();
                let action = LicenseAction::RegenerateToggled { id };
                let after = reducer(&current, &action);
                session.act(action);
                if after.confirming_id == Some(id) {
                    let selector = keep_key_of(id);
                    focus_later(&selector);
                }
            }
        };

        let keep = {
            let session = session.clone();
            move |_: ()| {
                let id = session.state().confirming_id;
                session.act(LicenseAction::RegenerateCancelled);
                if let Some(id) = id {
                    let selector = regenerate_of(id);
                    focus_later(&selector);
                }
            }
        };

        let bring_machines_back = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |id: LicenseId, used: u32, round: u32| {
                let returns = returns_of(used);
                let mut wait = 0;
                for (count, gap) in returns.into_iter().zip(RETURN_GAPS_MS) {
                    wait += gap;
                    let action = LicenseAction::Activated {
                        id,
                        used: count,
                        round,
                    };
                    timeouts.schedule(
                        {
                            let session = session.clone();
                            move || session.act(action)
                        },
                        wait,
                    );
                }
            }
        };

        let confirm = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |id: LicenseId| {
                let current = session.state();
                let Some(license) = license_of(&current, id) else {
                    return;
                };
                let made = current.made.of(id);
                let round = made + 1;
                session.act(LicenseAction::RegenerateConfirmed { id });
                let selector = regenerate_of(id);
                focus_later(&selector);
                let issue = {
                    let bring_machines_back = bring_machines_back.clone();
                    let session = session.clone();
                    move || {
                        session.act(LicenseAction::Regenerated { id });
                        bring_machines_back(id, license.used, round);
                    }
                };
                timeouts.schedule(issue, REGENERATE_MS);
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
                .title("License keys")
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
                        .title("Your licenses")
                        .line(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_1p5()
                                        .gap_y_1(),
                                )
                                .child("Sample keys with DEMO in them: they unlock nothing")
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Illustrative"),
                                )
                                .into_any_element(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .grid()
                                        .items_start()
                                        .gap_4()
                                        .at_container(px(768.0), |look| look.grid_cols(2)),
                                )
                                .children(state.licenses.into_iter().map(|license| {
                                    LicenseCard::new(license, state.clone())
                                        .key(license.product)
                                        .pressed(pressed)
                                        .on_reveal(reveal)
                                        .on_copy(copy)
                                        .on_regenerate(toggle_regenerate)
                                        .on_keep(keep)
                                        .on_confirm(confirm)
                                })),
                        ),
                )
                .child(LiveRegion::new().message(message)),
        )
    }
}
