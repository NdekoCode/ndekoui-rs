use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftIcon, ArrowRightIcon, ThumbsDownIcon, ThumbsUpIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Article, Part};
use super::model::{Reader, Verdict, thanks_of};

const TURN: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col gap-1 rounded-lg p-3 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[component]
fn PartSection(part: &'static Part) -> impl IntoView {
    let steps = part
        .steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            view! {
                <li class="flex items-start gap-2.5 text-sm">
                    <span
                        aria-hidden="true"
                        class="bg-foreground/[0.06] text-muted-foreground flex size-5 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums"
                    >
                        {index + 1}
                    </span>
                    {*step}
                </li>
            }
        })
        .collect_view();
    let has_steps = !part.steps.is_empty();
    let list = has_steps.then(|| view! { <ol class="mt-1 flex flex-col gap-2">{steps}</ol> });
    view! {
        <section id=part.id class="flex scroll-mt-6 flex-col gap-2">
            <h2 class="text-base font-semibold">{part.title}</h2>
            <p class="text-sm leading-relaxed text-pretty">{part.text}</p>
            {list}
        </section>
    }
}

#[component]
fn Verdicts(reader: RwSignal<Reader>) -> impl IntoView {
    let verdict = Memo::new(move |_| reader.with(Reader::verdict));
    move || {
        if let Some(verdict) = verdict.get() {
            return view! {
                <p class="text-muted-foreground flex h-8 items-center text-[13px]">
                    {thanks_of(verdict)}
                </p>
            }
            .into_any();
        }
        view! {
            <div class="flex flex-wrap items-center gap-2">
                <p class="text-muted-foreground text-[13px]">"Did this page help"</p>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| reader.update(|reader| reader.judge(Verdict::Helpful))
                >
                    <ThumbsUpIcon />
                    "It helped"
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| reader.update(|reader| reader.judge(Verdict::Unclear))
                >
                    <ThumbsDownIcon />
                    "Still unclear"
                </Button>
            </div>
        }
        .into_any()
    }
}

#[component]
fn Turns(reader: RwSignal<Reader>) -> impl IntoView {
    let previous = move || {
        let article = reader.with(Reader::previous);
        article.map(|article| {
            view! {
                <button
                    type="button"
                    class=cn(&[TURN, "text-left"])
                    on:click=move |_| reader.update(|reader| reader.open(article.id))
                >
                    <span class="text-muted-foreground flex items-center gap-1 text-xs">
                        <ArrowLeftIcon class="size-3.5" />
                        "Before"
                    </span>
                    <span class="truncate text-[13px] font-medium">{article.title}</span>
                </button>
            }
        })
    };
    let next = move || {
        let article = reader.with(Reader::next);
        article.map(|article| {
            view! {
                <button
                    type="button"
                    class=cn(&[TURN, "col-start-2 items-end text-right"])
                    on:click=move |_| reader.update(|reader| reader.open(article.id))
                >
                    <span class="text-muted-foreground flex items-center gap-1 text-xs">
                        "After"
                        <ArrowRightIcon class="size-3.5" />
                    </span>
                    <span class="max-w-full truncate text-[13px] font-medium">
                        {article.title}
                    </span>
                </button>
            }
        })
    };
    view! {
        <nav aria-label="Neighbor pages" class="grid grid-cols-2 gap-2">
            {previous}
            {next}
        </nav>
    }
}

#[component]
pub fn ArticlePage(article: &'static Article, reader: RwSignal<Reader>) -> impl IntoView {
    let parts = article
        .parts
        .iter()
        .map(|part| view! { <PartSection part=part /> })
        .collect_view();
    view! {
        <article class="mx-auto flex w-full max-w-2xl min-w-0 flex-1 flex-col gap-8 px-5 py-8 transition-opacity duration-200 starting:opacity-0">
            <div class="flex flex-col gap-2">
                <p class="text-muted-foreground text-xs font-medium">{article.section}</p>
                <h1 class="text-2xl font-semibold text-balance">{article.title}</h1>
                <p class="text-muted-foreground text-[15px] leading-relaxed text-pretty">
                    {article.lead}
                </p>
            </div>
            {parts}
            <Verdicts reader=reader />
            <Turns reader=reader />
        </article>
    }
}
