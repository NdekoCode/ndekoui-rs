pub mod consent_banner;
pub mod data;
pub mod preferences_dialog;
pub mod session;
pub mod site_page;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::consent_banner::{ConsentBanner, SettingsLink};
use self::data::{OptionalCategoryId, SITE_NAME};
use self::preferences_dialog::PreferencesDialog;
use self::session::{ConsentAction, LOOP_AFTER_MS, initial, reducer, resting, script};
use self::site_page::SitePage;

const ROOT: &str = "bg-background text-foreground @container relative isolate flex h-dvh min-h-[34rem] w-full flex-col overflow-hidden";

const GUIDE: &str = "focus-visible:ring-ring/25 min-h-0 flex-1 overflow-y-auto outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const SETTINGS: &str = "[data-cookie-settings]";

const CUSTOMIZE: &str = "[data-customize]";

const DIALOG_TITLE: &str = "[data-dialog-title]";

/// Once a choice exists the banner is gone, so the focus goes back to the way to it.
fn return_focus_of(has_choice: bool) -> &'static str {
    if has_choice {
        return SETTINGS;
    }
    CUSTOMIZE
}

/// Puts the focus, on the next frame, on the element `selector` finds in the block.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || {
        let Some(root) = root.get_untracked() else {
            return;
        };
        let found = root.query_selector(selector).ok().flatten();
        let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
        if let Some(target) = target {
            let _ = target.focus();
        }
    });
}

/// A consent banner on a page it never covers: rejecting takes one press, as accepting does,
/// and Customize opens a dialog with a switch for each kind of cookie. Once a choice is saved,
/// Cookie settings at the foot of the page leads back to it.
#[component]
pub fn Legal02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let pressed = session.pressed;
    let act = session.act;
    let root = session.node_ref;
    let has_choice = Memo::new(move |_| state.with(|state| state.consent.is_some()));
    let is_dialog_open = Memo::new(move |_| state.with(|state| state.is_dialog_open));
    let draft = Signal::derive(move || state.with(|state| state.draft));
    let is_banner_shown = Signal::derive(move || !has_choice.get());
    let is_settings_pressed = Signal::derive(move || pressed.get() == Some("settings"));
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let guide_label = format!("{SITE_NAME} guide");
    // Every choice saves a consent, so the focus goes to the way back to it.
    let decide = Callback::new(move |action: ConsentAction| {
        act.run(action);
        focus_later(root, SETTINGS);
    });
    let open_dialog = Callback::new(move |()| {
        act.run(ConsentAction::DialogOpened);
        focus_later(root, DIALOG_TITLE);
    });
    let close_dialog = Callback::new(move |()| {
        let had_choice = has_choice.get_untracked();
        act.run(ConsentAction::DialogClosed);
        focus_later(root, return_focus_of(had_choice));
    });
    let switch_category = Callback::new(move |(id, is_on): (OptionalCategoryId, bool)| {
        act.run(ConsentAction::CategorySwitched { id, is_on });
    });
    let accept_all = Callback::new(move |()| decide.run(ConsentAction::AcceptedAll));
    let reject_all = Callback::new(move |()| decide.run(ConsentAction::RejectedAll));
    let save = Callback::new(move |()| decide.run(ConsentAction::ChoicesSaved));
    let restart = session.restart;
    let replay = move || {
        view! { <ReplayButton is_shown=can_replay on_replay=restart label="Replay" /> }
    };
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let page = view! {
        <div inert=move || is_dialog_open.get() class="flex min-h-0 flex-1 flex-col">
            <div role="region" aria-label=guide_label tabindex="0" class=GUIDE>
                <SitePage aside=replay />
            </div>
            <div class="pointer-events-none absolute inset-x-0 bottom-0 z-20 flex justify-center p-4">
                <ConsentBanner
                    is_shown=is_banner_shown
                    pressed=pressed
                    on_reject_all=reject_all
                    on_accept_all=accept_all
                    on_customize=open_dialog
                />
            </div>
            <div class="pointer-events-none absolute start-0 bottom-0 z-20 p-3">
                <SettingsLink
                    is_shown=has_choice
                    is_pressed=is_settings_pressed
                    on_open=open_dialog
                />
            </div>
        </div>
    }
    .into_any();
    let dialog = view! {
        <PreferencesDialog
            is_open=is_dialog_open
            draft=draft
            pressed=pressed
            on_switch=switch_category
            on_accept_all=accept_all
            on_reject_all=reject_all
            on_save=save
            on_close=close_dialog
        />
    }
    .into_any();
    view! {
        <ClockGate is_active=session.is_in_view>
            <div node_ref=root class=ROOT>
                {page}
                {dialog}
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
