use leptos::prelude::*;
use ndekoui_leptos::time::now_ms;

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
pub fn LiveDurationDemo() -> impl IntoView {
    let timing = RwSignal::new(Timespan::default());
    let is_running = Signal::derive(move || is_running_of(timing.get()));
    let label = move || action_label_of(is_running.get());
    let toggle = move |_| {
        let now = now_ms();
        let current = timing.get_untracked();
        let next = toggled(current, now);
        timing.set(next);
    };

    view! {
        <ClockGate is_active=true>
            <div class="flex items-center gap-3 text-[13px]">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=toggle
                >
                    {label}
                </Button>
                <LiveDuration item=timing is_running=is_running class="text-muted-foreground" />
            </div>
        </ClockGate>
    }
}

pub fn render() -> AnyView {
    view! { <LiveDurationDemo /> }.into_any()
}
