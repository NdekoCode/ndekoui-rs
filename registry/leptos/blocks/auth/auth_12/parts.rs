#![allow(dead_code, reason = "a page uses only some of the parts")]

use leptos::html::{H1, Input as InputElement};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FocusOptions, HtmlElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{Icon, IconProps};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

const FIRST_PROBLEM: &str = "[data-auth-page] [aria-invalid=\"true\"]";

const PAGE_TITLE: &str = "[data-auth-page] :is(h1, h2)";

const NOTE: &str =
    "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs text-pretty";

const TITLE_BLOCK: &str = "flex flex-col gap-1.5";

const MARK: &str =
    "keycap-3d text-foreground flex size-8 shrink-0 items-center justify-center rounded-lg";

pub fn glyph(icon: Icon, class: &'static str) -> AnyView {
    icon(IconProps::builder().class(class).build())
}

pub fn focus_problem() {
    request_animation_frame(|| {
        let Ok(Some(field)) = document().query_selector(FIRST_PROBLEM) else {
            return;
        };
        let Ok(field) = field.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = field.focus();
    });
}

pub fn focus_title() {
    request_animation_frame(|| {
        let Ok(Some(title)) = document().query_selector(PAGE_TITLE) else {
            return;
        };
        let Ok(title) = title.dyn_into::<HtmlElement>() else {
            return;
        };
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = title.focus_with_options(&options);
    });
}

pub fn use_delay(is_waiting: RwSignal<bool>, delay_ms: u64, on_end: impl Fn() + Copy + 'static) {
    Effect::new(move |_| {
        if !is_waiting.get() {
            return;
        }
        let timer = start_timeout(on_end, delay_ms);
        on_cleanup(move || timer.clear());
    });
}

#[component]
pub fn BrandLine(name: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="flex items-center gap-2.5">
            <span aria-hidden="true" class=MARK>
                {children()}
            </span>
            <span class="text-sm font-semibold">{name}</span>
        </div>
    }
}

#[component]
pub fn StepTitle(
    #[prop(into)] title: Signal<String>,
    #[prop(optional)] takes_focus: bool,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let title_ref = NodeRef::<H1>::new();
    Effect::new(move |_| {
        if !takes_focus {
            return;
        }
        let Some(heading) = title_ref.get() else {
            return;
        };
        let _ = heading.focus();
    });
    view! {
        <div class=cn(&[TITLE_BLOCK, class])>
            <h1
                node_ref=title_ref
                tabindex="-1"
                class="text-xl font-semibold text-balance outline-none"
            >
                {move || title.get()}
            </h1>
            <div class="text-muted-foreground text-[13px] text-pretty">{children()}</div>
        </div>
    }
}

#[component]
pub fn PreviewNote(
    #[prop(into)] text: Signal<String>,
    #[prop(into, optional)] secret: MaybeProp<String>,
) -> impl IntoView {
    let secret_view = move || {
        let secret = secret.get()?;
        let shown = view! {
            " "
            <span class="text-foreground font-medium [overflow-wrap:anywhere] tabular-nums">{secret}</span>
        };
        Some(shown)
    };
    view! {
        <p class=NOTE>
            {move || text.get()}
            {secret_view}
        </p>
    }
}

#[component]
pub fn TextField(
    label: &'static str,
    value: RwSignal<String>,
    error: RwSignal<Option<String>>,
    #[prop(default = "text")] kind: &'static str,
    #[prop(default = "off")] autocomplete: &'static str,
    #[prop(optional)] placeholder: &'static str,
    #[prop(optional)] hint: Option<&'static str>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(optional)] takes_focus: bool,
) -> impl IntoView {
    let input_ref = NodeRef::<InputElement>::new();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let change = move |next: String| {
        value.set(next);
        error.set(None);
    };
    Effect::new(move |_| {
        if !takes_focus {
            return;
        }
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    let hint_view = hint.map(|hint| {
        view! { <FieldDescription class="pt-1.5">{hint}</FieldDescription> }
    });
    view! {
        <Field invalid=has_error class="gap-0">
            <FieldLabel class="mb-1.5">{label}</FieldLabel>
            <Input
                node_ref=input_ref
                attr:r#type=kind
                attr:autocomplete=autocomplete
                attr:placeholder=placeholder
                attr:readonly=move || read_only.get()
                value=value
                on_value_change=change
            />
            <ErrorPresence error=error />
            {hint_view}
        </Field>
    }
}
