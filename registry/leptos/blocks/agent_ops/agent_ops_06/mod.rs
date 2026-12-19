pub mod data;
pub mod endpoint_detail;
pub mod endpoint_list;
pub mod inspector;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::Endpoint;
use self::endpoint_detail::EndpointDetail;
use self::endpoint_list::{EndpointList, health_word_of, short_url_of};
use self::session::{RETRY_MS, WebhookAction, WebhookState, endpoint_of, health_of, session};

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

fn announcement_of(state: &WebhookState) -> String {
    let endpoint = endpoint_of(state, &state.selected_id);
    let health = health_of(state, &endpoint.id);
    let short_url = short_url_of(&endpoint.url);
    let word = health_word_of(health);
    format!("{short_url}: {word}")
}

fn selected_endpoint_of(state: &WebhookState) -> Endpoint {
    let endpoint = endpoint_of(state, &state.selected_id);
    endpoint.clone()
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

/// Focus follows a person's action once the next frame has drawn its
/// target.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// The webhooks page of an agent platform: endpoints with their health, a
/// failed delivery inspected and retried, a signing secret, and a new
/// endpoint added.
#[component]
pub fn AgentOps06() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let endpoint = Memo::new(move |_| state.with(selected_endpoint_of));
    let is_detail_open = Memo::new(move |_| state.with(|state| state.is_detail_open));
    let message = Signal::derive(move || {
        let announcement = state.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let list_class = move || cn(&[LIST_COLUMN, list_visibility_of(is_detail_open.get())]);
    let detail_class = move || cn(&[DETAIL_COLUMN, detail_visibility_of(is_detail_open.get())]);
    let select = Callback::new(move |id: String| {
        act.run(WebhookAction::Selected(id));
        focus_later(node_ref, String::from("[data-back]"));
    });
    let back = Callback::new(move |_: ()| {
        let selected_id = state.with_untracked(|state| state.selected_id.clone());
        act.run(WebhookAction::Back);
        let selector = format!("[data-endpoint=\"{selected_id}\"]");
        focus_later(node_ref, selector);
    });
    let retry = Callback::new(move |id: &'static str| {
        act.run(WebhookAction::Retry(id));
        let retried = move || act.run(WebhookAction::Retried(id));
        timeouts.schedule(retried, u64::from(RETRY_MS));
    });
    let open_form = Callback::new(move |_: ()| {
        act.run(WebhookAction::FormOpened);
        focus_later(node_ref, String::from("[data-form-first]"));
    });
    let close_form = Callback::new(move |_: ()| {
        act.run(WebhookAction::FormClosed);
        focus_later(node_ref, String::from("[data-add-endpoint]"));
    });

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:p-8 @4xl:flex-row @4xl:items-start @4xl:gap-6">
                    <div class=list_class>
                        <EndpointList
                            state=state
                            pressed=pressed
                            on_action=act
                            on_select=select
                            on_open_form=open_form
                            on_close_form=close_form
                        />
                        <div class="flex h-9 items-end">
                            <ReplayButton
                                is_shown=can_replay
                                on_replay=session.restart
                                label="Replay the retry"
                            />
                        </div>
                    </div>
                    <div class=detail_class>
                        <EndpointDetail
                            endpoint=endpoint
                            state=state
                            pressed=pressed
                            on_action=act
                            on_back=back
                            on_retry=retry
                        />
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
