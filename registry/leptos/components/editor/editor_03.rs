use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BoldIcon, CodeIcon, ItalicIcon, LinkIcon, ListIcon, QuoteIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::blocks::{BOLD, CODE, ITALIC, TextEdit, byte_index_of, toggle_mark, units_of};
use super::parts::field::{select_range, with_selection};
use super::parts::surface::CARD;

const FIRST_TEXT: &str = "## Release 2.4

The importer now reads **three formats** and keeps the order of your columns.

- Dates follow the language of the workspace
- Empty rows are skipped, and counted in the report
- `--dry-run` shows the result before writing

> Nothing changes for files you already imported.

1. Update the command line
2. Run the import once more
";

const SOURCE: &str = "bg-transparent block min-h-80 w-full resize-none p-4 font-mono text-[13px] leading-6 outline-none placeholder:text-muted-foreground";

const PANES: &str =
    "grid data-[view=split]:md:grid-cols-2 data-[view=split]:md:divide-x divide-foreground/10";

const SOURCE_PANE: &str = "group-data-[view=preview]/editor:hidden min-w-0";

const PREVIEW_PANE: &str = "group-data-[view=write]/editor:hidden group-data-[view=split]/editor:max-md:border-t border-foreground/10 min-h-80 min-w-0 p-4";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    Bold,
    Italic,
    Code,
    Link,
    List,
    Quote,
}

impl Tool {
    const ALL: [Self; 6] = [
        Self::Bold,
        Self::Italic,
        Self::Code,
        Self::Link,
        Self::List,
        Self::Quote,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Bold => "Bold",
            Self::Italic => "Italic",
            Self::Code => "Code",
            Self::Link => "Link",
            Self::List => "List",
            Self::Quote => "Quote",
        }
    }

    fn apply(self, text: &str, start: usize, end: usize) -> TextEdit {
        match self {
            Self::Bold => toggle_mark(text, start, end, BOLD),
            Self::Italic => toggle_mark(text, start, end, ITALIC),
            Self::Code => toggle_mark(text, start, end, CODE),
            Self::Link => with_link(text, start, end),
            Self::List => with_line_prefix(text, start, end, "- "),
            Self::Quote => with_line_prefix(text, start, end, "> "),
        }
    }
}

fn with_link(text: &str, start: usize, end: usize) -> TextEdit {
    let from = byte_index_of(text, start);
    let to = byte_index_of(text, end);
    let label = &text[from..to];
    let address = "https://";
    let link = ["[", label, "](", address, ")"].concat();
    let next = [&text[..from], link.as_str(), &text[to..]].concat();
    let address_start = end + units_of("[](");
    TextEdit {
        text: next,
        start: address_start,
        end: address_start + units_of(address),
    }
}

fn with_line_prefix(text: &str, start: usize, end: usize, prefix: &str) -> TextEdit {
    let caret = byte_index_of(text, start);
    let line_start = text[..caret].rfind('\n').map_or(0, |index| index + 1);
    let line = &text[line_start..];
    let size = units_of(prefix);
    if let Some(rest) = line.strip_prefix(prefix) {
        return TextEdit {
            text: [&text[..line_start], rest].concat(),
            start: start.saturating_sub(size),
            end: end.saturating_sub(size),
        };
    }
    TextEdit {
        text: [&text[..line_start], prefix, line].concat(),
        start: start + size,
        end: end + size,
    }
}

fn view_segments() -> Vec<Segment> {
    vec![
        Segment::new("write", "Write"),
        Segment::new("split", "Split"),
        Segment::new("preview", "Preview"),
    ]
}

fn word_count_of(text: &str) -> usize {
    let words = text.split_whitespace();
    let written = words.filter(|word| word.chars().any(char::is_alphanumeric));
    written.count()
}

fn shortcut_of(key: &str) -> Option<Tool> {
    match key {
        "b" | "B" => Some(Tool::Bold),
        "i" | "I" => Some(Tool::Italic),
        "e" | "E" => Some(Tool::Code),
        "k" | "K" => Some(Tool::Link),
        _ => None,
    }
}

fn tool_icon_of(tool: Tool) -> AnyView {
    match tool {
        Tool::Bold => view! { <BoldIcon /> }.into_any(),
        Tool::Italic => view! { <ItalicIcon /> }.into_any(),
        Tool::Code => view! { <CodeIcon /> }.into_any(),
        Tool::Link => view! { <LinkIcon /> }.into_any(),
        Tool::List => view! { <ListIcon /> }.into_any(),
        Tool::Quote => view! { <QuoteIcon /> }.into_any(),
    }
}

fn tool_button(tool: Tool, on_use: Callback<Tool>) -> impl IntoView {
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class="text-muted-foreground hover:text-foreground"
            attr:aria-label=tool.label()
            on_mouse_down=move |event: ev::MouseEvent| event.prevent_default()
            on_click=move |_: ev::MouseEvent| on_use.run(tool)
        >
            {tool_icon_of(tool)}
        </Button>
    }
}

#[component]
pub fn Editor03() -> impl IntoView {
    let text = RwSignal::new(FIRST_TEXT.to_string());
    let view = RwSignal::new("split".to_string());
    let field_id = StoredValue::new(use_id());
    let words = move || text.with(|text| word_count_of(text));
    let use_tool = Callback::new(move |tool: Tool| {
        let id = field_id.get_value();
        with_selection(&id.clone(), move |start, end| {
            let edit = text.with_untracked(|text| tool.apply(text, start, end));
            text.set(edit.text);
            select_range(&id, edit.start, edit.end);
        });
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let has_command = event.ctrl_key() || event.meta_key();
        let tool = shortcut_of(&event.key());
        if let Some(tool) = tool.filter(|_| has_command) {
            event.prevent_default();
            use_tool.run(tool);
        }
    };
    let tools = Tool::ALL.into_iter();
    let tools = tools.map(|tool| tool_button(tool, use_tool)).collect_view();
    view! {
        <section
            aria-label="Markdown editor"
            data-view=move || view.get()
            class=cn(&["group/editor w-full max-w-4xl overflow-hidden", CARD])
        >
            <header class="bg-foreground/[0.03] flex flex-wrap items-center gap-2 p-1.5">
                <div
                    role="toolbar"
                    aria-label="Markdown marks"
                    class="flex items-center gap-0.5 group-data-[view=preview]/editor:invisible"
                >
                    {tools}
                </div>
                <Segments
                    class="ml-auto"
                    label="View"
                    value=view
                    segments=view_segments()
                    on_value_change=move |next: String| view.set(next)
                />
            </header>
            <div data-view=move || view.get() class=PANES>
                <div class=SOURCE_PANE>
                    <textarea
                        id=field_id.get_value()
                        class=SOURCE
                        aria-label="Markdown source"
                        placeholder="Write in Markdown"
                        spellcheck="false"
                        prop:value=text
                        on:input=move |event| text.set(event_target_value(&event))
                        on:keydown=press_key
                    >
                        {FIRST_TEXT}
                    </textarea>
                </div>
                <div class=PREVIEW_PANE aria-label="Preview" role="region">
                    <Show when=move || text.with(|text| text.trim().is_empty())>
                        <p class="text-muted-foreground text-[13px]">
                            "The preview appears as you write."
                        </p>
                    </Show>
                    <Markdown text=text />
                </div>
            </div>
            <footer class="text-muted-foreground flex items-center justify-between px-4 py-1.5 text-xs">
                <span class="tabular-nums">{move || count_of(words(), "word", None)}</span>
                <CopyButton text=text label="Copy the Markdown" />
            </footer>
        </section>
    }
}
