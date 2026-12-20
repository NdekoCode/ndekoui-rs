pub mod consent_banner;
pub mod data;
pub mod preferences_dialog;
pub mod session;
pub mod site_page;

use dioxus::prelude::*;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::consent_banner::{ConsentBanner, SettingsLink};
use self::data::{OptionalCategoryId, SITE_NAME};
use self::preferences_dialog::{PreferencesDialog, inert_of};
use self::session::{ConsentAction, LOOP_AFTER_MS, initial, reducer, resting, script};
use self::site_page::SitePage;

const ROOT: &str = "bg-background text-foreground @container relative isolate flex h-dvh min-h-[34rem] w-full flex-col overflow-hidden";

const GUIDE: &str = "focus-visible:ring-ring/25 min-h-0 flex-1 overflow-y-auto outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const SETTINGS: &str = "[data-cookie-settings]";

const CUSTOMIZE: &str = "[data-customize]";

const DIALOG_TITLE: &str = "[data-dialog-title]";

/// Where `FOCUS_LATER` takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where `FOCUS_LATER` takes the selector of the element to focus.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Puts the focus, on the next frame, on the element the selector finds in the block. A script
/// moves the focus, since Dioxus desktop and mobile run Rust outside the webview.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`)?.focus();
});
"#;

/// Once a choice exists the banner is gone, so the focus goes back to the way to it.
fn return_focus_of(has_choice: bool) -> &'static str {
    if has_choice {
        return SETTINGS;
    }
    CUSTOMIZE
}

/// Puts the focus, on the next frame, on the element `selector` finds in the block.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let with_mark = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = with_mark.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

/// A consent banner on a page it never covers: rejecting takes one press, as accepting does,
/// and Customize opens a dialog with a switch for each kind of cookie. Once a choice is saved,
/// Cookie settings at the foot of the page leads back to it.
#[component]
pub fn Legal02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let has_choice = state.consent.is_some();
    let is_banner_shown = !has_choice;
    let is_settings_pressed = pressed == Some("settings");
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let page_inert = inert_of(state.is_dialog_open);
    let guide_label = format!("{SITE_NAME} guide");
    // Every choice saves a consent, so the focus goes to the way back to it.
    let decide = move |action: ConsentAction| {
        session.act(action);
        focus_later(session.mark(), SETTINGS);
    };
    let open_dialog = move |()| {
        session.act(ConsentAction::DialogOpened);
        focus_later(session.mark(), DIALOG_TITLE);
    };
    let close_dialog = move |()| {
        let consent = session.state().consent;
        let had_choice = consent.is_some();
        session.act(ConsentAction::DialogClosed);
        focus_later(session.mark(), return_focus_of(had_choice));
    };
    let switch_category = move |(id, is_on): (OptionalCategoryId, bool)| {
        session.act(ConsentAction::CategorySwitched { id, is_on });
    };
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: ROOT,
                div { inert: page_inert, class: "flex min-h-0 flex-1 flex-col",
                    div {
                        role: "region",
                        aria_label: guide_label,
                        tabindex: "0",
                        class: GUIDE,
                        SitePage {
                            aside: rsx! {
                                ReplayButton {
                                    is_shown: can_replay,
                                    on_replay: move |_| session.restart(),
                                    label: "Replay",
                                }
                            },
                        }
                    }
                    div { class: "pointer-events-none absolute inset-x-0 bottom-0 z-20 flex justify-center p-4",
                        ConsentBanner {
                            is_shown: is_banner_shown,
                            pressed,
                            on_reject_all: move |()| decide(ConsentAction::RejectedAll),
                            on_accept_all: move |()| decide(ConsentAction::AcceptedAll),
                            on_customize: open_dialog,
                        }
                    }
                    div { class: "pointer-events-none absolute start-0 bottom-0 z-20 p-3",
                        SettingsLink {
                            is_shown: has_choice,
                            is_pressed: is_settings_pressed,
                            on_open: open_dialog,
                        }
                    }
                }
                PreferencesDialog {
                    is_open: state.is_dialog_open,
                    draft: state.draft,
                    pressed,
                    on_switch: switch_category,
                    on_accept_all: move |()| decide(ConsentAction::AcceptedAll),
                    on_reject_all: move |()| decide(ConsentAction::RejectedAll),
                    on_save: move |()| decide(ConsentAction::ChoicesSaved),
                    on_close: close_dialog,
                }
                LiveRegion { message }
            }
        }
    }
}
