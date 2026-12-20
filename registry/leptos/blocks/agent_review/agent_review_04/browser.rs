use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Element, HtmlElement, ResizeObserver};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, LockIcon, MousePointerIcon};
use ndekoui_leptos::number_format::NumberLocale;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::data::{
    ADDON_PRICE, DOMAINS, Domain, OPERATOR, PRICE_FORMAT, PageId, PointerTarget, SITE_NAME,
    format_price, total_of,
};
use super::session::Frame;

const DRAWN_BUTTON: &str =
    "bg-primary text-primary-foreground inline-flex h-7 items-center rounded-full px-3 font-medium";

const PERIOD: &str = "focus-visible:ring-ring/25 h-6 rounded-md px-2.5 transition-colors duration-150 outline-none focus-visible:ring-[3px] enabled:cursor-pointer";

const ADDON: &str = "focus-visible:ring-ring/25 enabled:hover:bg-foreground/[0.04] -mx-1.5 flex h-8 w-fit items-center gap-2 rounded-md px-1.5 transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] enabled:cursor-pointer";

const ADDON_BOX: &str =
    "flex size-4 items-center justify-center rounded-[5px] transition-colors duration-150";

const POINTER: &str = "pointer-events-none absolute top-0 left-0 flex items-start transition-[translate,opacity] duration-500 ease-(--ease-in-out-strong) motion-reduce:transition-none";

/// Where the pointer rests on its target, as shares of the target's size.
const REACH_X: f64 = 0.6;

const REACH_Y: f64 = 0.55;

/// What the live form shares with the page: whether the person has the
/// controls, and their changes.
#[derive(Clone, Copy)]
pub struct FormHandlers {
    /// True while the person has the controls of the live frame.
    pub can_act: Signal<bool>,
    pub is_addon_pressed: Signal<bool>,
    pub on_toggle_addon: Callback<()>,
    pub on_period_change: Callback<u8>,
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

fn domain_note(domain: &'static Domain) -> AnyView {
    if domain.is_due {
        return view! { <Badge variant=BadgeVariant::Warning>{domain.note}</Badge> }.into_any();
    }
    view! { <span class="text-muted-foreground">{domain.note}</span> }.into_any()
}

fn domain_row(domain: &'static Domain) -> impl IntoView {
    view! {
        <li
            data-target=target_of_domain(domain.is_due)
            class="odd:bg-foreground/[0.03] flex h-9 items-center justify-between gap-2 rounded-md px-2"
        >
            <span class="truncate font-medium">{domain.name}</span>
            {domain_note(domain)}
        </li>
    }
}

/// The registrar's list of the person's domains.
#[component]
fn ListPage() -> impl IntoView {
    let rows = DOMAINS.iter().map(domain_row).collect_view();

    view! {
        <div class="flex flex-col gap-3">
            <h3 class="text-sm font-semibold">"Domains"</h3>
            <ul class="flex flex-col">{rows}</ul>
        </div>
    }
}

/// The page of the domain that expires.
#[component]
fn DomainPage() -> impl IntoView {
    view! {
        <div class="flex flex-col items-start gap-3">
            <h3 class="text-sm font-semibold">"tallis.example"</h3>
            <p class="text-muted-foreground">
                "Registered until 12 November 2026. Renewal is not automatic."
            </p>
            <span data-target="renew" class=DRAWN_BUTTON>
                "Renew"
            </span>
        </div>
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

fn period_button(
    option: &'static PeriodOption,
    frame: Signal<Frame>,
    form: FormHandlers,
) -> impl IntoView {
    let period = option.period;
    let is_selected = move || frame.with(|frame| frame.period == period);
    let pressed = move || is_selected().to_string();
    let cannot_act = move || !form.can_act.get();
    let classes = move || cn(&[PERIOD, period_tone_of(is_selected())]);

    view! {
        <button
            type="button"
            aria-pressed=pressed
            disabled=cannot_act
            on:click=move |_| form.on_period_change.run(period)
            class=classes
        >
            {option.label}
        </button>
    }
}

/// The renewal form: the period, the add-on and the total.
#[component]
fn RenewPage(frame: Signal<Frame>, form: FormHandlers) -> impl IntoView {
    let total = Signal::derive(move || frame.with(|frame| total_of(frame.period, frame.has_addon)));
    let has_addon = move || frame.with(|frame| frame.has_addon);
    let checked = move || has_addon().to_string();
    let cannot_act = move || !form.can_act.get();
    let addon_class = move || cn(&[ADDON, pressed_of(form.is_addon_pressed.get())]);
    let box_class = move || cn(&[ADDON_BOX, box_tone_of(has_addon())]);
    let addon_label = format!("Privacy protection, {} a year", format_price(ADDON_PRICE));
    let periods = PERIODS
        .iter()
        .map(|option| period_button(option, frame, form))
        .collect_view();

    view! {
        <div class="flex flex-col gap-3">
            <h3 class="text-sm font-semibold">"Renew tallis.example"</h3>
            <div
                role="group"
                aria-label="Period"
                data-target="period"
                class="bg-foreground/[0.05] flex w-fit gap-0.5 rounded-lg p-0.5"
            >
                {periods}
            </div>
            <button
                type="button"
                role="checkbox"
                aria-checked=checked
                disabled=cannot_act
                on:click=move |_| form.on_toggle_addon.run(())
                class=addon_class
            >
                <span class=box_class>
                    <Show when=has_addon>
                        <CheckIcon class="size-3" stroke_width=2.5 />
                    </Show>
                </span>
                {addon_label}
            </button>
            <div class="flex items-end justify-between gap-3">
                <div class="flex flex-col">
                    <span class="text-muted-foreground">"Total, illustrative"</span>
                    <MotionNumber
                        value=total
                        locale=NumberLocale::EnIe
                        format=PRICE_FORMAT
                        class="text-2xl leading-none font-semibold"
                    />
                </div>
                <span data-target="pay" class=DRAWN_BUTTON>
                    "Pay"
                </span>
            </div>
        </div>
    }
}

/// The page that confirms the renewal.
#[component]
fn DonePage() -> impl IntoView {
    view! {
        <div class="m-auto flex flex-col items-center gap-3 text-center">
            <StatusOrb tone=StatusOrbTone::Success />
            <h3 class="text-sm font-semibold">"Renewed until 12 November 2027"</h3>
            <p class="text-muted-foreground">"A receipt was sent to the account email."</p>
        </div>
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

fn target_in(viewport: &Element, target: Option<PointerTarget>) -> Option<Element> {
    let key = target?.key();
    let selector = format!("[data-target='{key}']");
    let found = viewport.query_selector(&selector);
    found.ok().flatten()
}

/// Puts the pointer on its target, or hides it when the page has none.
fn place_pointer(viewport: &Element, pointer: &HtmlElement, target: Option<PointerTarget>) {
    let style = pointer.style();
    let element = target_in(viewport, target);
    let Some(element) = element else {
        let _ = style.set_property("opacity", "0");
        return;
    };
    let bounds = viewport.get_bounding_client_rect();
    let found = element.get_bounding_client_rect();
    let reach_x = found.width() * REACH_X;
    let reach_y = found.height() * REACH_Y;
    let left = found.left() - bounds.left();
    let top = found.top() - bounds.top();
    let x = left + reach_x;
    let y = top + reach_y;
    let translate = format!("{x}px {y}px");
    let _ = style.set_property("translate", &translate);
    let _ = style.remove_property("opacity");
}

/// Places the pointer again each time the viewport changes size. Dropping
/// it stops watching.
struct PointerWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl PointerWatch {
    fn start(
        viewport: Element,
        pointer: HtmlElement,
        target: Option<PointerTarget>,
    ) -> Option<Self> {
        place_pointer(&viewport, &pointer, target);
        let observed = viewport.clone();
        let on_resize = Closure::<dyn Fn()>::new(move || {
            place_pointer(&viewport, &pointer, target);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&observed);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for PointerWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The browser the agent controls: its address bar, the page of the shown
/// frame, and the agent's named pointer gliding to what it works on.
#[component]
pub fn BrowserFrame(
    frame: Signal<Frame>,
    /// The agent's pointer dims while it waits for the person.
    is_agent_waiting: Signal<bool>,
    form: FormHandlers,
) -> impl IntoView {
    let viewport_ref = NodeRef::<Div>::new();
    let pointer_ref = NodeRef::<Span>::new();
    let watch = StoredValue::new_local(None::<PointerWatch>);
    let color = series_color_of(OPERATOR.series);
    let gem_style = format!("--gem:{color}");
    let pointer_style = format!("color:{color}");
    let target = Memo::new(move |_| frame.with(|frame| frame.pointer));
    let frame_id = Memo::new(move |_| frame.with(|frame| frame.id));
    let page = Memo::new(move |_| frame.with(|frame| frame.page));
    // Effects run after the page has the render, and never on the server.
    Effect::new(move |_| {
        let target = target.get();
        frame_id.track();
        let Some(viewport) = viewport_ref.get() else {
            return;
        };
        let Some(pointer) = pointer_ref.get() else {
            return;
        };
        let viewport: Element = viewport.unchecked_into();
        let pointer: HtmlElement = pointer.unchecked_into();
        let started = PointerWatch::start(viewport, pointer, target);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    let url = move || page.get().url();
    let pointer_class = move || cn(&[POINTER, waiting_tone_of(is_agent_waiting.get())]);
    let pointer_word = move || pointer_word_of(is_agent_waiting.get());
    let viewport_label = format!("Controlled browser, {SITE_NAME}");

    view! {
        <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="bg-foreground/[0.03] flex h-10 items-center gap-2 px-3">
                <CompanyMark seed=SITE_NAME />
                <div class="bg-card dark:bg-foreground/[0.05] flex h-6 min-w-0 flex-1 items-center gap-1.5 rounded-full px-2.5 text-xs">
                    <LockIcon class="text-muted-foreground size-3 shrink-0" />
                    <span class="truncate">{url}</span>
                </div>
            </div>
            <div
                node_ref=viewport_ref
                aria-label=viewport_label
                class="relative flex min-h-[15.5rem] flex-col overflow-hidden p-4 text-xs"
            >
                <Show when=move || page.get() == PageId::Blank>
                    <p class="text-muted-foreground m-auto">"Opening the browser"</p>
                </Show>
                <Show when=move || page.get() == PageId::List>
                    <ListPage />
                </Show>
                <Show when=move || page.get() == PageId::Domain>
                    <DomainPage />
                </Show>
                <Show when=move || page.get() == PageId::Renew>
                    <RenewPage frame=frame form=form />
                </Show>
                <Show when=move || page.get() == PageId::Done>
                    <DonePage />
                </Show>
                <span node_ref=pointer_ref aria-hidden="true" class=pointer_class>
                    <MousePointerIcon class="size-4 fill-current" attr:style=pointer_style />
                    <span
                        style=gem_style
                        class="gem-plate mt-3 rounded-full px-1.5 py-0.5 text-[10px] font-medium whitespace-nowrap"
                    >
                        {pointer_word}
                    </span>
                </span>
            </div>
        </div>
    }
}
