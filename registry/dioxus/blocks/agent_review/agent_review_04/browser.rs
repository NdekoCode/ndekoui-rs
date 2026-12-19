use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, LockIcon, MousePointerIcon};
use ndekoui_dioxus::number_format::NumberLocale;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::data::{
    ADDON_PRICE, DOMAINS, OPERATOR, PRICE_FORMAT, PageId, PointerTarget, SITE_NAME, format_price,
    total_of,
};
use super::session::Frame;

const DRAWN_BUTTON: &str =
    "bg-primary text-primary-foreground inline-flex h-7 items-center rounded-full px-3 font-medium";

const PERIOD: &str = "focus-visible:ring-ring/25 h-6 rounded-md px-2.5 transition-colors duration-150 outline-none focus-visible:ring-[3px] enabled:cursor-pointer";

const ADDON: &str = "focus-visible:ring-ring/25 enabled:hover:bg-foreground/[0.04] -mx-1.5 flex h-8 w-fit items-center gap-2 rounded-md px-1.5 transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] enabled:cursor-pointer";

const ADDON_BOX: &str =
    "flex size-4 items-center justify-center rounded-[5px] transition-colors duration-150";

const POINTER: &str = "pointer-events-none absolute top-0 left-0 flex items-start transition-[translate,opacity] duration-500 ease-(--ease-in-out-strong) motion-reduce:transition-none";

/// Puts the agent's pointer on its target each time the viewport changes
/// size, as the shares 0.6 and 0.55 of the target's size, or hides it when
/// the page has no such target. It takes the block's autoplay mark and the
/// target's key, finds the viewport by its label and the pointer as its
/// last span, and stops at its next message. A script measures them, since
/// Dioxus desktop and mobile run Rust outside the page.
const PLACE_POINTER: &str = r#"
const [mark, target] = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
const viewport = root?.querySelector('[aria-label^="Controlled browser"]');
const pointer = viewport?.querySelector(':scope > span[aria-hidden="true"]');
if (!viewport || !pointer) {
  await dioxus.recv();
  return;
}
const place = () => {
  const element = viewport.querySelector(`[data-target='${target}']`);
  if (!element) {
    pointer.style.opacity = '0';
    return;
  }
  const bounds = viewport.getBoundingClientRect();
  const box = element.getBoundingClientRect();
  const x = box.left - bounds.left + box.width * 0.6;
  const y = box.top - bounds.top + box.height * 0.55;
  pointer.style.translate = `${x}px ${y}px`;
  pointer.style.opacity = '';
};
place();
const observer = new ResizeObserver(place);
observer.observe(viewport);
await dioxus.recv();
observer.disconnect();
"#;

/// What the live form shares with the page: whether the person has the
/// controls, and their changes.
#[derive(Clone, Copy, PartialEq)]
pub struct FormHandlers {
    /// True while the person has the controls of the live frame.
    pub can_act: bool,
    pub is_addon_pressed: bool,
    pub on_toggle_addon: EventHandler<()>,
    pub on_period_change: EventHandler<u8>,
}

struct PeriodOption {
    period: u8,
    label: &'static str,
}

static PERIODS: [PeriodOption; 2] = [
    PeriodOption {
        period: 1,
        label: "1 year",
    },
    PeriodOption {
        period: 2,
        label: "2 years",
    },
];

fn target_of_domain(is_due: bool) -> Option<&'static str> {
    if is_due {
        return Some(PointerTarget::Row.key());
    }
    None
}

/// The registrar's list of the person's domains.
#[component]
fn ListPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            h3 { class: "text-sm font-semibold", "Domains" }
            ul { class: "flex flex-col",
                for domain in DOMAINS.iter() {
                    li {
                        key: "{domain.name}",
                        "data-target": target_of_domain(domain.is_due),
                        class: "odd:bg-foreground/[0.03] flex h-9 items-center justify-between gap-2 rounded-md px-2",
                        span { class: "truncate font-medium", {domain.name} }
                        if domain.is_due {
                            Badge { variant: BadgeVariant::Warning, {domain.note} }
                        }
                        if !domain.is_due {
                            span { class: "text-muted-foreground", {domain.note} }
                        }
                    }
                }
            }
        }
    }
}

/// The page of the domain that expires.
#[component]
fn DomainPage() -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-3",
            h3 { class: "text-sm font-semibold", "tallis.example" }
            p { class: "text-muted-foreground",
                "Registered until 12 November 2026. Renewal is not automatic."
            }
            span { "data-target": "renew", class: DRAWN_BUTTON, "Renew" }
        }
    }
}

fn period_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-card hairline-ring ring-foreground/15 shadow-[0_1px_2px_rgb(0_0_0/0.06)] dark:bg-foreground/[0.1]";
    }
    "text-muted-foreground"
}

fn box_tone_of(is_checked: bool) -> &'static str {
    if is_checked {
        return "bg-primary text-primary-foreground";
    }
    "hairline-ring ring-foreground/30"
}

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.96] bg-foreground/[0.08]";
    }
    ""
}

/// One renewal period the person or the agent can pick.
#[component]
fn PeriodButton(
    period: u8,
    label: &'static str,
    is_selected: bool,
    can_act: bool,
    on_period_change: EventHandler<u8>,
) -> Element {
    let classes = cn(&[PERIOD, period_tone_of(is_selected)]);

    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_selected}",
            disabled: !can_act,
            onclick: move |_| on_period_change.call(period),
            class: classes,
            {label}
        }
    }
}

/// The renewal form: the period, the add-on and the total.
#[component]
fn RenewPage(frame: Frame, form: FormHandlers) -> Element {
    let total = total_of(frame.period, frame.has_addon);
    let addon_class = cn(&[ADDON, pressed_of(form.is_addon_pressed)]);
    let box_class = cn(&[ADDON_BOX, box_tone_of(frame.has_addon)]);
    let addon_price = format_price(ADDON_PRICE);
    let has_addon = frame.has_addon;

    rsx! {
        div { class: "flex flex-col gap-3",
            h3 { class: "text-sm font-semibold", "Renew tallis.example" }
            div {
                role: "group",
                "aria-label": "Period",
                "data-target": "period",
                class: "bg-foreground/[0.05] flex w-fit gap-0.5 rounded-lg p-0.5",
                for option in PERIODS.iter() {
                    PeriodButton {
                        key: "{option.period}",
                        period: option.period,
                        label: option.label,
                        is_selected: frame.period == option.period,
                        can_act: form.can_act,
                        on_period_change: form.on_period_change,
                    }
                }
            }
            button {
                r#type: "button",
                role: "checkbox",
                "aria-checked": "{has_addon}",
                disabled: !form.can_act,
                onclick: move |_| form.on_toggle_addon.call(()),
                class: addon_class,
                span { class: box_class,
                    if has_addon {
                        CheckIcon { class: "size-3", stroke_width: 2.5 }
                    }
                }
                "Privacy protection, {addon_price} a year"
            }
            div { class: "flex items-end justify-between gap-3",
                div { class: "flex flex-col",
                    span { class: "text-muted-foreground", "Total, illustrative" }
                    MotionNumber {
                        value: total,
                        locale: NumberLocale::EnIe,
                        format: PRICE_FORMAT,
                        class: "text-2xl leading-none font-semibold",
                    }
                }
                span { "data-target": "pay", class: DRAWN_BUTTON, "Pay" }
            }
        }
    }
}

/// The page that confirms the renewal.
#[component]
fn DonePage() -> Element {
    rsx! {
        div { class: "m-auto flex flex-col items-center gap-3 text-center",
            StatusOrb { tone: StatusOrbTone::Success }
            h3 { class: "text-sm font-semibold", "Renewed until 12 November 2027" }
            p { class: "text-muted-foreground", "A receipt was sent to the account email." }
        }
    }
}

fn waiting_tone_of(is_waiting: bool) -> &'static str {
    if is_waiting {
        return "opacity-40";
    }
    "opacity-100"
}

fn pointer_word_of(is_waiting: bool) -> String {
    if is_waiting {
        return format!("{} waits", OPERATOR.name);
    }
    OPERATOR.name.to_string()
}

/// The key the pointer's target carries, or one nothing carries.
fn target_key_of(target: Option<PointerTarget>) -> &'static str {
    let Some(target) = target else {
        return "";
    };
    target.key()
}

fn place_pointer(mark: String, target: &'static str) -> Eval {
    let running = document::eval(PLACE_POINTER);
    let _ = running.send((mark, target));
    running
}

/// Tells the script to stop placing the pointer.
fn stop_placing(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// The browser the agent controls: its address bar, the page of the shown
/// frame, and the agent's named pointer gliding to what it works on.
#[component]
pub fn BrowserFrame(
    /// The block's autoplay mark, which finds the viewport.
    mark: Option<String>,
    frame: Frame,
    /// The agent's pointer dims while it waits for the person.
    is_agent_waiting: bool,
    form: FormHandlers,
) -> Element {
    let mut placing = use_hook(|| CopyValue::new(None::<Eval>));
    let target = target_key_of(frame.pointer);
    let frame_id = frame.id;
    // Effects run once the page has the render, and never on the server.
    let place = use_reactive((&mark, &target, &frame_id), move |(mark, target, _)| {
        stop_placing(placing);
        let Some(mark) = mark else {
            return;
        };
        let running = place_pointer(mark, target);
        placing.set(Some(running));
    });
    use_effect(place);
    use_drop(move || stop_placing(placing));
    let color = series_color_of(OPERATOR.series);
    let pointer_class = cn(&[POINTER, waiting_tone_of(is_agent_waiting)]);
    let pointer_word = pointer_word_of(is_agent_waiting);
    let url = frame.page.url();

    rsx! {
        div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "bg-foreground/[0.03] flex h-10 items-center gap-2 px-3",
                CompanyMark { seed: SITE_NAME }
                div { class: "bg-card dark:bg-foreground/[0.05] flex h-6 min-w-0 flex-1 items-center gap-1.5 rounded-full px-2.5 text-xs",
                    LockIcon { class: "text-muted-foreground size-3 shrink-0" }
                    span { class: "truncate", {url} }
                }
            }
            div {
                "aria-label": "Controlled browser, {SITE_NAME}",
                class: "relative flex min-h-[15.5rem] flex-col overflow-hidden p-4 text-xs",
                if frame.page == PageId::Blank {
                    p { class: "text-muted-foreground m-auto", "Opening the browser" }
                }
                if frame.page == PageId::List {
                    ListPage {}
                }
                if frame.page == PageId::Domain {
                    DomainPage {}
                }
                if frame.page == PageId::Renew {
                    RenewPage { frame, form }
                }
                if frame.page == PageId::Done {
                    DonePage {}
                }
                span { "aria-hidden": "true", class: pointer_class,
                    MousePointerIcon { class: "size-4 fill-current", style: "color:{color}" }
                    span {
                        style: "--gem:{color}",
                        class: "gem-plate mt-3 rounded-full px-1.5 py-0.5 text-[10px] font-medium whitespace-nowrap",
                        "{pointer_word}"
                    }
                }
            }
        }
    }
}
