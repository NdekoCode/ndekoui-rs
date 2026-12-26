use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::highlight::{ThemedToken, tokens_of};
use ndekoui_leptos::icons::{CheckIcon, FileTextIcon, RotateCcwIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;

use super::parts::blocks::{TextEdit, byte_index_of, units_of};
use super::parts::field::{select_range, with_selection};
use super::parts::surface::CARD;

const INDENT: &str = "  ";

const CODE_TEXT: &str = "font-mono text-[13px] leading-6 whitespace-pre";

const FIELD: &str = "caret-foreground selection:bg-primary/25 absolute inset-0 size-full resize-none overflow-hidden bg-transparent py-3 pr-4 pl-3 text-transparent outline-none";

const TOKEN: &str = "text-(--light) dark:text-(--dark)";

const FILE_TAB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-md px-2.5 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] aria-selected:bg-card aria-selected:text-foreground aria-selected:hairline-ring aria-selected:ring-border [&_svg]:size-3.5";

const LINE: &str = "text-muted-foreground/60 block px-3 text-right data-current:text-foreground";

struct SourceFile {
    name: &'static str,
    language: &'static str,
    code: &'static str,
}

static FILES: [SourceFile; 3] = [
    SourceFile {
        name: "rota.ts",
        language: "ts",
        code: "type Shift = { day: string; crew: string[] };

export function crewOf(shifts: Shift[], day: string) {
  const shift = shifts.find((item) => item.day === day);
  if (!shift) {
    return [];
  }
  return shift.crew;
}

// Two people water, whoever is first opens the gate
export const smallestCrew = 2;
",
    },
    SourceFile {
        name: "plots.rs",
        language: "rust",
        code: "pub struct Plot {
    pub name: String,
    pub rows: u32,
}

impl Plot {
    pub fn seeds(&self, per_row: u32) -> u32 {
        self.rows * per_row
    }
}
",
    },
    SourceFile {
        name: "garden.json",
        language: "json",
        code: "{
  \"name\": \"Linden garden\",
  \"plots\": 12,
  \"open\": true,
  \"watering\": [\"Tuesday\", \"Saturday\"]
}
",
    },
];

#[derive(Clone, Debug, PartialEq)]
struct Draft {
    text: String,
    saved: String,
}

impl Draft {
    fn is_changed(&self) -> bool {
        self.text != self.saved
    }
}

fn first_drafts() -> Vec<Draft> {
    let files = FILES.iter();
    files
        .map(|file| Draft {
            text: file.code.to_string(),
            saved: file.code.to_string(),
        })
        .collect()
}

fn token_style_of(token: &ThemedToken) -> String {
    let Some(tone) = token.tone else {
        return String::new();
    };
    let light = tone.light();
    let dark = tone.dark();
    format!("--light:{light};--dark:{dark}")
}

fn token_class_of(token: &ThemedToken) -> &'static str {
    match token.tone {
        Some(_) => TOKEN,
        None => "",
    }
}

fn line_of(text: &str, caret: usize) -> usize {
    let before = &text[..byte_index_of(text, caret)];
    before.matches('\n').count() + 1
}

fn column_of(text: &str, caret: usize) -> usize {
    let before = &text[..byte_index_of(text, caret)];
    let line = before.rsplit('\n').next().unwrap_or_default();
    line.chars().count() + 1
}

fn line_count_of(text: &str) -> usize {
    text.matches('\n').count() + 1
}

fn inserted(text: &str, start: usize, end: usize, added: &str) -> TextEdit {
    let from = byte_index_of(text, start);
    let to = byte_index_of(text, end);
    let caret = start + units_of(added);
    TextEdit {
        text: [&text[..from], added, &text[to..]].concat(),
        start: caret,
        end: caret,
    }
}

fn with_new_line(text: &str, start: usize, end: usize) -> TextEdit {
    let before = &text[..byte_index_of(text, start)];
    let line = before.rsplit('\n').next().unwrap_or_default();
    let written = line.trim_start_matches(' ');
    let depth = line.len() - written.len();
    let opens_block = line.trim_end().ends_with(['{', '[', '(']);
    let mut added = ["\n", &line[..depth]].concat();
    if opens_block {
        added.push_str(INDENT);
    }
    inserted(text, start, end, &added)
}

fn outdented(text: &str, start: usize) -> TextEdit {
    let caret = byte_index_of(text, start);
    let line_start = text[..caret].rfind('\n').map_or(0, |index| index + 1);
    let line = &text[line_start..];
    let Some(rest) = line.strip_prefix(INDENT) else {
        return TextEdit {
            text: text.to_string(),
            start,
            end: start,
        };
    };
    let line_start_units = units_of(&text[..line_start]);
    let next = start.saturating_sub(INDENT.len()).max(line_start_units);
    TextEdit {
        text: [&text[..line_start], rest].concat(),
        start: next,
        end: next,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditKey {
    Indent,
    Outdent,
    NewLine,
    Save,
}

fn edit_key_of(key: &str, has_shift: bool, has_command: bool) -> Option<EditKey> {
    match (key, has_shift, has_command) {
        ("Tab", false, _) => Some(EditKey::Indent),
        ("Tab", true, _) => Some(EditKey::Outdent),
        ("Enter", _, false) => Some(EditKey::NewLine),
        ("s" | "S", _, true) => Some(EditKey::Save),
        _ => None,
    }
}

fn edit_of(key: EditKey, text: &str, start: usize, end: usize) -> TextEdit {
    match key {
        EditKey::Outdent => outdented(text, start),
        EditKey::NewLine => with_new_line(text, start, end),
        _ => inserted(text, start, end, INDENT),
    }
}

fn token_view(token: ThemedToken) -> impl IntoView {
    let class = token_class_of(&token);
    let style = token_style_of(&token);
    view! {
        <span class=class style=style>
            {token.text}
        </span>
    }
}

fn line_view(line: Vec<ThemedToken>) -> impl IntoView {
    let tokens = line.into_iter().map(token_view).collect_view();
    view! { <span class="block min-h-6">{tokens}</span> }
}

#[component]
pub fn Editor04() -> impl IntoView {
    let drafts = RwSignal::new(first_drafts());
    let active = RwSignal::new(0_usize);
    let caret = RwSignal::new(0_usize);
    let field_id = StoredValue::new(use_id());
    let text = Signal::derive(move || {
        let index = active.get();
        drafts.with(|drafts| drafts[index].text.clone())
    });
    let is_changed = Memo::new(move |_| {
        let index = active.get();
        drafts.with(|drafts| drafts[index].is_changed())
    });
    let current_line = Memo::new(move |_| text.with(|text| line_of(text, caret.get())));
    let column = Memo::new(move |_| text.with(|text| column_of(text, caret.get())));
    let read_caret = move || {
        with_selection(&field_id.get_value(), move |start, _end| caret.set(start));
    };
    let save = move || {
        let index = active.get_untracked();
        drafts.update(|drafts| {
            let draft = &mut drafts[index];
            draft.saved = draft.text.clone();
        });
    };
    let revert = move |_: ev::MouseEvent| {
        let index = active.get_untracked();
        drafts.update(|drafts| {
            let draft = &mut drafts[index];
            draft.text = draft.saved.clone();
        });
    };
    let edit = move |key: EditKey| {
        let id = field_id.get_value();
        with_selection(&id.clone(), move |start, end| {
            let index = active.get_untracked();
            let next =
                drafts.with_untracked(|drafts| edit_of(key, &drafts[index].text, start, end));
            drafts.update(|drafts| drafts[index].text = next.text);
            caret.set(next.start);
            select_range(&id, next.start, next.end);
        });
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let has_command = event.ctrl_key() || event.meta_key();
        let Some(key) = edit_key_of(&event.key(), event.shift_key(), has_command) else {
            return;
        };
        event.prevent_default();
        if key == EditKey::Save {
            save();
            return;
        }
        edit(key);
    };
    let write = move |event: ev::Event| {
        let index = active.get_untracked();
        let typed = event_target_value(&event);
        drafts.update(|drafts| drafts[index].text = typed);
        read_caret();
    };
    let file_tab = move |(index, file): (usize, &'static SourceFile)| {
        let has_changes = move || drafts.with(|drafts| drafts[index].is_changed());
        let open = move |_| {
            active.set(index);
            caret.set(0);
        };
        view! {
            <button
                type="button"
                role="tab"
                aria-selected=move || (active.get() == index).to_string()
                class=FILE_TAB
                on:click=open
            >
                <FileTextIcon />
                {file.name}
                <Show when=has_changes>
                    <span
                        class="bg-primary size-1.5 rounded-full"
                        role="img"
                        aria-label="Not saved"
                    ></span>
                </Show>
            </button>
        }
    };
    let file_tabs = FILES.iter().enumerate().map(file_tab).collect_view();
    let drawn = move || {
        let language = FILES[active.get()].language;
        let lines = text.with(|text| tokens_of(text, language));
        lines.into_iter().map(line_view).collect_view()
    };
    let numbers = move || {
        let count = text.with(|text| line_count_of(text));
        let lines = (1..=count).map(|line| {
            let is_current = move || (current_line.get() == line).then_some("true");
            view! {
                <span class=LINE data-current=is_current>
                    {line}
                </span>
            }
        });
        lines.collect_view()
    };
    view! {
        <section aria-label="Code editor" class=cn(&[CARD, "w-full max-w-2xl overflow-hidden"])>
            <header class="bg-foreground/[0.03] flex items-center gap-1 p-1.5">
                <div
                    role="tablist"
                    aria-label="Open files"
                    class="flex min-w-0 flex-1 gap-1 overflow-x-auto p-px"
                >
                    {file_tabs}
                </div>
                <CopyButton text=text label="Copy the file" />
            </header>
            <div class="flex max-h-96 overflow-auto">
                <div
                    aria-hidden="true"
                    class=cn(
                        &[
                            "bg-card sticky left-0 z-10 shrink-0 py-3 tabular-nums select-none",
                            CODE_TEXT,
                        ],
                    )
                >
                    {numbers}
                </div>
                <div class="relative min-w-max flex-1">
                    <pre
                        aria-hidden="true"
                        class=cn(
                            &["pointer-events-none min-h-72 py-3 pr-4 pl-3", CODE_TEXT],
                        )
                    >
                        {drawn}
                    </pre>
                    <textarea
                        id=field_id.get_value()
                        class=cn(&[FIELD, CODE_TEXT])
                        aria-label=move || format!("Code of {}", FILES[active.get()].name)
                        wrap="off"
                        spellcheck="false"
                        autocapitalize="off"
                        prop:value=text
                        on:input=write
                        on:keydown=press_key
                        on:keyup=move |_| read_caret()
                        on:click=move |_| read_caret()
                    ></textarea>
                </div>
            </div>
            <footer class="text-muted-foreground flex min-h-10 items-center gap-2 px-3 text-xs tabular-nums">
                <span>
                    "Line " {move || current_line.get()} ", column " {move || column.get()}
                </span>
                <span class="max-sm:hidden">"Tab indents, press Shift Tab to go back"</span>
                <Show
                    when=move || is_changed.get()
                    fallback=|| {
                        view! {
                            <span class="ml-auto" role="status">
                                "Saved"
                            </span>
                        }
                    }
                >
                    <div class="ml-auto flex gap-1.5">
                        <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=revert>
                            <RotateCcwIcon />
                            "Revert"
                        </Button>
                        <Button size=ButtonSize::Sm on_click=move |_: ev::MouseEvent| save()>
                            <CheckIcon />
                            "Save"
                        </Button>
                    </div>
                </Show>
            </footer>
        </section>
    }
}
