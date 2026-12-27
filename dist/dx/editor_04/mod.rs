use dioxus::prelude::*;
use ndekoui_dioxus::highlight::{ThemedToken, tokens_of};
use ndekoui_dioxus::icons::{CheckIcon, FileTextIcon, RotateCcwIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::copy_button::CopyButton;

use self::parts::blocks::{TextEdit, byte_index_of, units_of};
use self::parts::field::{select_range, with_selection};
use self::parts::surface::CARD;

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

#[component]
fn DrawnCode(text: String, language: &'static str) -> Element {
    rsx! {
        pre { aria_hidden: "true", class: cn(&["pointer-events-none min-h-72 py-3 pr-4 pl-3", CODE_TEXT]),
            for (index, line) in tokens_of(&text, language).into_iter().enumerate() {
                span { key: "{index}", class: "block min-h-6",
                    for (position, token) in line.into_iter().enumerate() {
                        span {
                            key: "{position}",
                            class: token_class_of(&token),
                            style: token_style_of(&token),
                            "{token.text}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Editor04() -> Element {
    let mut drafts = use_signal(first_drafts);
    let mut active = use_signal(|| 0_usize);
    let mut caret = use_signal(|| 0_usize);
    let field_id = use_id();
    let read_id = use_signal(|| field_id.clone());
    let file = &FILES[active()];
    let draft = drafts.read()[active()].clone();
    let current_line = line_of(&draft.text, caret());
    let column = column_of(&draft.text, caret());
    let is_changed = draft.is_changed();
    let read_caret = move || {
        with_selection(&read_id.peek(), move |start, _end| {
            let mut caret = caret;
            caret.set(start);
        });
    };
    let mut save = move || {
        let mut drafts = drafts.write();
        let draft = &mut drafts[*active.peek()];
        draft.saved = draft.text.clone();
    };
    let edit = move |key: EditKey| {
        let id = read_id.peek().clone();
        with_selection(&id.clone(), move |start, end| {
            let mut drafts = drafts;
            let mut caret = caret;
            let index = *active.peek();
            let next = edit_of(key, &drafts.peek()[index].text, start, end);
            drafts.write()[index].text = next.text;
            caret.set(next.start);
            select_range(&id, next.start, next.end);
        });
    };
    let press_key = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let has_command = modifiers.ctrl() || modifiers.meta();
        let key = event.key().to_string();
        let Some(key) = edit_key_of(&key, modifiers.shift(), has_command) else {
            return;
        };
        event.prevent_default();
        if key == EditKey::Save {
            save();
            return;
        }
        edit(key);
    };
    rsx! {
        section { aria_label: "Code editor", class: cn(&[CARD, "w-full max-w-2xl overflow-hidden"]),
            header { class: "bg-foreground/[0.03] flex items-center gap-1 p-1.5",
                div { role: "tablist", aria_label: "Open files", class: "flex min-w-0 flex-1 gap-1 overflow-x-auto p-px",
                    for (index, file) in FILES.iter().enumerate() {
                        button {
                            key: "{file.name}",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{index == active()}",
                            class: FILE_TAB,
                            onclick: move |_| {
                                active.set(index);
                                caret.set(0);
                            },
                            FileTextIcon {}
                            {file.name}
                            if drafts.read()[index].is_changed() {
                                span { class: "bg-primary size-1.5 rounded-full", role: "img", aria_label: "Not saved" }
                            }
                        }
                    }
                }
                CopyButton { text: draft.text.clone(), label: "Copy the file" }
            }
            div { class: "flex max-h-96 overflow-auto",
                div { aria_hidden: "true", class: cn(&["bg-card sticky left-0 z-10 shrink-0 py-3 tabular-nums select-none", CODE_TEXT]),
                    for line in 1..=line_count_of(&draft.text) {
                        span { key: "{line}", class: LINE, "data-current": (line == current_line).then_some("true"), "{line}" }
                    }
                }
                div { class: "relative min-w-max flex-1",
                    DrawnCode { text: draft.text.clone(), language: file.language }
                    textarea {
                        key: "{file.name}",
                        id: field_id,
                        class: cn(&[FIELD, CODE_TEXT]),
                        aria_label: "Code of {file.name}",
                        wrap: "off",
                        "spellcheck": "false",
                        autocapitalize: "off",
                        value: draft.text.clone(),
                        oninput: move |event| {
                            drafts.write()[active()].text = event.value();
                            read_caret();
                        },
                        onkeydown: press_key,
                        onkeyup: move |_| read_caret(),
                        onclick: move |_| read_caret(),
                    }
                }
            }
            footer { class: "text-muted-foreground flex min-h-10 items-center gap-2 px-3 text-xs tabular-nums",
                span { "Line {current_line}, column {column}" }
                span { class: "max-sm:hidden", "Tab indents, press Shift Tab to go back" }
                if is_changed {
                    div { class: "ml-auto flex gap-1.5",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                let mut drafts = drafts.write();
                                let draft = &mut drafts[active()];
                                draft.text = draft.saved.clone();
                            },
                            RotateCcwIcon {}
                            "Revert"
                        }
                        Button { size: ButtonSize::Sm, onclick: move |_| save(),
                            CheckIcon {}
                            "Save"
                        }
                    }
                } else {
                    span { class: "ml-auto", role: "status", "Saved" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
