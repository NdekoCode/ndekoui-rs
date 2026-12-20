pub mod data;
pub mod license_card;
pub mod session;
pub mod settings_frame;

use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;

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

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the selector of what it focuses.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Focuses what the selector finds in the block once the page has drawn it. A script moves the
/// focus, since Dioxus desktop and mobile run Rust outside the page.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  const target = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`);
  target?.focus();
});
"#;

fn keep_key_of(id: LicenseId) -> String {
    format!("[data-keep-key=\"{}\"]", id.value())
}

fn regenerate_of(id: LicenseId) -> String {
    format!("[data-regenerate=\"{}\"]", id.value())
}

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let source = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = source.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

/// License keys for the workspace: each key hidden in the middle until shown, copied in one press,
/// and regenerated only after a confirm, after which the machines come back one by one.
#[component]
pub fn Settings06() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let frame_line = format!(
        "The keys that unlock the Tidewell apps {WORKSPACE_NAME} pays for. Show one again whenever you need it."
    );

    let reveal = move |id: LicenseId| session.act(LicenseAction::RevealToggled { id });

    let copy = move |license: License| {
        let text = key_text_of(&license.groups);
        let id = license.id;
        spawn(async move {
            let has_written = write_text(text).await;
            if !has_written {
                session.act(LicenseAction::CopyFailed);
                return;
            }
            session.act(LicenseAction::Copied { id });
            timeouts.schedule(move || session.act(LicenseAction::CopyFaded), COPIED_MS);
        });
    };

    let toggle_regenerate = move |id: LicenseId| {
        let current = session.state();
        let action = LicenseAction::RegenerateToggled { id };
        let after = reducer(&current, &action);
        session.act(action);
        if after.confirming_id == Some(id) {
            let selector = keep_key_of(id);
            focus_later(session.mark(), &selector);
        }
    };

    let keep = move |_: ()| {
        let id = session.state().confirming_id;
        session.act(LicenseAction::RegenerateCancelled);
        if let Some(id) = id {
            let selector = regenerate_of(id);
            focus_later(session.mark(), &selector);
        }
    };

    // The machines that held the old key come back one after another with the new one.
    let bring_machines_back = move |id: LicenseId, used: u32, round: u32| {
        let returns = returns_of(used);
        let mut wait = 0;
        for (count, gap) in returns.into_iter().zip(RETURN_GAPS_MS) {
            wait += gap;
            let action = LicenseAction::Activated {
                id,
                used: count,
                round,
            };
            timeouts.schedule(move || session.act(action), wait);
        }
    };

    let confirm = move |id: LicenseId| {
        let current = session.state();
        let Some(license) = license_of(&current, id) else {
            return;
        };
        let made = current.made.of(id);
        let round = made + 1;
        session.act(LicenseAction::RegenerateConfirmed { id });
        let selector = regenerate_of(id);
        focus_later(session.mark(), &selector);
        let issue = move || {
            session.act(LicenseAction::Regenerated { id });
            bring_machines_back(id, license.used, round);
        };
        timeouts.schedule(issue, REGENERATE_MS);
    };

    // A key on its way belongs to the round it was asked for in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            SettingsFrame {
                mark: session.mark(),
                on_mounted: move |event| session.on_mounted(event),
                title: "License keys",
                line: frame_line,
                aside: rsx! {
                    ReplayButton { is_shown: can_replay, on_replay: replay, label: "Replay" }
                },
                SettingsSection {
                    title: "Your licenses",
                    line: rsx! {
                        span { class: "flex flex-wrap items-center gap-x-1.5 gap-y-1",
                            "Sample keys with DEMO in them: they unlock nothing"
                            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                        }
                    },
                    div { class: "grid items-start gap-4 @3xl:grid-cols-2",
                        for license in state.licenses {
                            LicenseCard {
                                key: "{license.product}",
                                license,
                                state: state.clone(),
                                pressed,
                                on_reveal: reveal,
                                on_copy: copy,
                                on_regenerate: toggle_regenerate,
                                on_keep: keep,
                                on_confirm: confirm,
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
