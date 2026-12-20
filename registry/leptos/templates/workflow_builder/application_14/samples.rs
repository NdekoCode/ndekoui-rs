use ndekoui_leptos::json::JsonValue;

use super::model::{Step, StepKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleId {
    Delivery,
    Refund,
}

/// What an approval asks a person for when this sample reaches it.
#[derive(Clone, Debug, PartialEq)]
pub struct SampleRequest {
    pub amount: &'static str,
    pub order: &'static str,
    pub item: &'static str,
    /// How the live region names it: "refund of 34.90 EUR".
    pub spoken: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SampleFailure {
    pub step_id: &'static str,
    pub error: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub id: SampleId,
    pub from: &'static str,
    pub subject: &'static str,
    pub body: &'static str,
    /// What the email is about. A branch takes the output that carries this label.
    pub topic: &'static str,
    pub run_label: &'static str,
    pub reply: &'static str,
    pub reply_if_denied: &'static str,
    pub request: Option<SampleRequest>,
    /// A step that fails on its first try with this sample. Kestrel Post is invented, so the
    /// failure names no real product.
    pub failure: Option<SampleFailure>,
}

const REFUND_AMOUNT: &str = "34.90 EUR";

const REFUND_ORDER: &str = "AB-20874";

const REFUND_ITEM: &str = "Hedge shears, 60 cm";

const MAILBOX: &str = "support@alderbank.example";

const DELIVERY_ADDRESS: &str = "tamsin.okoro@fernhill.example";

const REFUND_ADDRESS: &str = "jonas.lindqvist@marlowe.example";

const DELIVERY_SUBJECT: &str = "Where is my order?";

const REFUND_SUBJECT: &str = "Damaged hedge shears";

const DELIVERY_BODY: &str = "Where is my order AB-20931? It was due on Tuesday.";

const REFUND_BODY: &str =
    "The hedge shears came with a bent blade. I would like a refund for order AB-20874.";

/// Two invented customers of an invented shop.
static SAMPLES: [Sample; 2] = [
    Sample {
        id: SampleId::Delivery,
        from: "Tamsin Okoro",
        subject: DELIVERY_SUBJECT,
        body: DELIVERY_BODY,
        topic: "Delivery",
        run_label: "Run with a delivery question",
        reply: "Hello Tamsin, your order AB-20931 left our depot on Monday and is on its way with Kestrel Post. It should reach you on Thursday, two days later than planned. We are sorry for the wait. The Alderbank team",
        reply_if_denied: "Hello Tamsin, thank you for your message about order AB-20931. A member of our team will follow up with you today. The Alderbank team",
        request: None,
        failure: Some(SampleFailure {
            step_id: "track",
            error: "Carrier did not answer",
        }),
    },
    Sample {
        id: SampleId::Refund,
        from: "Jonas Lindqvist",
        subject: REFUND_SUBJECT,
        body: REFUND_BODY,
        topic: "Refund",
        run_label: "Run with a refund request",
        reply: "Hello Jonas, we are sorry the hedge shears arrived with a bent blade. We refunded 34.90 EUR to your card, and you can keep the pair. The money shows within a few days. The Alderbank team",
        reply_if_denied: "Hello Jonas, thank you for telling us about the hedge shears. A member of our team will follow up on your refund today. The Alderbank team",
        request: Some(SampleRequest {
            amount: REFUND_AMOUNT,
            order: "Order AB-20874",
            item: REFUND_ITEM,
            spoken: "refund of 34.90 EUR",
        }),
        failure: None,
    },
];

/// `samplePressKeyOf(id)`: the control the demonstration presses to run this sample.
pub fn sample_press_key_of(id: SampleId) -> &'static str {
    match id {
        SampleId::Delivery => "sample-delivery",
        SampleId::Refund => "sample-refund",
    }
}

pub fn sample_of(id: SampleId) -> &'static Sample {
    let sample = SAMPLES.iter().find(|candidate| candidate.id == id);
    sample.unwrap_or(&SAMPLES[0])
}

pub fn other_sample_of(id: SampleId) -> &'static Sample {
    let other = SAMPLES.iter().find(|candidate| candidate.id != id);
    other.unwrap_or(&SAMPLES[0])
}

/// What a step took and gave in a run. `text` is what an agent wrote, for the ones that write
/// prose.
#[derive(Clone, Debug, PartialEq)]
pub struct StepResult {
    pub ms: f64,
    pub usd: f64,
    pub input: JsonValue,
    pub output: JsonValue,
    pub text: Option<&'static str>,
}

pub const FAILED_TRY_MS: f64 = 700.0;

fn text_of(value: &str) -> JsonValue {
    JsonValue::from(value)
}

fn nothing() -> JsonValue {
    JsonValue::Object(Vec::new())
}

fn recorded(ms: f64, usd: f64, input: JsonValue, output: JsonValue) -> StepResult {
    StepResult {
        ms,
        usd,
        input,
        output,
        text: None,
    }
}

fn mailbox_input() -> JsonValue {
    JsonValue::object([("mailbox", text_of(MAILBOX))])
}

fn email_output(from: &str, subject: &str, body: &str) -> JsonValue {
    JsonValue::object([
        ("from", text_of(from)),
        ("subject", text_of(subject)),
        ("body", text_of(body)),
    ])
}

fn subject_input(subject: &str, body: &str) -> JsonValue {
    JsonValue::object([("subject", text_of(subject)), ("body", text_of(body))])
}

fn topic_input(topic: &str) -> JsonValue {
    JsonValue::object([("topic", text_of(topic))])
}

fn taken_output(topic: &str) -> JsonValue {
    JsonValue::object([("taken", text_of(topic))])
}

fn sent_input(to: &str) -> JsonValue {
    JsonValue::object([("to", text_of(to))])
}

fn sent_output() -> JsonValue {
    JsonValue::object([("sent", JsonValue::from(true))])
}

fn parcel_value() -> JsonValue {
    JsonValue::object([
        ("status", text_of("In transit")),
        ("due", text_of("Thursday")),
    ])
}

fn delivery_draft() -> StepResult {
    let result = recorded(1100.0, 0.003, parcel_value(), nothing());
    StepResult {
        text: Some(
            "Your parcel left our depot on Monday and is on its way with Kestrel Post. It should reach you on Thursday.",
        ),
        ..result
    }
}

fn delivery_write() -> StepResult {
    let input = JsonValue::object([
        ("topic", text_of("Delivery")),
        ("order", text_of("AB-20931")),
        ("status", text_of("In transit")),
    ]);
    recorded(0.0, 0.005, input, nothing())
}

fn delivery_result_of(step_id: &str) -> Option<StepResult> {
    match step_id {
        "trigger" => {
            let output = email_output(DELIVERY_ADDRESS, DELIVERY_SUBJECT, DELIVERY_BODY);
            Some(recorded(300.0, 0.0, mailbox_input(), output))
        }
        "classify" => {
            let input = subject_input(DELIVERY_SUBJECT, DELIVERY_BODY);
            let output = JsonValue::object([
                ("label", text_of("Delivery")),
                ("order", text_of("AB-20931")),
            ]);
            Some(recorded(1000.0, 0.002, input, output))
        }
        "route" => {
            let result = recorded(
                200.0,
                0.0,
                topic_input("Delivery"),
                taken_output("Delivery"),
            );
            Some(result)
        }
        "track" => {
            let input = JsonValue::object([("order", text_of("AB-20931"))]);
            Some(recorded(800.0, 0.0, input, parcel_value()))
        }
        "draft" => Some(delivery_draft()),
        "write" => Some(delivery_write()),
        "send" => Some(recorded(
            400.0,
            0.0,
            sent_input(DELIVERY_ADDRESS),
            sent_output(),
        )),
        _ => None,
    }
}

fn refund_find() -> StepResult {
    let input = JsonValue::object([("order", text_of(REFUND_ORDER))]);
    let output = JsonValue::object([
        ("id", text_of(REFUND_ORDER)),
        ("total", text_of(REFUND_AMOUNT)),
        ("item", text_of(REFUND_ITEM)),
    ]);
    recorded(700.0, 0.0, input, output)
}

fn refund_issue() -> StepResult {
    let input = JsonValue::object([
        ("payment", text_of(REFUND_ORDER)),
        ("amount", text_of(REFUND_AMOUNT)),
    ]);
    let output = JsonValue::object([
        ("amount", text_of(REFUND_AMOUNT)),
        ("status", text_of("Refunded")),
    ]);
    recorded(900.0, 0.0, input, output)
}

fn refund_result_of(step_id: &str) -> Option<StepResult> {
    match step_id {
        "trigger" => {
            let output = email_output(REFUND_ADDRESS, REFUND_SUBJECT, REFUND_BODY);
            Some(recorded(300.0, 0.0, mailbox_input(), output))
        }
        "classify" => {
            let input = subject_input(REFUND_SUBJECT, REFUND_BODY);
            let output = JsonValue::object([
                ("label", text_of("Refund")),
                ("order", text_of(REFUND_ORDER)),
            ]);
            Some(recorded(1000.0, 0.002, input, output))
        }
        "route" => {
            let result = recorded(200.0, 0.0, topic_input("Refund"), taken_output("Refund"));
            Some(result)
        }
        "find" => Some(refund_find()),
        "ask" => {
            let input = JsonValue::object([
                ("amount", text_of(REFUND_AMOUNT)),
                ("order", text_of(REFUND_ORDER)),
            ]);
            Some(recorded(0.0, 0.0, input, nothing()))
        }
        "issue" => Some(refund_issue()),
        "write" => {
            let input = JsonValue::object([
                ("topic", text_of("Refund")),
                ("order", text_of(REFUND_ORDER)),
            ]);
            Some(recorded(0.0, 0.005, input, nothing()))
        }
        "send" => Some(recorded(
            400.0,
            0.0,
            sent_input(REFUND_ADDRESS),
            sent_output(),
        )),
        _ => None,
    }
}

/// `RESULTS[id][stepId]`.
fn recorded_of(id: SampleId, step_id: &str) -> Option<StepResult> {
    match id {
        SampleId::Delivery => delivery_result_of(step_id),
        SampleId::Refund => refund_result_of(step_id),
    }
}

fn passed_on() -> JsonValue {
    JsonValue::object([("from", text_of("The step before"))])
}

fn agent_result() -> StepResult {
    let result = recorded(1200.0, 0.002, passed_on(), nothing());
    StepResult {
        text: Some("A sample answer. A real run writes its own here."),
        ..result
    }
}

/// `KIND_RESULT[kind]`: what a step added on the canvas takes and gives, since a test run has no
/// recorded result for it.
fn kind_result_of(kind: StepKind) -> StepResult {
    match kind {
        StepKind::Trigger => {
            let output = JsonValue::object([("received", JsonValue::from(true))]);
            recorded(300.0, 0.0, nothing(), output)
        }
        StepKind::Agent => agent_result(),
        StepKind::Branch => recorded(200.0, 0.0, passed_on(), nothing()),
        StepKind::Approval => recorded(0.0, 0.0, passed_on(), nothing()),
        StepKind::Tool => {
            let output = JsonValue::object([("ok", JsonValue::from(true))]);
            recorded(700.0, 0.0, passed_on(), output)
        }
        StepKind::Output => recorded(400.0, 0.0, passed_on(), sent_output()),
        StepKind::Wait => {
            let output = JsonValue::object([("waited", JsonValue::from(false))]);
            recorded(300.0, 0.0, nothing(), output)
        }
        StepKind::Loop => {
            let output = JsonValue::object([("rounds", JsonValue::from(1))]);
            recorded(300.0, 0.0, passed_on(), output)
        }
    }
}

pub fn result_of(sample: &Sample, step: &Step) -> StepResult {
    let recorded = recorded_of(sample.id, step.id());
    recorded.unwrap_or_else(|| kind_result_of(step.kind()))
}
