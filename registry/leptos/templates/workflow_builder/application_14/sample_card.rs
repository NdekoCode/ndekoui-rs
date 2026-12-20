use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::XIcon;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::samples::{Sample, SampleId, sample_press_key_of};

const SAMPLE_BODY: &str =
    "text-[13px] leading-relaxed transition-opacity duration-300 starting:opacity-0";

/// The email a test run sends through the flow, pinned over the top of the canvas while its marks
/// show.
#[component]
pub fn SampleCard(
    #[prop(into)] sample: Signal<Sample>,
    /// The sample the card offers to run next.
    #[prop(into)]
    other: Signal<Sample>,
    #[prop(into)] is_running: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_run: Callback<SampleId>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let from = Memo::new(move |_| sample.with(|sample| sample.from));
    let subject = Memo::new(move |_| sample.with(|sample| sample.subject));
    let body = Memo::new(move |_| sample.with(|sample| sample.body));
    let other_id = Memo::new(move |_| other.with(|other| other.id));
    let run_label = Memo::new(move |_| other.with(|other| other.run_label));
    let run_class = Signal::derive(move || {
        let key = sample_press_key_of(other_id.get());
        let is_other_pressed = pressed.get() == Some(key);
        let pressed_class = pressed_quiet_of(is_other_pressed);
        cn(&["self-start", pressed_class])
    });
    // A new sample is a new paragraph: it fades in again.
    let body_view = move || {
        let text = body.get();
        view! { <p class=SAMPLE_BODY>{text}</p> }
    };
    let avatar_view = move || {
        let seed = from.get();
        view! { <Avatar seed=seed class="size-6" /> }
    };
    view! {
        <section
            data-solid="true"
            data-canvas-overlay="card"
            aria-label="Sample email of the test run"
            class="surface-raised pointer-events-auto flex w-full max-w-[19rem] flex-col gap-2 rounded-xl p-3"
        >
            <div class="flex items-center gap-2">
                {avatar_view}
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <span class="truncate text-[13px] font-medium">{move || from.get()}</span>
                    <span class="text-muted-foreground truncate text-xs">
                        {move || subject.get()}
                    </span>
                </div>
                <Badge variant=BadgeVariant::Secondary>"Sample"</Badge>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Clear the marks of the run"
                    disabled=is_running
                    on_click=move |_| on_clear.run(())
                    class="text-muted-foreground -me-1 size-6"
                >
                    <XIcon class="size-3.5" />
                </Button>
            </div>
            {body_view}
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                disabled=is_running
                on_click=move |_| on_run.run(other_id.get_untracked())
                class=run_class
            >
                {move || run_label.get()}
            </Button>
        </section>
    }
}
