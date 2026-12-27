use leptos::prelude::*;
use ndekoui_leptos::icons::{FileTextIcon, PanelLeftIcon, PanelRightIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::{ChatContainerContent, ChatContainerRoot};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::streamed_text::StreamCaret;

use super::composer::Composer;
use super::data::{FILES, SUGGESTIONS};
use super::model::{Author, Studio, Turn};

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] ms-auto flex max-w-[85%] flex-col gap-2 rounded-2xl px-3.5 py-2.5 text-sm";

fn file_names_of(ids: &[u32]) -> Vec<&'static str> {
    let attached = FILES.iter().filter(|file| ids.contains(&file.id));
    attached.map(|file| file.name).collect()
}

#[component]
fn PersonTurn(turn: Turn) -> impl IntoView {
    let names = file_names_of(&turn.files);
    let quote = turn.quote.map(|quote| {
        view! {
            <blockquote class="border-primary/60 text-muted-foreground line-clamp-3 border-s-2 ps-2.5 text-[13px]">
                {quote}
            </blockquote>
        }
    });
    let files = names
        .into_iter()
        .map(|name| {
            view! {
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    <FileTextIcon class="size-3.5 shrink-0" />
                    {name}
                </span>
            }
        })
        .collect_view();
    view! {
        <div class=PERSON_BUBBLE>
            {quote} <p class="whitespace-pre-wrap">{turn.text}</p> {files}
        </div>
    }
}

#[component]
fn ModelTurn(turn: Turn, on_open: Callback<usize>) -> impl IntoView {
    let version = turn.version.map(|version| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_| on_open.run(version)
            >
                <FileTextIcon />
                "Open version "
                {version}
            </Button>
        }
    });
    view! {
        <div class="flex flex-col items-start gap-2 text-sm">
            <Markdown text=turn.text />
            {version}
        </div>
    }
}

fn turn_view_of(turn: Turn, on_open: Callback<usize>) -> AnyView {
    if turn.author == Author::Person {
        return view! { <PersonTurn turn=turn /> }.into_any();
    }
    view! { <ModelTurn turn=turn on_open=on_open /> }.into_any()
}

#[component]
fn EmptyThread(studio: RwSignal<Studio>) -> impl IntoView {
    let project = move || studio.with(Studio::project_name);
    let suggestions = SUGGESTIONS
        .into_iter()
        .map(|suggestion| {
            view! {
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_| studio.update(|studio| studio.use_suggestion(suggestion))
                >
                    {suggestion}
                </Button>
            }
        })
        .collect_view();
    view! {
        <div class="flex min-h-0 flex-1 flex-col items-center justify-center gap-4 overflow-y-auto px-6 text-center">
            <div class="flex flex-col gap-1">
                <h2 class="text-lg font-semibold text-balance">"What should change on the page?"</h2>
                <p class="text-muted-foreground text-[13px]">
                    "This chat reads the canvas and files of " {project} "."
                </p>
            </div>
            <div class="flex flex-wrap justify-center gap-2">{suggestions}</div>
        </div>
    }
}

#[component]
pub fn Thread(studio: RwSignal<Studio>) -> impl IntoView {
    let title = move || studio.with(Studio::chat_title);
    let project = move || studio.with(Studio::project_name);
    let turns = Memo::new(move |_| studio.with(Studio::turns));
    let is_empty = Memo::new(move |_| turns.with(Vec::is_empty));
    let is_streaming = Memo::new(move |_| studio.with(Studio::is_streaming));
    let streamed = move || studio.with(Studio::streamed_text);
    let open_version = Callback::new(move |version: usize| {
        studio.update(|studio| studio.show_version(version));
    });
    let rows = move || {
        let shown = turns.get();
        shown
            .into_iter()
            .map(|turn| {
                view! { <div class="flex flex-col">{turn_view_of(turn, open_version)}</div> }
            })
            .collect_view()
    };
    let content = move || {
        if is_empty.get() {
            return view! { <EmptyThread studio=studio /> }.into_any();
        }
        view! {
            <ChatContainerRoot class="min-h-0 flex-1">
                <ChatContainerContent class="mx-auto flex w-full max-w-2xl flex-col gap-6 px-4 py-4">
                    {rows}
                    <Show when=move || is_streaming.get()>
                        <p class="text-sm leading-relaxed">{streamed} " " <span class="relative"><StreamCaret /></span></p>
                    </Show>
                </ChatContainerContent>
            </ChatContainerRoot>
        }
        .into_any()
    };
    view! {
        <header class="flex h-12 shrink-0 items-center gap-2 px-3 @3xl:px-5">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Open projects and files"
                on_click=move |_| studio.update(|studio| studio.is_side_open = true)
                class="@3xl:hidden"
            >
                <PanelLeftIcon />
            </Button>
            <div class="flex min-w-0 flex-1 flex-col leading-tight">
                <h1 class="truncate text-[13px] font-medium">{title}</h1>
                <p class="text-muted-foreground truncate text-xs">{project}</p>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Open the canvas"
                on_click=move |_| studio.update(|studio| studio.is_canvas_open = true)
                class="@6xl:hidden"
            >
                <PanelRightIcon />
            </Button>
        </header>
        {content}
        <Composer studio=studio />
    }
}
