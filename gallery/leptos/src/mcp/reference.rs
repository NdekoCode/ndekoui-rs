//! What follows the setup: the tools the server gives, why to connect it,
//! requests to copy and the questions people ask, as the components of
//! `app/mcp/_components` draw them.

use leptos::prelude::*;
use ndekoui_leptos::icons::{Icon, IconProps, LockIcon, NetworkIcon};

use super::content::{EXAMPLE_PROMPTS, PROMPTS, Prompt, QUESTIONS, Question, TOOLS, Tool};
use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::home::section_heading::SectionHeading;
use crate::kit::page::count_label_of;
use crate::site::copy_button::CopyButton;

const SPLIT_SECTION: &str = "grid gap-10 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]";

const TILE: &str = "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

struct ValuePoint {
    title: &'static str,
    body: &'static str,
    icon: Icon,
}

const POINTS: [ValuePoint; 2] = [
    ValuePoint {
        title: "Works where you already build",
        body: "One command for every client on this page, from a terminal agent to a code editor. The same tools answer everywhere, so what your agent learns in Cursor holds in Claude Code.",
        icon: NetworkIcon,
    },
    ValuePoint {
        title: "Read-only: it never changes your project",
        body: "The server answers with names, source and commands, and holds no key to your accounts. Files change only when your agent runs the cargo ndekoui command, the same way they would if you ran it.",
        icon: LockIcon,
    },
];

fn tool_tile_of(tool: &'static Tool) -> impl IntoView {
    view! {
        <li class=TILE>
            <div class="flex flex-col gap-1">
                <h3 class="font-mono text-sm font-medium">{tool.name}</h3>
                <p class="text-muted-foreground text-[13px] text-pretty">{tool.summary}</p>
            </div>
            <dl class="mt-auto grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs">
                <dt class="text-muted-foreground">"Takes"</dt>
                <dd>{tool.takes}</dd>
                <dt class="text-muted-foreground">"Returns"</dt>
                <dd>{tool.returns}</dd>
            </dl>
        </li>
    }
}

fn prompt_tile_of(prompt: &'static Prompt) -> impl IntoView {
    view! {
        <li class=TILE>
            <div class="flex flex-col gap-1">
                <h3 class="text-sm font-medium">{prompt.title}</h3>
                <p class="text-muted-foreground text-[13px] text-pretty">{prompt.description}</p>
            </div>
            <dl class="mt-auto grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs">
                <dt class="text-muted-foreground">"Name"</dt>
                <dd class="font-mono">{prompt.name}</dd>
                <dt class="text-muted-foreground">"Asks for"</dt>
                <dd>{prompt.takes}</dd>
            </dl>
        </li>
    }
}

#[component]
pub fn ToolsSection() -> impl IntoView {
    let tool_count = count_label_of(TOOLS.len(), "tool", "tools");
    let prompt_count = count_label_of(PROMPTS.len(), "prompt", "prompts");
    let counts = format!("{tool_count} and {prompt_count}");
    let tools = TOOLS.iter().map(tool_tile_of).collect_view();
    let prompts = PROMPTS.iter().map(prompt_tile_of).collect_view();
    view! {
        <section aria-labelledby="tools-title" class="flex flex-col gap-8">
            <SectionHeading
                id="tools-title"
                eyebrow=counts
                title="What your agent can ask for"
                description="Every tool reads and none writes. Your agent gets data and commands back, and you decide what runs."
            />
            <div class="flex flex-col gap-10">
                <ul class="grid gap-3 sm:grid-cols-2">{tools}</ul>
                <div class="flex flex-col gap-3">
                    <h3 class="text-sm font-medium">"Prompts that come with it"</h3>
                    <ul class="grid gap-3 sm:grid-cols-2">{prompts}</ul>
                </div>
            </div>
        </section>
    }
}

fn value_point_of(point: &'static ValuePoint) -> impl IntoView {
    let props = IconProps::builder().build();
    let glyph = (point.icon)(props);
    view! {
        <li class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1">
            <span class="keycap-3d text-muted-foreground row-span-2 flex size-8 items-center justify-center rounded-lg">
                {glyph}
            </span>
            <h2 class="pt-1 text-sm font-medium">{point.title}</h2>
            <p class="text-muted-foreground text-[13px] leading-relaxed text-pretty">
                {point.body}
            </p>
        </li>
    }
}

#[component]
pub fn ValuePoints() -> impl IntoView {
    let points = POINTS.iter().map(value_point_of).collect_view();
    view! {
        <ul aria-label="Why connect it" class="grid gap-10 md:grid-cols-2">
            {points}
        </ul>
    }
}

fn prompt_row_of(prompt: &'static str) -> impl IntoView {
    view! {
        <li class="bg-foreground/[0.04] flex items-start gap-2 rounded-lg py-1 ps-3.5 pe-1">
            <p class="min-w-0 flex-1 py-1.5 text-[13px] text-pretty">{prompt}</p>
            <CopyButton value=prompt label="Copy this prompt" />
        </li>
    }
}

#[component]
pub fn ExamplesSection() -> impl IntoView {
    let rows = EXAMPLE_PROMPTS.into_iter().map(prompt_row_of);
    view! {
        <section aria-labelledby="prompts-title" class=SPLIT_SECTION>
            <SectionHeading
                id="prompts-title"
                eyebrow="Examples"
                title="Things to ask once it is connected"
                description="Name the library in the request, and the agent reaches for the server on its own."
            />
            <ul class="flex flex-col gap-2">{rows.collect_view()}</ul>
        </section>
    }
}

fn question_of(item: &'static Question) -> impl IntoView {
    view! {
        <AccordionItem value=item.id>
            <AccordionTrigger class="text-sm">{item.question}</AccordionTrigger>
            <AccordionContent class="text-muted-foreground text-sm leading-relaxed">
                {item.answer}
            </AccordionContent>
        </AccordionItem>
    }
}

#[component]
pub fn McpFaq() -> impl IntoView {
    let questions = || QUESTIONS.iter().map(question_of).collect_view();
    view! {
        <section aria-labelledby="mcp-faq-title" class=SPLIT_SECTION>
            <SectionHeading
                id="mcp-faq-title"
                eyebrow="Questions"
                title="Before you connect it"
                description="What people ask about the server, answered short."
            />
            <Accordion>{questions()}</Accordion>
        </section>
    }
}
