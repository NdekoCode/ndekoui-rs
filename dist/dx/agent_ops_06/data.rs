use ndekoui_dioxus::json::JsonValue;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventName {
    RunCompleted,
    RunFailed,
    ApprovalRequested,
    ToolCalled,
}

impl EventName {
    pub fn name(self) -> &'static str {
        match self {
            EventName::RunCompleted => "run.completed",
            EventName::RunFailed => "run.failed",
            EventName::ApprovalRequested => "approval.requested",
            EventName::ToolCalled => "tool.called",
        }
    }
}

pub const EVENT_NAMES: [EventName; 4] = [
    EventName::RunCompleted,
    EventName::RunFailed,
    EventName::ApprovalRequested,
    EventName::ToolCalled,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HourBucket {
    pub ok: u32,
    pub failed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub id: String,
    pub url: String,
    pub events: Vec<EventName>,
    pub secret: &'static str,
    /// Deliveries of the last 24 hours, oldest hour first.
    pub hours: Vec<HourBucket>,
}

pub const HOURS: usize = 24;

/// The shape of a working day: quiet at night, busy from mid-morning.
const DAY_WAVE: [f64; HOURS] = [
    0.2, 0.15, 0.1, 0.1, 0.15, 0.3, 0.5, 0.75, 0.9, 1.0, 0.95, 0.85, 0.9, 1.0, 0.95, 0.85, 0.75,
    0.6, 0.5, 0.45, 0.4, 0.35, 0.3, 0.25,
];

fn failed_at(failed_by_hour: &[(usize, u32)], hour: usize) -> u32 {
    let found = failed_by_hour.iter().find(|(at, _)| *at == hour);
    found.map_or(0, |(_, failed)| *failed)
}

fn bucket_of(peak: f64, shift: usize, failed_by_hour: &[(usize, u32)], hour: usize) -> HourBucket {
    let wave = DAY_WAVE[(hour + shift) % HOURS];
    let rounded = (peak * wave).round();
    let total = rounded.max(1.0) as u32;
    let listed = failed_at(failed_by_hour, hour);
    let failed = listed.min(total);
    HourBucket {
        ok: total - failed,
        failed,
    }
}

fn day_of(peak: f64, shift: usize, failed_by_hour: &[(usize, u32)]) -> Vec<HourBucket> {
    let hours = 0..HOURS;
    let buckets = hours.map(|hour| bucket_of(peak, shift, failed_by_hour, hour));
    buckets.collect()
}

fn endpoint_of(
    id: &str,
    url: &str,
    events: &[EventName],
    secret: &'static str,
    hours: Vec<HourBucket>,
) -> Endpoint {
    Endpoint {
        id: id.to_string(),
        url: url.to_string(),
        events: events.to_vec(),
        secret,
        hours,
    }
}

/// Invented endpoints and secrets. The figures are illustrative.
pub fn endpoints() -> Vec<Endpoint> {
    vec![
        endpoint_of(
            "calder",
            "https://api.calderfreight.example/hooks/agents",
            &[
                EventName::RunCompleted,
                EventName::RunFailed,
                EventName::ApprovalRequested,
            ],
            "whsec_7Qm2xN4kVt9LpR3sWb8YcA6dHf1a91f",
            day_of(42.0, 0, &[]),
        ),
        endpoint_of(
            "juniper",
            "https://ops.juniperhealth.example/webhooks/runs",
            &[EventName::RunFailed],
            "whsec_Zt5uG8jMq1XnB4vC7kLw2SeP9yD3c07",
            day_of(9.0, 3, &[(22, 2), (23, 1)]),
        ),
        endpoint_of(
            "pinecrest",
            "https://hooks.pinecrest.example/agent-events",
            &[EventName::RunCompleted, EventName::ToolCalled],
            "whsec_Hd3fK9pW2rT6mJ8xQ1zN5bV4cL7e5d2",
            day_of(118.0, 6, &[(9, 1)]),
        ),
    ]
}

/// The secrets handed out by Create and by Rotate, in order.
pub const NEW_SECRETS: [&str; 3] = [
    "whsec_Rb6nY2wE8qU4tK1mS9xF3vJ7pA5g2b8",
    "whsec_Lc4jP7sD1hX9zM3aQ6uW8eT2yN5k4f1",
    "whsec_Vg8mB5rC2nH7kT4dZ1qJ9wS3xE6p7a3",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryStatus {
    Done,
    Failed,
    Pending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub id: &'static str,
    pub endpoint_id: &'static str,
    pub event: EventName,
    pub status: DeliveryStatus,
    /// The HTTP status the endpoint answered with; none while the delivery
    /// is on its way.
    pub code: Option<u32>,
    pub time: &'static str,
    pub ms: Option<u32>,
    pub attempt: u32,
    pub response_body: &'static str,
}

/// What an endpoint answered.
pub struct Answer {
    pub code: u32,
    pub ms: u32,
    pub response_body: &'static str,
}

const OK_BODY: &str = r#"{"received":true}"#;

const FAILED_BODY: &str = r#"{"error":"upstream timed out"}"#;

fn is_success_code(code: u32) -> bool {
    let is_above = code >= 200;
    let is_below = code < 300;
    is_above && is_below
}

fn status_of_code(code: u32) -> DeliveryStatus {
    if is_success_code(code) {
        return DeliveryStatus::Done;
    }
    DeliveryStatus::Failed
}

fn body_of_code(code: u32) -> &'static str {
    if is_success_code(code) {
        return OK_BODY;
    }
    FAILED_BODY
}

#[derive(Clone, Copy)]
struct DeliverySeed {
    id: &'static str,
    endpoint_id: &'static str,
    event: EventName,
    time: &'static str,
    code: u32,
    ms: u32,
    attempt: u32,
}

const fn seed(
    id: &'static str,
    endpoint_id: &'static str,
    event: EventName,
    time: &'static str,
    code: u32,
    ms: u32,
) -> DeliverySeed {
    DeliverySeed {
        id,
        endpoint_id,
        event,
        time,
        code,
        ms,
        attempt: 1,
    }
}

fn delivery_of(seed: DeliverySeed) -> Delivery {
    Delivery {
        id: seed.id,
        endpoint_id: seed.endpoint_id,
        event: seed.event,
        status: status_of_code(seed.code),
        code: Some(seed.code),
        time: seed.time,
        ms: Some(seed.ms),
        attempt: seed.attempt,
        response_body: body_of_code(seed.code),
    }
}

pub const FAILED_DELIVERY_ID: &str = "d-juniper-1";

/// The failed delivery went out three times before the demo starts.
const FAILED_SEED: DeliverySeed = DeliverySeed {
    attempt: 3,
    ..seed(
        FAILED_DELIVERY_ID,
        "juniper",
        EventName::RunFailed,
        "14:52:07",
        500,
        1204,
    )
};

const SEEDS: [DeliverySeed; 12] = [
    FAILED_SEED,
    seed(
        "d-juniper-2",
        "juniper",
        EventName::RunFailed,
        "13:18:44",
        200,
        186,
    ),
    seed(
        "d-juniper-3",
        "juniper",
        EventName::RunFailed,
        "11:02:31",
        200,
        204,
    ),
    seed(
        "d-juniper-4",
        "juniper",
        EventName::RunFailed,
        "09:47:10",
        200,
        171,
    ),
    seed(
        "d-calder-1",
        "calder",
        EventName::RunCompleted,
        "14:55:20",
        200,
        142,
    ),
    seed(
        "d-calder-2",
        "calder",
        EventName::ApprovalRequested,
        "14:51:03",
        200,
        158,
    ),
    seed(
        "d-calder-3",
        "calder",
        EventName::RunCompleted,
        "14:40:36",
        200,
        133,
    ),
    seed(
        "d-calder-4",
        "calder",
        EventName::RunFailed,
        "14:22:58",
        200,
        149,
    ),
    seed(
        "d-pinecrest-1",
        "pinecrest",
        EventName::ToolCalled,
        "14:56:41",
        200,
        97,
    ),
    seed(
        "d-pinecrest-2",
        "pinecrest",
        EventName::ToolCalled,
        "14:56:12",
        200,
        104,
    ),
    seed(
        "d-pinecrest-3",
        "pinecrest",
        EventName::RunCompleted,
        "14:55:48",
        200,
        88,
    ),
    seed(
        "d-pinecrest-4",
        "pinecrest",
        EventName::ToolCalled,
        "14:54:30",
        200,
        112,
    ),
];

/// Newest first within each endpoint.
pub fn deliveries() -> Vec<Delivery> {
    let made = SEEDS.into_iter().map(delivery_of);
    made.collect()
}

pub const RETRY_OK: Answer = Answer {
    code: 200,
    ms: 212,
    response_body: OK_BODY,
};

fn run_data_of(event: EventName) -> JsonValue {
    match event {
        EventName::RunCompleted => JsonValue::object([
            ("run", JsonValue::from("run_41c7e0")),
            ("agent", JsonValue::from("Writer")),
            ("steps", JsonValue::from(6)),
            ("cost_usd", JsonValue::from(0.214)),
        ]),
        EventName::RunFailed => JsonValue::object([
            ("run", JsonValue::from("run_8f2c19")),
            ("agent", JsonValue::from("Researcher")),
            ("error", JsonValue::from("Tool timed out after 30 s")),
        ]),
        EventName::ApprovalRequested => JsonValue::object([
            ("run", JsonValue::from("run_5d90ab")),
            ("agent", JsonValue::from("Reviewer")),
            (
                "request",
                JsonValue::from("Send the policy update to 212 customers"),
            ),
        ]),
        EventName::ToolCalled => JsonValue::object([
            ("run", JsonValue::from("run_2b6f44")),
            ("agent", JsonValue::from("Coder")),
            ("tool", JsonValue::from("run_tests")),
            ("duration_ms", JsonValue::from(4180)),
        ]),
    }
}

/// The event a delivery carried.
pub fn payload_of(delivery: &Delivery) -> JsonValue {
    let id = format!("evt_{}", delivery.id);
    let created = format!("2026-11-12T{}Z", delivery.time);
    JsonValue::object([
        ("id", JsonValue::from(id)),
        ("type", JsonValue::from(delivery.event.name())),
        ("created", JsonValue::from(created)),
        ("data", run_data_of(delivery.event)),
    ])
}

/// The headers every delivery is sent with; the signature is cut short.
pub fn headers_of(delivery: &Delivery) -> JsonValue {
    let message_id = format!("msg_{}", delivery.id);
    let attempt = f64::from(delivery.attempt);
    JsonValue::object([
        ("content-type", JsonValue::from("application/json")),
        ("user-agent", JsonValue::from("agent-webhooks/1.0")),
        ("webhook-id", JsonValue::from(message_id)),
        ("webhook-attempt", JsonValue::from(attempt)),
        ("webhook-signature", JsonValue::from("v1,K5oZ8fR2…")),
    ])
}

pub const DEMO_URL: &str = "https://hooks.aldermoor.example/agents";
