pub mod data;
pub mod maintenance_clock;
pub mod notify_form;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, Node};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::ArrowUpRightIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::{AffectedService, SERVICES, SITE, ServiceStatus};
use self::maintenance_clock::MaintenanceClock;
use self::notify_form::NotifyForm;
use self::session::{
    LOOP_AFTER_MS, NotifyAction, NotifyStatus, SAVE_MS, error_of, initial, reducer, resting, script,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const STATUS_LINK: &str = "text-primary-ink inline-flex items-center gap-1 rounded-sm text-xs font-medium underline-offset-4 hover:underline";

const PULSE: &str = "bg-info size-2 animate-pulse rounded-full";

const FIELD: &str = "[data-notify-field]";

const DONE: &str = "[data-notify-done]";

const fn status_label_of(status: ServiceStatus) -> &'static str {
    match status {
        ServiceStatus::Paused => "Paused",
        ServiceStatus::ReadOnly => "Read only",
        ServiceStatus::Working => "Working",
    }
}

const fn status_variant_of(status: ServiceStatus) -> BadgeVariant {
    match status {
        ServiceStatus::Paused => BadgeVariant::Warning,
        ServiceStatus::ReadOnly => BadgeVariant::Info,
        ServiceStatus::Working => BadgeVariant::Success,
    }
}

/// The pulse holds still while the page is off screen.
fn paused_unless(is_in_view: bool) -> &'static str {
    if is_in_view {
        return "";
    }
    "[animation-play-state:paused]!"
}

fn service_row_of(service: &AffectedService) -> impl IntoView + use<> {
    let variant = status_variant_of(service.status);
    let label = status_label_of(service.status);
    view! {
        <li class="flex items-center gap-3 rounded-lg px-3 py-2.5">
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="text-[13px] font-medium">{service.name}</p>
                <p class="text-muted-foreground text-xs text-pretty">{service.note}</p>
            </div>
            <Badge variant=variant>{label}</Badge>
        </li>
    }
}

/// Whether the form of the block holds the focus.
fn has_focus_in_form(root: NodeRef<Div>) -> bool {
    let Some(root) = root.get_untracked() else {
        return false;
    };
    let form = root.query_selector("form").ok().flatten();
    let Some(form) = form else {
        return false;
    };
    let Some(active) = document().active_element() else {
        return false;
    };
    let active_node: &Node = active.as_ref();
    form.contains(Some(active_node))
}

/// Puts the focus, on the next frame, on the element `selector` finds in the block.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || {
        let Some(root) = root.get_untracked() else {
            return;
        };
        let found = root.query_selector(selector).ok().flatten();
        let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
        if let Some(target) = target {
            let _ = target.focus();
        }
    });
}

/// Planned maintenance that counts down to the minute, lists what still works, and takes an
/// address to write to: an address without its ending is refused with the reason, fixed, and
/// saved with a drawn check.
#[component]
pub fn ErrorPages03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let is_in_view = session.is_in_view;
    let act = session.act;
    let root = session.node_ref;
    let affected_id = use_id();
    let is_saving = Memo::new(move |_| state.with(|state| state.status == NotifyStatus::Saving));
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    use_kept_height(root);
    // The address is saved on its own once sent. A focus held by the form follows it to the
    // message.
    Effect::new(move |_| {
        if !is_saving.get() {
            return;
        }
        let save = move || {
            let had_focus = has_focus_in_form(root);
            act.run(NotifyAction::Saved);
            if !had_focus {
                return;
            }
            focus_later(root, DONE);
        };
        let timer = start_timeout(save, SAVE_MS);
        on_cleanup(move || timer.clear());
    });
    // A refused address sends the person back to the field, where the reason is read with it.
    let submit = Callback::new(move |()| {
        let is_refused = state.with_untracked(|state| error_of(&state.email).is_some());
        act.run(NotifyAction::Submitted);
        if is_refused {
            focus_later(root, FIELD);
        }
    });
    let edit = Callback::new(move |()| {
        act.run(NotifyAction::Edited);
        focus_later(root, FIELD);
    });
    let on_type = Callback::new(move |value: String| act.run(NotifyAction::Typed { value }));
    let pulse_class = move || {
        let paused = paused_unless(is_in_view.get());
        cn(&[PULSE, paused])
    };
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let status_class = cn(&[STATUS_LINK, FOCUS_RING]);
    let time_class = cn(&[CARD, "relative isolate p-5"]);
    let list_class = cn(&[CARD, "flex flex-col p-1"]);
    let notify_class = cn(&[CARD, "p-5"]);
    let services = SERVICES.iter().map(service_row_of).collect_view();
    let heading_id = affected_id.clone();
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let header = view! {
        <header class="flex min-h-16 items-center gap-3 px-4 @2xl:px-8">
            <a href=SITE.home_href class=home_class>
                <CompanyMark seed=SITE.name.to_string() size=CompanyMarkSize::Lg />
                {SITE.name}
            </a>
            <span class="flex-1"></span>
            <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
        </header>
    }
    .into_any();
    let intro = view! {
        <div class="flex flex-col gap-3">
            <p class="text-info-foreground flex items-center gap-2 text-xs font-medium">
                <span aria-hidden="true" class=pulse_class></span>
                "Maintenance in progress"
            </p>
            <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">
                "We are moving Quayside to a faster database"
            </h1>
            <p class="text-muted-foreground text-sm text-pretty">
                "Booking is paused while every clinic calendar is copied and checked. Nothing is lost, and reminders still go out on time."
            </p>
        </div>
    }
    .into_any();
    let time_left = view! {
        <section aria-label="Time left" class=time_class>
            <Wash color="var(--info)" />
            <MaintenanceClock />
        </section>
    }
    .into_any();
    let affected = view! {
        <section aria-labelledby=affected_id class="flex flex-col gap-2">
            <div class="flex items-baseline justify-between gap-3 px-1">
                <h2 id=heading_id class="text-[13px] font-medium">
                    "What is affected"
                </h2>
                <a
                    href=SITE.status_href
                    target="_blank"
                    rel="noreferrer"
                    class=status_class
                >
                    "Status page"
                    <ArrowUpRightIcon class="size-3.5" />
                </a>
            </div>
            <ul class=list_class>{services}</ul>
        </section>
    }
    .into_any();
    let notify = view! {
        <section aria-label="Notify me" class=notify_class>
            <NotifyForm
                state=state
                pressed=session.pressed
                on_type=on_type
                on_submit=submit
                on_edit=edit
            />
        </section>
    }
    .into_any();
    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=root
                class="bg-background text-foreground @container flex min-h-dvh w-full flex-col"
            >
                {header}
                <main class="flex flex-1 flex-col items-center px-4 pt-4 pb-16 @2xl:pt-10">
                    <div class="flex w-full max-w-xl flex-col gap-6">
                        {intro}
                        {time_left}
                        {affected}
                        {notify}
                    </div>
                </main>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
