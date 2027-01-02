pub mod data;
pub mod server_stack;
pub mod session;

use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{ArrowRightIcon, ArrowUpRightIcon, CheckIcon, CopyIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{Session, SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{ERROR_ID, INCIDENT, SITE};
use self::server_stack::ServerStack;
use self::session::{
    LOOP_AFTER_MS, LoadStatus, RETRY_MS, ServerAction, ServerState, initial, reducer, resting,
    script,
};

const COPIED_FOR_MS: u64 = 1600;

const RETRY: &str = "[data-retry]";

const CONTINUE: &str = "[data-continue]";

type ServerSession = Session<ServerState, ServerAction>;

fn home_link_look() -> Look {
    let link = Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD);
    cn([link, focus_ring()])
}

fn text_link_look() -> Look {
    let link = Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline());
    cn([link, focus_ring()])
}

fn small_text_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn panel_row_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
}

fn lead_look(has_changed: bool) -> Look {
    let lead = Look::new()
        .text_color(theme().muted_foreground)
        .text_sm()
        .line_height(rems(1.25));
    if !has_changed {
        return lead;
    }
    lead.transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Retry,
    Dashboard,
    Continue,
}

const fn retry_state_of(status: LoadStatus) -> MorphState {
    match status {
        LoadStatus::Error => MorphState::Idle,
        LoadStatus::Retrying => MorphState::Busy,
        LoadStatus::Recovered => MorphState::Done,
    }
}

fn retry_labels() -> MorphLabels {
    MorphLabels::new("Try again", "Retrying", "Loaded")
}

fn title_of(state: &ServerState) -> &'static str {
    if state.status == LoadStatus::Recovered {
        return "Back on track";
    }
    if state.failures > 0 {
        return "Still not working";
    }
    "Something went wrong"
}

fn lead_of(state: &ServerState) -> &'static str {
    if state.status == LoadStatus::Recovered {
        return "The page loaded this time. Nothing you entered was lost.";
    }
    if state.failures > 0 {
        return "We tried again and got the same error. Our team has the details, and the ID below helps support find them.";
    }
    "Your invoices are safe. We could not load this page, and our team has been told."
}

fn code_line_of(state: &ServerState) -> String {
    if state.status == LoadStatus::Recovered {
        return "Loaded".to_string();
    }
    let tries = state.attempts + 1;
    if tries == 1 {
        return "Error 500".to_string();
    }
    format!("Error 500 · tried {tries} times")
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy the error ID"
}

fn actions_of(is_recovered: bool) -> Vec<Action> {
    if is_recovered {
        return vec![Action::Continue];
    }
    vec![Action::Retry, Action::Dashboard]
}

#[track_caller]
fn use_has_changed(window: &mut Window, cx: &mut App, value: &'static str) -> bool {
    let first_value = use_hook(window, cx, || value);
    let has_changed = use_hook(window, cx, || CopyValue::new(false));
    let is_other = value != first_value;
    if is_other {
        has_changed.set(true);
    }
    has_changed.get()
}

#[track_caller]
fn use_nudge_on_failure(window: &mut Window, cx: &mut App, failures: i32, row_name: &str) {
    let is_still = prefers_reduced_motion(cx);
    let seen_failures = use_hook(window, cx, || CopyValue::new(failures));
    let row_name = row_name.to_string();
    use_reactive_effect(window, cx, failures, move |count| {
        let seen = seen_failures.get();
        seen_failures.set(count);
        let is_new_failure = count > seen;
        let should_nudge = is_new_failure && !is_still;
        if should_nudge {
            page::shake(&row_name);
        }
    });
}

fn answer_retry(session: &ServerSession, attempt: i32) {
    let had_focus = page::has_focus_inside(RETRY);
    session.act(ServerAction::Answered { attempt });
    if had_focus {
        page::focus_on(CONTINUE);
    }
}

fn copy_glyph_of(is_copied: bool) -> AnyElement {
    let look = Look::new().size_3p5();
    if is_copied {
        return CheckIcon::new().look(look).into_any_element();
    }
    CopyIcon::new().look(look).into_any_element()
}

fn copy_id_button(is_copied: bool, is_pressed: bool, on_copy: impl Fn() + 'static) -> Button {
    let quiet = Look::new().text_color(theme().muted_foreground);
    Button::new()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .aria_label(copy_label_of(is_copied))
        .on_click(move |_| on_copy())
        .look(cn([quiet, pressed_quiet_of(is_pressed)]))
        .child(
            Swap::new()
                .swap_key(is_copied.to_string())
                .content(move || copy_glyph_of(is_copied)),
        )
}

struct ActionSlot {
    key: Key,
    action: Action,
    presence: PresenceRow,
    motion: PresenceMotion,
    status: LoadStatus,
    is_retry_pressed: bool,
    on_retry: Callback<()>,
}

component!(ActionSlot);

impl ActionSlot {
    fn content(&self) -> AnyElement {
        match self.action {
            Action::Retry => {
                let on_retry = self.on_retry.clone();
                MorphButton::new()
                    .size(ButtonSize::Lg)
                    .data("retry", true)
                    .state(retry_state_of(self.status))
                    .labels(retry_labels())
                    .on_click(move |_| on_retry.call(()))
                    .look(pressed_solid_of(self.is_retry_pressed))
                    .into_any_element()
            }
            Action::Dashboard => Button::new()
                .size(ButtonSize::Lg)
                .variant(ButtonVariant::Outline)
                .href(SITE.home_href)
                .child("Go to dashboard")
                .into_any_element(),
            Action::Continue => Button::new()
                .size(ButtonSize::Lg)
                .href(SITE.continue_href)
                .data("continue", true)
                .child("Continue to invoices")
                .child(ArrowRightIcon::new())
                .into_any_element(),
        }
    }
}

impl RenderOnce for ActionSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence.clone(), self.motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(self.content())
            .carried(presence)
    }
}

fn header(session: &ServerSession, can_replay: bool) -> impl IntoElement {
    let restart = {
        let session = session.clone();
        move |()| session.restart()
    };
    div()
        .look(
            Look::new()
                .flex()
                .min_h_16()
                .items_center()
                .gap_3()
                .px_4()
                .at_container(px(672.0), |look| look.px_8()),
        )
        .child(
            html::anchor()
                .look(home_link_look())
                .href(SITE.home_href)
                .child(CompanyMark::new().seed(SITE.name).size(CompanyMarkSize::Lg))
                .child(SITE.name),
        )
        .child(div().look(Look::new().flex_1()))
        .child(
            ReplayButton::new()
                .is_shown(can_replay)
                .on_replay(restart)
                .label("Replay"),
        )
}

fn incident_row() -> impl IntoElement {
    let dot = Look::new()
        .bg(theme().warning)
        .size_2()
        .flex_shrink_0()
        .rounded_full();
    let link = cn([
        text_link_look(),
        Look::new()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .text_xs()
            .line_height(rems(1.0)),
    ]);
    div()
        .look(panel_row_look())
        .child(div().look(dot).data("aria-hidden", true))
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(INCIDENT.service),
                )
                .child(
                    div()
                        .look(small_text_look().truncate())
                        .child(INCIDENT.note),
                ),
        )
        .child(
            html::anchor()
                .look(link)
                .href(SITE.status_href)
                .child("Status page")
                .child(ArrowUpRightIcon::new().look(Look::new().size_3p5())),
        )
}

fn error_id_row(copy_button: Button) -> impl IntoElement {
    div()
        .look(panel_row_look().bg(theme().foreground.opacity(0.03)))
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                .child(div().look(small_text_look()).child("Error ID"))
                .child(
                    div()
                        .look(Look::new().truncate().font_family(MONO).text_size(px(13.0)))
                        .child(ERROR_ID),
                ),
        )
        .child(copy_button)
}

fn support_line() -> impl IntoElement {
    html::inline()
        .look(small_text_look().px_2p5().pt_1p5().pb_1())
        .child("If it keeps happening, send this ID to ")
        .child(
            html::anchor()
                .look(text_link_look())
                .href(SITE.support_href)
                .child(SITE.support_address),
        )
        .child(".")
}

pub struct ErrorPages02 {
    key: Key,
}

component!(ErrorPages02);
ndekoui_gpui::default_new!(ErrorPages02);

impl ErrorPages02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ErrorPages02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let actions_name = format!("{}-actions", use_id(window, cx));
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let is_retrying = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().status == LoadStatus::Retrying
        });
        let attempts = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().attempts
        });
        let is_copied = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().is_copied
        });
        use_nudge_on_failure(window, cx, state.failures, &actions_name);
        let title = title_of(&state);
        let has_title_changed = use_has_changed(window, cx, title);
        let is_recovered = state.status == LoadStatus::Recovered;
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let motion = rise_presence_of(prefers_reduced_motion(cx));
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                if !is_retrying() {
                    return;
                }
                let attempt = attempts();
                let session = session.clone();
                let answer = move || answer_retry(&session, attempt);
                let timer = start_timeout(answer, RETRY_MS);
                on_cleanup(move || timer.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                if !is_copied() {
                    return;
                }
                let session = session.clone();
                let reset = move || session.act(ServerAction::CopyReset);
                let timer = start_timeout(reset, COPIED_FOR_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let copy_id = {
            let session = session.clone();
            move || {
                let session = session.clone();
                spawn(async move {
                    let has_written = write_text(ERROR_ID.to_string()).await;
                    if has_written {
                        session.act(ServerAction::Copied);
                    }
                });
            }
        };
        let on_retry = {
            let session = session.clone();
            Callback::new(move |()| session.act(ServerAction::Retried))
        };
        let is_retry_pressed = pressed == Some("retry");
        let is_copy_pressed = pressed == Some("copy");
        let actions = actions_of(is_recovered);
        let slots = use_presence_list(
            window,
            cx,
            &actions,
            |action: &Action| *action,
            PresenceMode::PopLayout,
        );
        let slots = slots.rows().into_iter().map(|row| {
            let slot = ActionSlot {
                key: Key::here(),
                action: row.item,
                presence: row.presence,
                motion,
                status: state.status,
                is_retry_pressed,
                on_retry: on_retry.clone(),
            };
            slot.key(format!("{:?}", row.key))
        });
        let title_block = div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .text_center(),
            )
            .child(
                div()
                    .look(small_text_look().tabular())
                    .child(code_line_of(&state)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .at_container(px(384.0), |look| {
                                look.text_3xl().line_height(rems(2.25))
                            }),
                    )
                    .role(Role::Heading)
                    .child(WordRoll::new().text(title)),
            )
            .child(
                div()
                    .id(title)
                    .look(lead_look(has_title_changed))
                    .child(lead_of(&state)),
            );
        let panel = Fold::new()
            .open(!is_recovered)
            .look(Look::new().w_full())
            .child(
                div()
                    .look(panel_look())
                    .child(incident_row())
                    .child(error_id_row(copy_id_button(
                        state.is_copied,
                        is_copy_pressed,
                        copy_id,
                    )))
                    .child(support_line()),
            );
        let page_look = Look::new()
            .bg(theme().background)
            .text_color(theme().foreground)
            .container()
            .flex()
            .min_h(kept.min_height().max(vh(100.0)))
            .w_full()
            .flex_col();
        let main_look = Look::new()
            .flex()
            .flex_1()
            .flex_col()
            .items_center()
            .px_4()
            .pt_6()
            .pb_16()
            .at_container(px(672.0), |look| look.pt_12());

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(page_look)
                .child(header(&session, can_replay))
                .child(
                    div().look(main_look).role(Role::Main).child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .max_w(rems(28.0))
                                    .flex_col()
                                    .items_center()
                                    .gap_7(),
                            )
                            .child(ServerStack::new(state.status))
                            .child(title_block)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_center()
                                            .gap_2(),
                                    )
                                    .children(slots)
                                    .carried(page::shaken(actions_name)),
                            )
                            .child(panel),
                    ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe())
                .child(kept.probe()),
        )
    }
}
