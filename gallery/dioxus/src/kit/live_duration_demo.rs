use dioxus::prelude::*;
use ndekoui_dioxus::time::now_ms;

use crate::components::lib::agent_run::Timespan;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};

fn action_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Stop";
    }
    "Run the tests"
}

fn is_running_of(timing: Timespan) -> bool {
    let has_started = timing.started_at.is_some();
    let has_ended = timing.ended_at.is_some();
    has_started && !has_ended
}

fn toggled(timing: Timespan, now: f64) -> Timespan {
    let is_running = is_running_of(timing);
    if is_running {
        return Timespan {
            ended_at: Some(now),
            ..timing
        };
    }
    Timespan {
        started_at: Some(now),
        ended_at: None,
    }
}

#[component]
pub fn LiveDurationDemo() -> Element {
    let mut timing = use_signal(Timespan::default);
    let current = timing();
    let is_running = is_running_of(current);
    let label = action_label_of(is_running);
    let toggle = move |_| {
        let now = now_ms();
        let current = timing();
        let next = toggled(current, now);
        timing.set(next);
    };

    rsx! {
        ClockGate { is_active: true,
            div { class: "flex items-center gap-3 text-[13px]",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: toggle,
                    "{label}"
                }
                LiveDuration {
                    item: current,
                    is_running,
                    class: "text-muted-foreground",
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        LiveDurationDemo {}
    }
}
