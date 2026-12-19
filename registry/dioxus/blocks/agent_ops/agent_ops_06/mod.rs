pub mod data;
pub mod endpoint_detail;
pub mod endpoint_list;
pub mod inspector;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::endpoint_detail::EndpointDetail;
use self::endpoint_list::{EndpointList, health_word_of, short_url_of};
use self::session::{RETRY_MS, WebhookAction, endpoint_of, health_of, session};

/// Focus follows a person's action once the next frame has drawn its
/// target.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

const LIST_COLUMN: &str =
    "transition-opacity duration-200 @4xl:block @4xl:w-[24rem] @4xl:shrink-0 starting:opacity-0";

const DETAIL_COLUMN: &str = "min-w-0 flex-1 @4xl:block";

/// On a phone one view shows at a time; a wide block always shows both.
fn list_visibility_of(is_detail_open: bool) -> &'static str {
    if is_detail_open {
        return "hidden";
    }
    "block"
}

fn detail_visibility_of(is_detail_open: bool) -> &'static str {
    if is_detail_open {
        return "block";
    }
    "hidden"
}

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// The webhooks page of an agent platform: endpoints with their health, a
/// failed delivery inspected and retried, a signing secret, and a new
/// endpoint added.
#[component]
pub fn AgentOps06() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let selected = endpoint_of(&state, &state.selected_id);
    let endpoint = selected.clone();
    let health = health_of(&state, &endpoint.id);
    let short_url = short_url_of(&endpoint.url);
    let health_word = health_word_of(health);
    let announcement = format!("{short_url}: {health_word}");
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let list_class = cn(&[LIST_COLUMN, list_visibility_of(state.is_detail_open)]);
    let detail_class = cn(&[DETAIL_COLUMN, detail_visibility_of(state.is_detail_open)]);
    let selected_id = state.selected_id.clone();
    let act = move |action: WebhookAction| session.act(action);
    let select = move |id: String| {
        session.act(WebhookAction::Selected(id));
        focus_later(session.mark(), "[data-back]");
    };
    let back = move |_: ()| {
        session.act(WebhookAction::Back);
        let selector = format!("[data-endpoint=\"{selected_id}\"]");
        focus_later(session.mark(), &selector);
    };
    let retry = move |id: &'static str| {
        session.act(WebhookAction::Retry(id));
        let retried = move || session.act(WebhookAction::Retried(id));
        timeouts.schedule(retried, u64::from(RETRY_MS));
    };
    let open_form = move |_: ()| {
        session.act(WebhookAction::FormOpened);
        focus_later(session.mark(), "[data-form-first]");
    };
    let close_form = move |_: ()| {
        session.act(WebhookAction::FormClosed);
        focus_later(session.mark(), "[data-add-endpoint]");
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:p-8 @4xl:flex-row @4xl:items-start @4xl:gap-6",
                    div { class: list_class,
                        EndpointList {
                            state: state.clone(),
                            pressed,
                            on_action: act,
                            on_select: select,
                            on_open_form: open_form,
                            on_close_form: close_form,
                        }
                        div { class: "flex h-9 items-end",
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                                label: "Replay the retry",
                            }
                        }
                    }
                    div { class: detail_class,
                        EndpointDetail {
                            endpoint,
                            state,
                            pressed,
                            on_action: act,
                            on_back: back,
                            on_retry: retry,
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
