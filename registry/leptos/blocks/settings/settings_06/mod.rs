pub mod data;
pub mod license_card;
pub mod session;
pub mod settings_frame;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::clipboard::write_text;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{LICENSES, License, LicenseId, WORKSPACE_NAME};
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

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// License keys for the workspace: each key hidden in the middle until shown, copied in one press,
/// and regenerated only after a confirm, after which the machines come back one by one.
#[component]
pub fn Settings06() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let root = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let is_demonstrating = is_autoplaying.get();
        spoken_unless(is_demonstrating, &spoken).to_string()
    });
    let can_replay = Signal::derive(move || {
        let finished = is_finished.get();
        let autoplaying = is_autoplaying.get();
        finished && !autoplaying
    });
    let frame_line = format!(
        "The keys that unlock the Tidewell apps {WORKSPACE_NAME} pays for. Show one again whenever you need it."
    );

    let reveal = Callback::new(move |id: LicenseId| act.run(LicenseAction::RevealToggled { id }));

    let copy = Callback::new(move |license: License| {
        let text = key_text_of(&license.groups);
        let id = license.id;
        spawn_local(async move {
            let has_written = write_text(&text).await;
            if !has_written {
                act.run(LicenseAction::CopyFailed);
                return;
            }
            act.run(LicenseAction::Copied { id });
            timeouts.schedule(move || act.run(LicenseAction::CopyFaded), COPIED_MS);
        });
    });

    let toggle_regenerate = Callback::new(move |id: LicenseId| {
        let action = LicenseAction::RegenerateToggled { id };
        let after = state.with_untracked(|state| reducer(state, &action));
        act.run(action);
        if after.confirming_id == Some(id) {
            focus_later(root, keep_key_of(id));
        }
    });

    let keep = Callback::new(move |()| {
        let id = state.with_untracked(|state| state.confirming_id);
        act.run(LicenseAction::RegenerateCancelled);
        if let Some(id) = id {
            focus_later(root, regenerate_of(id));
        }
    });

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
            timeouts.schedule(move || act.run(action), wait);
        }
    };

    let confirm = Callback::new(move |id: LicenseId| {
        let found = state.with_untracked(|state| license_of(state, id));
        let Some(license) = found else {
            return;
        };
        let made = state.with_untracked(|state| state.made.of(id));
        let round = made + 1;
        act.run(LicenseAction::RegenerateConfirmed { id });
        focus_later(root, regenerate_of(id));
        let issue = move || {
            act.run(LicenseAction::Regenerated { id });
            bring_machines_back(id, license.used, round);
        };
        timeouts.schedule(issue, REGENERATE_MS);
    });

    // A key on its way belongs to the round it was asked for in.
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });

    let section_line = move || {
        view! {
            <span class="flex flex-wrap items-center gap-x-1.5 gap-y-1">
                "Sample keys with DEMO in them: they unlock nothing"
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </span>
        }
    };

    let cards = LICENSES.into_iter().map(move |start| {
        view! {
            <LicenseCard
                start=start
                state=state
                pressed=pressed
                on_reveal=reveal
                on_copy=copy
                on_regenerate=toggle_regenerate
                on_keep=keep
                on_confirm=confirm
            />
        }
    });

    view! {
        <ClockGate is_active=session.is_in_view>
            <SettingsFrame
                node_ref=root
                title="License keys"
                line=frame_line
                aside=move || view! { <ReplayButton is_shown=can_replay on_replay=replay label="Replay" /> }
            >
                <SettingsSection title="Your licenses" line=section_line>
                    <div class="grid items-start gap-4 @3xl:grid-cols-2">{cards.collect_view()}</div>
                </SettingsSection>
                <LiveRegion message=message />
            </SettingsFrame>
        </ClockGate>
    }
}
