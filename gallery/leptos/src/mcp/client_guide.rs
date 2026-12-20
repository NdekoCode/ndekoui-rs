//! The steps of one client, as `app/mcp/_components/client-guide.tsx` draws
//! them, with the client's own documentation linked at the top.

use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowUpRightIcon;

use super::client_mark::client_mark_of;
use super::content::{Client, SERVER_COMMAND, SERVER_NAME, SetupStep, inline_parts_of};
use super::snippet_block::SnippetBlock;
use crate::site::copy_field::CopyField;

fn inline_part_of((is_code, part): (bool, &'static str)) -> AnyView {
    if is_code {
        return view! {
            <code class="bg-foreground/[0.06] rounded-sm px-1 py-0.5 font-mono text-[12px]">
                {part}
            </code>
        }
        .into_any();
    }
    part.into_any()
}

/// The values to type into a client that asks for them in a form.
#[component]
fn ServerFields() -> impl IntoView {
    view! {
        <dl class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-6 gap-y-2 text-[13px]">
            <dt class="text-muted-foreground">"Name"</dt>
            <dd>{SERVER_NAME}</dd>
            <dt class="text-muted-foreground">"Transport"</dt>
            <dd>"stdio"</dd>
            <dt class="text-muted-foreground">"Command"</dt>
            <dd class="min-w-0">
                <CopyField value=SERVER_COMMAND label="Copy the server command" />
            </dd>
            <dt class="text-muted-foreground">"Authentication"</dt>
            <dd>"None"</dd>
        </dl>
    }
}

#[component]
fn StepBody(step: &'static SetupStep) -> impl IntoView {
    let parts = inline_parts_of(step.text).into_iter();
    let text = parts.map(inline_part_of).collect_view();
    let fields = step.shows_fields.then(|| view! { <ServerFields /> });
    let snippet = step.snippet.as_ref();
    let snippet = snippet.map(|snippet| view! { <SnippetBlock snippet /> });
    view! {
        <div class="flex min-w-0 flex-col gap-3">
            <p class="text-[13px] leading-relaxed text-pretty">{text}</p>
            {fields}
            {snippet}
        </div>
    }
}

fn numbered_step_of((index, step): (usize, &'static SetupStep)) -> impl IntoView {
    let number = index + 1;
    view! {
        <li class="grid grid-cols-[auto_minmax(0,1fr)] items-start gap-x-3">
            <span class="keycap-3d text-muted-foreground flex size-6 items-center justify-center rounded-md text-xs font-medium tabular-nums">
                {number}
            </span>
            <StepBody step />
        </li>
    }
}

fn steps_view_of(steps: &'static [SetupStep]) -> AnyView {
    if let [only_step] = steps {
        return view! { <StepBody step=only_step /> }.into_any();
    }
    let steps = steps.iter().enumerate();
    let steps = steps.map(numbered_step_of).collect_view();
    view! { <ol class="flex flex-col gap-5">{steps}</ol> }.into_any()
}

fn source_link_of(name: &str, url: &'static str) -> impl IntoView {
    let label = format!("{name} docs");
    view! {
        <a
            href=url
            target="_blank"
            rel="noreferrer"
            class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 ms-auto inline-flex items-center gap-1 rounded-md text-xs transition-colors duration-150 outline-none focus-visible:ring-[3px]"
        >
            {label}
            <span class="sr-only">", opens in a new tab"</span>
            <ArrowUpRightIcon class="size-3.5" />
        </a>
    }
}

#[component]
pub fn ClientGuide(client: &'static Client) -> impl IntoView {
    let source = client.source_url;
    let source_link = source.map(|url| source_link_of(client.name, url));
    let note = client.note.map(|note| {
        view! { <p class="text-muted-foreground text-xs text-pretty">{note}</p> }
    });
    view! {
        <div class="bg-card hairline-ring ring-border flex flex-col gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex flex-wrap items-center gap-x-2.5 gap-y-2">
                {client_mark_of(client.mark)}
                <h3 class="text-sm font-medium">{client.name}</h3>
                {source_link}
            </div>
            {steps_view_of(client.steps)}
            {note}
        </div>
    }
}
