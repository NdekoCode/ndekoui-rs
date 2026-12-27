use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowDownLeftIcon, ArrowUpRightIcon, ExchangeIcon, Icon, IconProps};

use super::choice_menu::Choice;
use super::data::{TOKENS, Token};
use super::model::{MoveKind, MoveRow, MoveState};

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub fn token_choices() -> Vec<Choice> {
    let tokens = TOKENS.iter();
    let choices = tokens.map(|token| Choice::new(token.symbol, token.symbol));
    choices.collect()
}

fn icon_of(kind: MoveKind) -> Icon {
    match kind {
        MoveKind::Received => ArrowDownLeftIcon,
        MoveKind::Sent => ArrowUpRightIcon,
        MoveKind::Swapped => ExchangeIcon,
    }
}

fn line_look_of(state: MoveState) -> &'static str {
    match state {
        MoveState::Pending => "text-warning-foreground truncate text-xs",
        MoveState::Done => "text-muted-foreground truncate text-xs",
        MoveState::Failed => "text-destructive-ink truncate text-xs",
    }
}

fn tint_of(token: &Token) -> String {
    let series = token.series;
    let ground = format!("color-mix(in oklab, {series} 22%, var(--card))");
    let ink = format!("color-mix(in oklab, {series} 50%, var(--foreground))");
    format!("background-color:{ground};color:{ink}")
}

#[component]
pub fn TokenMark(token: &'static Token) -> impl IntoView {
    let initial = &token.symbol[..1];
    view! {
        <span
            aria-hidden="true"
            class="flex size-9 shrink-0 items-center justify-center rounded-full text-sm font-semibold"
            style=tint_of(token)
        >
            {initial}
        </span>
    }
}

#[component]
pub fn MoveItem(row: MoveRow) -> impl IntoView {
    view! {
        <li class="flex items-center gap-3 px-3 py-2.5 text-[13px]">
            <span
                aria-hidden="true"
                class="bg-foreground/[0.06] text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-full [&>svg]:size-4"
            >
                {icon_of(row.kind)(IconProps::builder().build())}
            </span>
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate font-medium">{row.title}</span>
                <span class=line_look_of(row.state)>{row.line}</span>
            </span>
            <span class="flex shrink-0 flex-col text-end tabular-nums">
                <span class="font-medium">{row.amount}</span>
                <span class="text-muted-foreground text-xs">{row.worth}</span>
            </span>
        </li>
    }
}

#[component]
pub fn DetailRow(label: &'static str, #[prop(into)] value: Signal<String>) -> impl IntoView {
    view! {
        <div class="flex items-baseline justify-between gap-4 text-[13px]">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="min-w-0 truncate text-end font-medium tabular-nums">
                {move || value.get()}
            </dd>
        </div>
    }
}

#[component]
pub fn PageCard(title: &'static str, line: &'static str, children: Children) -> impl IntoView {
    view! {
        <section
            aria-label=title
            class=cn(&[CARD, "mx-auto flex w-full max-w-md flex-col gap-5 p-5"])
        >
            <div class="flex flex-col gap-0.5">
                <h1 class="text-base font-semibold">{title}</h1>
                <p class="text-muted-foreground text-[13px] text-pretty">{line}</p>
            </div>
            {children()}
        </section>
    }
}
