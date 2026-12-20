//! The steps of one client, as `app/mcp/_components/client-guide.tsx` draws
//! them, with the client's own documentation linked at the top.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowUpRightIcon;

use super::client_mark::client_mark_of;
use super::content::{Client, SERVER_COMMAND, SERVER_NAME, SetupStep, Source, inline_parts_of};
use super::snippet_block::snippet_block_of;
use crate::site::copy_field::CopyField;

fn inline_part_of((is_code, part): (bool, &'static str)) -> Element {
    if is_code {
        return rsx! {
            code { class: "bg-foreground/[0.06] rounded-sm px-1 py-0.5 font-mono text-[12px]",
                "{part}"
            }
        };
    }
    rsx! { "{part}" }
}

/// The values to type into a client that asks for them in a form.
#[component]
fn ServerFields() -> Element {
    rsx! {
        dl { class: "grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-6 gap-y-2 text-[13px]",
            dt { class: "text-muted-foreground", "Name" }
            dd { "{SERVER_NAME}" }
            dt { class: "text-muted-foreground", "Transport" }
            dd { "stdio" }
            dt { class: "text-muted-foreground", "Command" }
            dd { class: "min-w-0",
                CopyField { value: SERVER_COMMAND, label: "Copy the server command" }
            }
            dt { class: "text-muted-foreground", "Authentication" }
            dd { "None" }
        }
    }
}

fn step_body_of(step: &'static SetupStep) -> Element {
    let parts = inline_parts_of(step.text).into_iter();
    rsx! {
        div { class: "flex min-w-0 flex-col gap-3",
            p { class: "text-[13px] leading-relaxed text-pretty", {parts.map(inline_part_of)} }
            if step.shows_fields {
                ServerFields {}
            }
            if let Some(snippet) = &step.snippet {
                {snippet_block_of(snippet)}
            }
        }
    }
}

fn numbered_step_of((index, step): (usize, &'static SetupStep)) -> Element {
    let number = index + 1;
    rsx! {
        li { class: "grid grid-cols-[auto_minmax(0,1fr)] items-start gap-x-3",
            span { class: "keycap-3d text-muted-foreground flex size-6 items-center justify-center rounded-md text-xs font-medium tabular-nums",
                "{number}"
            }
            {step_body_of(step)}
        }
    }
}

fn steps_view_of(steps: &'static [SetupStep]) -> Element {
    if let [only_step] = steps {
        return step_body_of(only_step);
    }
    let steps = steps.iter().enumerate();
    rsx! {
        ol { class: "flex flex-col gap-5", {steps.map(numbered_step_of)} }
    }
}

fn source_link_of(source: &'static Source) -> Element {
    let label = source.label;
    rsx! {
        a {
            href: source.url,
            target: "_blank",
            rel: "noreferrer",
            class: "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 ms-auto inline-flex items-center gap-1 rounded-md text-xs transition-colors duration-150 outline-none focus-visible:ring-[3px]",
            "{label}"
            span { class: "sr-only", ", opens in a new tab" }
            ArrowUpRightIcon { class: "size-3.5" }
        }
    }
}

pub fn client_guide_of(client: &'static Client) -> Element {
    let name = client.name;
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex flex-col gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex flex-wrap items-center gap-x-2.5 gap-y-2",
                {client_mark_of(client.mark)}
                h3 { class: "text-sm font-medium", "{name}" }
                if let Some(source) = &client.source {
                    {source_link_of(source)}
                }
            }
            {steps_view_of(client.steps)}
            if let Some(note) = client.note {
                p { class: "text-muted-foreground text-xs text-pretty", "{note}" }
            }
        }
    }
}
