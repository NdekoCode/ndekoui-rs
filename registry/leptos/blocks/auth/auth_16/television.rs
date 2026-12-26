use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlayIcon, RefreshCwIcon};

use crate::components::ui::auth_card::{StepSwap, clock_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{FILMS, LINK_PAGE, PERSON, PRODUCT_NAME, Screen, code_at};

const SET: &str = "bg-foreground/[0.08] hairline-ring ring-foreground/15 rounded-2xl p-2";

const PANEL: &str = "bg-background relative isolate flex min-h-[25rem] flex-col justify-center overflow-hidden rounded-lg p-6 sm:p-10";

#[component]
fn WaitingScreen(
    turn: RwSignal<usize>,
    seconds: RwSignal<u32>,
    on_new_code: Callback<()>,
) -> impl IntoView {
    let code = Signal::derive(move || code_at(turn.get()));
    let clock_line = move || {
        let clock = clock_of(seconds.get());
        format!("Changes in {clock}")
    };
    let link = Signal::derive(move || format!("https://{LINK_PAGE}?code={}", code.get()));
    let label = Signal::derive(move || format!("Sign-in code {}", code.get()));
    view! {
        <div class="flex flex-col items-center gap-8 sm:flex-row sm:justify-between">
            <div class="flex min-w-0 flex-col gap-5 text-center sm:text-left">
                <p class="text-xl font-semibold text-balance">"Sign in with your phone"</p>
                <p class="text-muted-foreground text-sm text-pretty">
                    "Scan the square, or open "
                    <span class="text-foreground font-medium">{LINK_PAGE}</span>
                    " and type"
                </p>
                <p class="text-3xl font-semibold tabular-nums sm:text-4xl">
                    {move || code.get()}
                </p>
                <div class="flex flex-wrap items-center justify-center gap-3 sm:justify-start">
                    <p class="text-muted-foreground text-xs tabular-nums">{clock_line}</p>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| on_new_code.run(())
                    >
                        <RefreshCwIcon />
                        "New code"
                    </Button>
                </div>
            </div>
            <QrCode value=link label=label />
        </div>
    }
}

#[component]
fn StoppedScreen(is_denied: bool, on_new_code: Callback<()>) -> impl IntoView {
    let tone = match is_denied {
        true => StatusOrbTone::Error,
        false => StatusOrbTone::Warning,
    };
    let title = match is_denied {
        true => "This television was refused",
        false => "The code has expired",
    };
    let line = match is_denied {
        true => "Someone said no on the phone. Nobody was signed in.",
        false => "Codes last a short while so nobody else can use yours.",
    };
    view! {
        <div class="flex flex-col items-center gap-4 text-center">
            <StatusOrb tone=tone />
            <p class="text-xl font-semibold text-balance">{title}</p>
            <p class="text-muted-foreground text-sm text-pretty">{line}</p>
            <Button
                size=ButtonSize::Lg
                on_click=move |_: ev::MouseEvent| on_new_code.run(())
            >
                "Show a new code"
            </Button>
        </div>
    }
}

fn film_view((name, color): (&'static str, &'static str)) -> impl IntoView {
    let fill = format!("background:{color}");
    view! {
        <div class="flex min-w-0 flex-col gap-2">
            <span
                aria-hidden="true"
                class="flex aspect-[3/4] items-center justify-center rounded-lg text-white"
                style=fill
            >
                <PlayIcon class="size-6 opacity-80" />
            </span>
            <p class="truncate text-xs font-medium">{name}</p>
        </div>
    }
}

#[component]
fn HomeScreen(on_sign_out: Callback<()>) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-6">
            <div class="flex flex-wrap items-center gap-3">
                <Avatar seed=PERSON class="size-10" />
                <p class="min-w-0 flex-1 truncate text-lg font-semibold">
                    {format!("Good evening, {PERSON}")}
                </p>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| on_sign_out.run(())
                >
                    "Sign out"
                </Button>
            </div>
            <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
                {FILMS.map(film_view).collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn Television(
    screen: RwSignal<Screen>,
    turn: RwSignal<usize>,
    seconds: RwSignal<u32>,
    #[prop(into)] on_new_code: Callback<()>,
) -> impl IntoView {
    let step_key = Signal::derive(move || screen.get().key());
    let shown_screen = move || match screen.get() {
        Screen::Waiting => {
            view! { <WaitingScreen turn=turn seconds=seconds on_new_code=on_new_code /> }.into_any()
        }
        Screen::Expired => {
            view! { <StoppedScreen is_denied=false on_new_code=on_new_code /> }.into_any()
        }
        Screen::Denied => {
            view! { <StoppedScreen is_denied=true on_new_code=on_new_code /> }.into_any()
        }
        Screen::SignedIn => view! { <HomeScreen on_sign_out=on_new_code /> }.into_any(),
    };
    view! {
        <section aria-label=format!("{PRODUCT_NAME} on the television") class="w-full">
            <div class=SET>
                <div class=PANEL>
                    <Wash shape=WashShape::Cover />
                    <StepSwap step_key=step_key>{shown_screen}</StepSwap>
                </div>
            </div>
            <div aria-hidden="true" class="mx-auto flex w-1/3 justify-between">
                <span class="bg-foreground/20 h-4 w-1.5 rounded-b-full"></span>
                <span class="bg-foreground/20 h-4 w-1.5 rounded-b-full"></span>
            </div>
        </section>
    }
}
