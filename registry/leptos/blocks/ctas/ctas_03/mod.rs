pub mod data;
pub mod email_form;
pub mod queue_card;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::use_id;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::SECTION;
use self::email_form::EmailForm;
use self::queue_card::QueueCard;
use self::session::{
    CtaAction, CtaState, FormStatus, LOOP_AFTER_MS, SEND_MS, SUBMIT, initial, reducer,
    resolved_count_of, resting, script,
};

fn spoken_line_of(state: &CtaState) -> String {
    match state.form {
        FormStatus::Invalid => "Enter an address like name@company.com".to_string(),
        FormStatus::Sending => "Sending your sign-in link".to_string(),
        FormStatus::Sent => format!("We sent a sign-in link to {}", state.sent_to),
        FormStatus::Idle => String::new(),
    }
}

/// A call to action on the brand surface: a work email form that sends a
/// sign-in link, beside a sample support queue that clears itself while
/// the visitor reads.
#[component]
pub fn Ctas03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let root = session.node_ref;
    let title_id = use_id();
    use_kept_height(root);
    let email = Memo::new(move |_| state.with(|state| state.email.clone()));
    let form = Memo::new(move |_| state.with(|state| state.form));
    let attempts = Memo::new(move |_| state.with(|state| state.attempts));
    let sent_to = Memo::new(move |_| state.with(|state| state.sent_to.clone()));
    let tasks = Memo::new(move |_| state.with(|state| state.tasks.clone()));
    let resolved = Memo::new(move |_| state.with(resolved_count_of));
    let is_sending = Memo::new(move |_| form.get() == FormStatus::Sending);
    let is_pressed = Signal::derive(move || pressed.get() == Some(SUBMIT));
    let message = Signal::derive(move || {
        let line = state.with(spoken_line_of);
        let spoken = spoken_unless(is_autoplaying.get(), &line);
        spoken.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_playing = is_autoplaying.get();
        has_finished && !is_playing
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let should_send = is_sending.get();
        if !should_send {
            return;
        }
        let timeout = start_timeout(move || act.run(CtaAction::Sent), SEND_MS);
        on_cleanup(move || timeout.clear());
    });
    let labelled_by = title_id.clone();
    view! {
        <div node_ref=root class="@container min-h-[33rem]">
            <section aria-labelledby=labelled_by class="px-4 py-12 @2xl:px-6 @2xl:py-16 @5xl:px-8">
                <div
                    class="surface-brand relative isolate mx-auto grid max-w-6xl grid-cols-1 gap-8 rounded-2xl p-6 @2xl:p-10 @3xl:grid-cols-[minmax(0,1fr)_minmax(0,22rem)] @3xl:items-center @3xl:gap-12"
                >
                    <Wash />
                    <div class="flex flex-col gap-6">
                        <div class="flex max-w-xl flex-col gap-2">
                            <h2 id=title_id class="text-2xl font-semibold text-balance @2xl:text-3xl">
                                {SECTION.title}
                            </h2>
                            <p class="text-muted-foreground text-base text-pretty">
                                {SECTION.description}
                            </p>
                        </div>
                        <EmailForm
                            email=email
                            form=form
                            attempts=attempts
                            sent_to=sent_to
                            is_pressed=is_pressed
                            on_type=move |value: String| act.run(CtaAction::Typed { value })
                            on_submit=move |_| act.run(CtaAction::Submitted)
                            on_reset=move |_| act.run(CtaAction::Reset)
                        />
                        <div class="flex">
                            <ReplayButton
                                is_shown=can_replay
                                on_replay=move |_| restart.run(())
                                label="Replay"
                            />
                        </div>
                    </div>
                    <QueueCard tasks=tasks resolved=resolved />
                </div>
            </section>
            <LiveRegion message=message />
        </div>
    }
}
