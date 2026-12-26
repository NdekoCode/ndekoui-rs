use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{BoxIcon, FingerprintIcon, LoaderCircleIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::auth_card::{
    AuthCard, AuthDivider, AuthHead, AuthMark, ErrorPresence, SubmitButton,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const WORK_MS: u64 = 1100;

const PROVIDER: &str = "relative w-full";

const LAST_USED: &str = "bg-[color-mix(in_oklab,var(--primary)_12%,var(--card))] text-primary-ink absolute -top-2.5 right-2 rounded-sm px-1.5 py-0.5 text-[11px] leading-none font-medium";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Google,
    GitHub,
    Passkey,
    Email,
}

struct Provider {
    way: Way,
    brand: BrandSlug,
    label: &'static str,
    is_last_used: bool,
}

const PROVIDERS: [Provider; 2] = [
    Provider {
        way: Way::Google,
        brand: BrandSlug::Google,
        label: "Google",
        is_last_used: true,
    },
    Provider {
        way: Way::GitHub,
        brand: BrandSlug::GitHub,
        label: "GitHub",
        is_last_used: false,
    },
];

fn notice_of(way: Way) -> &'static str {
    match way {
        Way::Google => "Google would open here",
        Way::GitHub => "GitHub would open here",
        Way::Passkey => "Your device would ask for your passkey here",
        Way::Email => "The password step would open here",
    }
}

fn problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter your email".to_string());
    }
    let has_at = trimmed.contains('@');
    let has_dot = trimmed.contains('.');
    let is_complete = has_at && has_dot;
    if !is_complete {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

fn provider_glyph(provider: &'static Provider, busy: RwSignal<Option<Way>>) -> impl IntoView {
    let is_opening = move || busy.get() == Some(provider.way);
    let logo = move || view! { <BrandLogo brand=provider.brand /> };
    view! {
        <Show when=is_opening fallback=logo>
            <LoaderCircleIcon class="animate-spin" />
        </Show>
    }
}

fn provider_view(provider: &'static Provider, busy: RwSignal<Option<Way>>) -> impl IntoView {
    let is_busy = Signal::derive(move || busy.get().is_some());
    let open = move |_: ev::MouseEvent| busy.set(Some(provider.way));
    view! {
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            disabled=is_busy
            class=PROVIDER
            on_click=open
        >
            {provider_glyph(provider, busy)}
            {provider.label}
            {provider.is_last_used.then(|| view! { <span class=LAST_USED>"Last used"</span> })}
        </Button>
    }
}

#[component]
pub fn AuthKit01() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(None::<Way>);
    let is_busy = Signal::derive(move || busy.get().is_some());
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let is_sending = Signal::derive(move || busy.get() == Some(Way::Email));
    let is_asking_passkey = move || busy.get() == Some(Way::Passkey);

    Effect::new(move |_| {
        let Some(way) = busy.get() else {
            return;
        };
        let finish = move || {
            busy.set(None);
            toast::message(notice_of(way), ToastOptions::new());
        };
        let timer = start_timeout(finish, WORK_MS);
        on_cleanup(move || timer.clear());
    });

    let change_email = move |value: String| {
        email.set(value);
        error.set(None);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if busy.get_untracked().is_some() {
            return;
        }
        let problem = email.with_untracked(|text| problem_of(text));
        let is_ready = problem.is_none();
        error.set(problem);
        if is_ready {
            busy.set(Some(Way::Email));
        }
    };
    let sign_up = move |_: ev::MouseEvent| {
        toast::message("The sign up screen would open here", ToastOptions::new());
    };
    let ask_passkey = move |_: ev::MouseEvent| busy.set(Some(Way::Passkey));
    let providers = PROVIDERS
        .iter()
        .map(move |provider| provider_view(provider, busy));

    view! {
        <AuthCard footer=move || {
            view! {
                "New to Halden? "
                <Button variant=ButtonVariant::Link class="h-auto px-0" on_click=sign_up>
                    "Create an account"
                </Button>
            }
        }>
            <AuthHead
                mark=|| view! { <AuthMark><BoxIcon /></AuthMark> }
                title="Sign in to Halden"
            >
                "Welcome back. Choose how you want to continue."
            </AuthHead>
            <div class="grid grid-cols-2 gap-2">{providers.collect_view()}</div>
            <AuthDivider label="or with your email" />
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <Field invalid=has_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Email"</FieldLabel>
                    <Input
                        attr:r#type="email"
                        attr:inputmode="email"
                        attr:autocomplete="username webauthn"
                        attr:placeholder="name@company.com"
                        value=email
                        on_value_change=change_email
                    />
                    <ErrorPresence error=error />
                </Field>
                <SubmitButton
                    label="Continue"
                    working_label="Checking"
                    is_working=is_sending
                    disabled=is_busy
                />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Lg
                    disabled=is_busy
                    on_click=ask_passkey
                >
                    <Show
                        when=is_asking_passkey
                        fallback=|| view! { <FingerprintIcon /> }
                    >
                        <LoaderCircleIcon class="animate-spin" />
                    </Show>
                    "Use a passkey"
                </Button>
            </form>
        </AuthCard>
    }
}
