pub mod consent_banner;
pub mod data;
pub mod preferences_dialog;
pub mod session;
pub mod site_page;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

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

fn root_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .container()
        .relative()
        .flex()
        .h(vh(100.0))
        .min_h(rems(34.0))
        .w_full()
        .flex_col()
        .overflow_hidden()
}

fn guide_look() -> Look {
    Look::new()
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

const SETTINGS: &str = "[data-cookie-settings]";

const CUSTOMIZE: &str = "[data-customize]";

const DIALOG_TITLE: &str = "[data-dialog-title]";

fn return_focus_of(has_choice: bool) -> &'static str {
    if has_choice {
        return SETTINGS;
    }
    CUSTOMIZE
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct Legal02 {
    key: Key,
}

component!(Legal02);
ndekoui_gpui::default_new!(Legal02);

#[allow(dead_code)]
impl Legal02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Legal02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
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
        let decide = {
            let session = session.clone();
            move |action: ConsentAction| {
                session.act(action);
                focus_later(SETTINGS);
            }
        };
        let open_dialog = {
            let session = session.clone();
            move |()| {
                session.act(ConsentAction::DialogOpened);
                focus_later(DIALOG_TITLE);
            }
        };
        let close_dialog = {
            let session = session.clone();
            move |()| {
                let consent = session.state().consent;
                let had_choice = consent.is_some();
                session.act(ConsentAction::DialogClosed);
                focus_later(return_focus_of(had_choice));
            }
        };
        let switch_category = {
            let session = session.clone();
            move |(id, is_on): (OptionalCategoryId, bool)| {
                session.act(ConsentAction::CategorySwitched { id, is_on });
            }
        };
        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(root_look())
                .child(
                    html::tag()
                        .look(Look::new().flex().min_h_0().flex_1().flex_col())
                        .inert(page_inert.is_some())
                        .child(
                            html::tag()
                                .look(guide_look())
                                .role(Role::Region)
                                .aria_label(guide_label)
                                .tabindex(0)
                                .child(
                                    SitePage::new().aside(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay")
                                            .into_any_element(),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .pointer_events_none()
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .bottom_0()
                                        .z(20)
                                        .flex()
                                        .justify_center()
                                        .p_4(),
                                )
                                .child(
                                    ConsentBanner::new()
                                        .is_shown(is_banner_shown)
                                        .when_some(pressed, |parent, pressed| {
                                            parent.pressed(pressed)
                                        })
                                        .on_reject_all({
                                            let decide = decide.clone();
                                            move |()| decide(ConsentAction::RejectedAll)
                                        })
                                        .on_accept_all({
                                            let decide = decide.clone();
                                            move |()| decide(ConsentAction::AcceptedAll)
                                        })
                                        .on_customize(open_dialog),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .pointer_events_none()
                                        .absolute()
                                        .left_0()
                                        .bottom_0()
                                        .z(20)
                                        .p_3(),
                                )
                                .child(
                                    SettingsLink::new()
                                        .is_shown(has_choice)
                                        .is_pressed(is_settings_pressed)
                                        .on_open(open_dialog),
                                ),
                        ),
                )
                .child(
                    PreferencesDialog::new(state.draft)
                        .is_open(state.is_dialog_open)
                        .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                        .on_switch(switch_category)
                        .on_accept_all({
                            let decide = decide.clone();
                            move |()| decide(ConsentAction::AcceptedAll)
                        })
                        .on_reject_all({
                            let decide = decide.clone();
                            move |()| decide(ConsentAction::RejectedAll)
                        })
                        .on_save(move |()| decide(ConsentAction::ChoicesSaved))
                        .on_close(close_dialog),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}
