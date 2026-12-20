pub mod data;
pub mod maintenance_clock;
pub mod notify_form;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::ArrowUpRightIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{Session, SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::{SERVICES, SITE, ServiceStatus};
use self::maintenance_clock::MaintenanceClock;
use self::notify_form::NotifyForm;
use self::session::{
    LOOP_AFTER_MS, NotifyAction, NotifyState, NotifyStatus, SAVE_MS, error_of, initial, reducer,
    resting, script,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const STATUS_LINK: &str = "text-primary-ink inline-flex items-center gap-1 rounded-sm text-xs font-medium underline-offset-4 hover:underline";

const PULSE: &str = "bg-info size-2 animate-pulse rounded-full";

const FIELD: &str = "[data-notify-field]";

const DONE: &str = "[data-notify-done]";

/// Where the scripts below take the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where `FOCUS_LATER` takes the selector of the element to focus.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Answers whether the form of the block holds the focus. A script reads the focus, since
/// Dioxus desktop and mobile run Rust outside the webview.
const FORM_HAS_FOCUS: &str = r#"
const form = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] form`);
dioxus.send(form?.contains(document.activeElement) ?? false);
"#;

/// Puts the focus, on the next frame, on the element the selector finds in the block.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`)?.focus();
});
"#;

type NotifySession = Session<NotifyState, NotifyAction>;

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

/// Puts the focus, on the next frame, on the element `selector` finds in the block.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let with_mark = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = with_mark.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

async fn has_focus_in_form(mark: Option<String>) -> bool {
    let Some(mark) = mark else {
        return false;
    };
    let mark = format!("{mark:?}");
    let source = FORM_HAS_FOCUS.replace(MARK_SLOT, &mark);
    let mut script = document::eval(&source);
    let answer = script.recv::<bool>().await;
    answer.unwrap_or_default()
}

/// The address is saved on its own once sent. A focus held by the form follows it to the
/// message.
async fn save(session: NotifySession) {
    let had_focus = has_focus_in_form(session.mark()).await;
    session.act(NotifyAction::Saved);
    if !had_focus {
        return;
    }
    focus_later(session.mark(), DONE);
}

/// Planned maintenance that counts down to the minute, lists what still works, and takes an
/// address to write to: an address without its ending is refused with the reason, fixed, and
/// saved with a drawn check.
#[component]
pub fn ErrorPages03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let affected_id = use_id();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_in_view = session.is_in_view();
    let is_saving = use_memo(move || session.state().status == NotifyStatus::Saving);
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_notify_pressed = session.pressed() == Some("notify");
    use_cleanup_effect(move || {
        if !is_saving() {
            return;
        }
        let saving = move || {
            spawn(save(session));
        };
        let timer = start_timeout(saving, SAVE_MS);
        on_cleanup(move || timer.clear());
    });
    // A refused address sends the person back to the field, where the reason is read with it.
    let submit = move |()| {
        let email = session.state().email;
        let is_refused = error_of(&email).is_some();
        session.act(NotifyAction::Submitted);
        if is_refused {
            focus_later(session.mark(), FIELD);
        }
    };
    let edit = move |()| {
        session.act(NotifyAction::Edited);
        focus_later(session.mark(), FIELD);
    };
    let paused = paused_unless(is_in_view);
    let pulse_class = cn(&[PULSE, paused]);
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let status_class = cn(&[STATUS_LINK, FOCUS_RING]);
    let time_class = cn(&[CARD, "relative isolate p-5"]);
    let list_class = cn(&[CARD, "flex flex-col p-1"]);
    let notify_class = cn(&[CARD, "p-5"]);
    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                class: "bg-background text-foreground @container flex min-h-dvh w-full flex-col",
                header { class: "flex min-h-16 items-center gap-3 px-4 @2xl:px-8",
                    a { href: SITE.home_href, class: home_class,
                        CompanyMark { seed: SITE.name, size: CompanyMarkSize::Lg }
                        "{SITE.name}"
                    }
                    span { class: "flex-1" }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: move |_| session.restart(),
                        label: "Replay",
                    }
                }
                main { class: "flex flex-1 flex-col items-center px-4 pt-4 pb-16 @2xl:pt-10",
                    div { class: "flex w-full max-w-xl flex-col gap-6",
                        div { class: "flex flex-col gap-3",
                            p { class: "text-info-foreground flex items-center gap-2 text-xs font-medium",
                                span { aria_hidden: "true", class: pulse_class }
                                "Maintenance in progress"
                            }
                            h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                                "We are moving Quayside to a faster database"
                            }
                            p { class: "text-muted-foreground text-sm text-pretty",
                                "Booking is paused while every clinic calendar is copied and checked. Nothing is lost, and reminders still go out on time."
                            }
                        }
                        section { aria_label: "Time left", class: time_class,
                            Wash { color: "var(--info)" }
                            MaintenanceClock {}
                        }
                        section {
                            aria_labelledby: affected_id.clone(),
                            class: "flex flex-col gap-2",
                            div { class: "flex items-baseline justify-between gap-3 px-1",
                                h2 {
                                    id: affected_id,
                                    class: "text-[13px] font-medium",
                                    "What is affected"
                                }
                                a {
                                    href: SITE.status_href,
                                    target: "_blank",
                                    rel: "noreferrer",
                                    class: status_class,
                                    "Status page"
                                    ArrowUpRightIcon { class: "size-3.5" }
                                }
                            }
                            ul { class: list_class,
                                for service in SERVICES.iter() {
                                    li {
                                        key: "{service.name}",
                                        class: "flex items-center gap-3 rounded-lg px-3 py-2.5",
                                        div { class: "flex min-w-0 flex-1 flex-col",
                                            p { class: "text-[13px] font-medium",
                                                "{service.name}"
                                            }
                                            p { class: "text-muted-foreground text-xs text-pretty",
                                                "{service.note}"
                                            }
                                        }
                                        Badge { variant: status_variant_of(service.status),
                                            {status_label_of(service.status)}
                                        }
                                    }
                                }
                            }
                        }
                        section { aria_label: "Notify me", class: notify_class,
                            NotifyForm {
                                state,
                                is_pressed: is_notify_pressed,
                                on_type: move |value: String| session.act(NotifyAction::Typed { value }),
                                on_submit: submit,
                                on_edit: edit,
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
