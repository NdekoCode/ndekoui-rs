use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{
    DEMO_URL, Delivery, DeliveryStatus, Endpoint, EventName, FAILED_DELIVERY_ID, HOURS, HourBucket,
    NEW_SECRETS, RETRY_OK, deliveries, endpoints,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorTab {
    Payload,
    Headers,
}

impl InspectorTab {
    pub fn value(self) -> &'static str {
        match self {
            InspectorTab::Payload => "payload",
            InspectorTab::Headers => "headers",
        }
    }
}

/// The tab a tab value names.
pub fn tab_of(value: &str) -> Option<InspectorTab> {
    if value == InspectorTab::Payload.value() {
        return Some(InspectorTab::Payload);
    }
    if value == InspectorTab::Headers.value() {
        return Some(InspectorTab::Headers);
    }
    None
}

/// Rotated: the new secret is on screen, for the one time it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotateStatus {
    Idle,
    Asking,
    Rotated,
}

/// Created: the endpoint exists and its secret is on screen, for the one
/// time it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormPhase {
    Closed,
    Editing,
    Created,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormState {
    pub phase: FormPhase,
    pub url: String,
    pub events: Vec<EventName>,
    pub error: Option<&'static str>,
    /// The secret of the endpoint the form just created.
    pub secret: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebhookState {
    pub endpoints: Vec<Endpoint>,
    pub deliveries: Vec<Delivery>,
    pub selected_id: String,
    /// On a phone the detail replaces the list; a wide block shows both.
    pub is_detail_open: bool,
    pub open_delivery_id: Option<&'static str>,
    pub tab: InspectorTab,
    pub is_secret_shown: bool,
    pub rotate: RotateStatus,
    pub form: FormState,
    secrets_issued: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebhookAction {
    Selected(String),
    Back,
    DeliveryOpened(&'static str),
    Tab(InspectorTab),
    Retry(&'static str),
    Retried(&'static str),
    SecretToggled,
    RotateAsked,
    RotateCancelled,
    Rotated,
    RotateDone,
    FormOpened,
    FormClosed,
    UrlTyped(String),
    EventToggled(EventName),
    Created,
}

type Step = SessionStep<WebhookState, WebhookAction>;

fn closed_form() -> FormState {
    FormState {
        phase: FormPhase::Closed,
        url: String::new(),
        events: vec![EventName::RunCompleted],
        error: None,
        secret: None,
    }
}

fn initial() -> WebhookState {
    WebhookState {
        endpoints: endpoints(),
        deliveries: deliveries(),
        selected_id: String::from("calder"),
        is_detail_open: false,
        open_delivery_id: None,
        tab: InspectorTab::Payload,
        is_secret_shown: false,
        rotate: RotateStatus::Idle,
        form: closed_form(),
        secrets_issued: 0,
    }
}

/// The endpoint `id`, or the first one.
pub fn endpoint_of<'a>(state: &'a WebhookState, id: &str) -> &'a Endpoint {
    let found = state.endpoints.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&state.endpoints[0])
}

pub fn deliveries_of(state: &WebhookState, endpoint_id: &str) -> Vec<Delivery> {
    let all = state.deliveries.iter();
    let own = all.filter(|delivery| delivery.endpoint_id == endpoint_id);
    own.copied().collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Healthy,
    Retrying,
    Failing,
}

pub fn health_of(state: &WebhookState, endpoint_id: &str) -> Health {
    let deliveries = deliveries_of(state, endpoint_id);
    let has_failed = deliveries
        .iter()
        .any(|delivery| delivery.status == DeliveryStatus::Failed);
    if has_failed {
        return Health::Failing;
    }
    let has_pending = deliveries
        .iter()
        .any(|delivery| delivery.status == DeliveryStatus::Pending);
    if has_pending {
        return Health::Retrying;
    }
    Health::Healthy
}

fn is_recovered(delivery: &Delivery) -> bool {
    let was_retried = delivery.attempt > 1;
    let is_done = delivery.status == DeliveryStatus::Done;
    was_retried && is_done
}

/// A delivery that was retried with success leaves the failures of the
/// current hour.
fn recovered_count_of(state: &WebhookState, endpoint_id: &str) -> u32 {
    let deliveries = deliveries_of(state, endpoint_id);
    let recovered = deliveries.iter().filter(|delivery| is_recovered(delivery));
    let count = recovered.count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn moved_bucket_of(bucket: HourBucket, recovered: u32) -> HourBucket {
    let moved = recovered.min(bucket.failed);
    HourBucket {
        ok: bucket.ok + moved,
        failed: bucket.failed - moved,
    }
}

pub fn hours_of(state: &WebhookState, endpoint: &Endpoint) -> Vec<HourBucket> {
    let recovered = recovered_count_of(state, &endpoint.id);
    let mut hours = endpoint.hours.clone();
    if let Some(last) = hours.last_mut() {
        *last = moved_bucket_of(*last, recovered);
    }
    hours
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayTotals {
    pub ok: u32,
    pub failed: u32,
    /// Share of the deliveries that were answered with a success, from 0
    /// to 100.
    pub rate: f64,
}

pub fn totals_of(hours: &[HourBucket]) -> DayTotals {
    let mut ok: u32 = 0;
    let mut failed: u32 = 0;
    for bucket in hours {
        ok += bucket.ok;
        failed += bucket.failed;
    }
    let total = (ok + failed).max(1);
    let share = f64::from(ok) / f64::from(total);
    let rate = share * 100.0;
    DayTotals { ok, failed, rate }
}

fn with_delivery(state: &WebhookState, id: &str, change: fn(Delivery) -> Delivery) -> WebhookState {
    let mut next = state.clone();
    for delivery in &mut next.deliveries {
        if delivery.id == id {
            *delivery = change(*delivery);
        }
    }
    next
}

fn retry(delivery: Delivery) -> Delivery {
    if delivery.status != DeliveryStatus::Failed {
        return delivery;
    }
    Delivery {
        status: DeliveryStatus::Pending,
        code: None,
        ms: None,
        attempt: delivery.attempt + 1,
        ..delivery
    }
}

fn retried(delivery: Delivery) -> Delivery {
    if delivery.status != DeliveryStatus::Pending {
        return delivery;
    }
    Delivery {
        status: DeliveryStatus::Done,
        code: Some(RETRY_OK.code),
        ms: Some(RETRY_OK.ms),
        response_body: RETRY_OK.response_body,
        ..delivery
    }
}

fn selected(state: &WebhookState, id: &str) -> WebhookState {
    let is_same = state.selected_id == id;
    if is_same {
        return WebhookState {
            is_detail_open: true,
            ..state.clone()
        };
    }
    WebhookState {
        selected_id: id.to_string(),
        is_detail_open: true,
        open_delivery_id: None,
        is_secret_shown: false,
        rotate: RotateStatus::Idle,
        ..state.clone()
    }
}

fn delivery_opened(state: &WebhookState, id: &'static str) -> WebhookState {
    let is_open = state.open_delivery_id == Some(id);
    if is_open {
        return WebhookState {
            open_delivery_id: None,
            ..state.clone()
        };
    }
    WebhookState {
        open_delivery_id: Some(id),
        ..state.clone()
    }
}

fn next_secret_of(state: &WebhookState) -> &'static str {
    let index = state.secrets_issued % NEW_SECRETS.len();
    NEW_SECRETS[index]
}

fn rotated(state: &WebhookState) -> WebhookState {
    if state.rotate != RotateStatus::Asking {
        return state.clone();
    }
    let secret = next_secret_of(state);
    let mut next = state.clone();
    for endpoint in &mut next.endpoints {
        if endpoint.id == state.selected_id {
            endpoint.secret = secret;
        }
    }
    next.rotate = RotateStatus::Rotated;
    next.is_secret_shown = false;
    next.secrets_issued = state.secrets_issued + 1;
    next
}

fn event_toggled(state: &WebhookState, event: EventName) -> WebhookState {
    let is_on = state.form.events.contains(&event);
    let mut next = state.clone();
    if is_on {
        next.form.events.retain(|candidate| *candidate != event);
    } else {
        next.form.events.push(event);
    }
    next.form.error = None;
    next
}

fn form_error_of(form: &FormState) -> Option<&'static str> {
    let url = form.url.trim();
    if !url.starts_with("https://") {
        return Some("Use an https address, so payloads stay private on the way");
    }
    if form.events.is_empty() {
        return Some("Pick at least one event to send");
    }
    None
}

fn empty_day() -> Vec<HourBucket> {
    let empty = HourBucket { ok: 0, failed: 0 };
    vec![empty; HOURS]
}

fn created(state: &WebhookState) -> WebhookState {
    if state.form.phase != FormPhase::Editing {
        return state.clone();
    }
    let mut next = state.clone();
    let error = form_error_of(&state.form);
    if error.is_some() {
        next.form.error = error;
        return next;
    }
    let secret = next_secret_of(state);
    let count = state.secrets_issued + 1;
    let endpoint = Endpoint {
        id: format!("new-{count}"),
        url: state.form.url.trim().to_string(),
        events: state.form.events.clone(),
        secret,
        hours: empty_day(),
    };
    next.endpoints.push(endpoint);
    next.form.phase = FormPhase::Created;
    next.form.error = None;
    next.form.secret = Some(secret);
    next.secrets_issued = count;
    next
}

fn form_opened(state: &WebhookState) -> WebhookState {
    let form = FormState {
        phase: FormPhase::Editing,
        ..closed_form()
    };
    WebhookState {
        form,
        ..state.clone()
    }
}

fn url_typed(state: &WebhookState, text: &str) -> WebhookState {
    let mut next = state.clone();
    next.form.url = text.to_string();
    next.form.error = None;
    next
}

fn with_rotate(state: &WebhookState, rotate: RotateStatus) -> WebhookState {
    WebhookState {
        rotate,
        ..state.clone()
    }
}

fn reducer(state: &WebhookState, action: &WebhookAction) -> WebhookState {
    match action {
        WebhookAction::Selected(id) => selected(state, id),
        WebhookAction::Back => WebhookState {
            is_detail_open: false,
            ..state.clone()
        },
        WebhookAction::DeliveryOpened(id) => delivery_opened(state, id),
        WebhookAction::Tab(tab) => WebhookState {
            tab: *tab,
            ..state.clone()
        },
        WebhookAction::Retry(id) => with_delivery(state, id, retry),
        WebhookAction::Retried(id) => with_delivery(state, id, retried),
        WebhookAction::SecretToggled => WebhookState {
            is_secret_shown: !state.is_secret_shown,
            ..state.clone()
        },
        WebhookAction::RotateAsked => with_rotate(state, RotateStatus::Asking),
        WebhookAction::RotateCancelled => with_rotate(state, RotateStatus::Idle),
        WebhookAction::Rotated => rotated(state),
        WebhookAction::RotateDone => with_rotate(state, RotateStatus::Idle),
        WebhookAction::FormOpened => form_opened(state),
        WebhookAction::FormClosed => WebhookState {
            form: closed_form(),
            ..state.clone()
        },
        WebhookAction::UrlTyped(text) => url_typed(state, text),
        WebhookAction::EventToggled(event) => event_toggled(state, *event),
        WebhookAction::Created => created(state),
    }
}

const CHUNK: usize = 3;

fn delay_of_chunk(index: usize) -> f64 {
    if index == 0 {
        return 800.0;
    }
    70.0
}

/// The address typed three characters at a time.
fn typing_steps() -> Vec<Step> {
    let mut steps = Vec::new();
    let last = DEMO_URL.len() + CHUNK;
    for end in (CHUNK..last).step_by(CHUNK) {
        let kept = end.min(DEMO_URL.len());
        let text = DEMO_URL[..kept].to_string();
        let after = delay_of_chunk(steps.len());
        let step = SessionStep::new(after, WebhookAction::UrlTyped(text)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn has_retried(state: &WebhookState) -> bool {
    let mut all = state.deliveries.iter();
    let found = all.find(|candidate| candidate.id == FAILED_DELIVERY_ID);
    let status = found.map(|delivery| delivery.status);
    status != Some(DeliveryStatus::Failed)
}

/// A request that waits on a person is answered by the demonstration
/// after this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

/// How long a retried delivery takes to be answered.
pub const RETRY_MS: u32 = 1500;

const LOOP_AFTER_MS: f64 = 4200.0;

fn demo_step(after: f64, action: WebhookAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

/// The failing endpoint is picked and its failed delivery opened.
fn opening() -> Vec<Step> {
    let pick = WebhookAction::Selected(String::from("juniper"));
    let open = WebhookAction::DeliveryOpened(FAILED_DELIVERY_ID);
    vec![
        demo_step(1300.0, pick).press("endpoint-juniper"),
        demo_step(1300.0, open).press("delivery-d-juniper-1"),
    ]
}

/// The demonstration opens the failed delivery and reads its headers, the
/// person retries it, then a new endpoint is added for two events.
fn script() -> Vec<Step> {
    let retry = SessionStep::new(DECIDE_AFTER_MS, WebhookAction::Retry(FAILED_DELIVERY_ID))
        .by(StepBy::Person)
        .press("retry-d-juniper-1")
        .answered_when(has_retried);
    let mut steps = opening();
    steps.extend([
        demo_step(1600.0, WebhookAction::Tab(InspectorTab::Headers)),
        retry,
        SessionStep::new(
            f64::from(RETRY_MS),
            WebhookAction::Retried(FAILED_DELIVERY_ID),
        ),
        demo_step(1700.0, WebhookAction::Back).press("back"),
        demo_step(900.0, WebhookAction::FormOpened).press("add"),
    ]);
    steps.extend(typing_steps());
    steps.extend([
        demo_step(600.0, WebhookAction::EventToggled(EventName::RunFailed)),
        demo_step(1000.0, WebhookAction::Created).press("create"),
    ]);
    steps
}

/// Under reduced motion the failing endpoint is picked and its failed
/// delivery is open.
fn resting() -> WebhookState {
    let mut state = initial();
    for step in opening() {
        state = reducer(&state, &step.action);
    }
    WebhookState {
        is_detail_open: false,
        ..state
    }
}

/// The webhooks page's session.
pub fn session() -> SessionConfig<WebhookState, WebhookAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
