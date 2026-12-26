use dioxus::prelude::*;

use crate::components::lib::words::noun_of;
use crate::components::ui::menubar::{
    Menubar, MenubarItem, MenubarItemVariant, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarSub, MenubarSubContent, MenubarSubTrigger,
};
use crate::components::ui::textarea::Textarea;

const CARD: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col gap-1 rounded-2xl p-1";

const PAGE: &str =
    "bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FIRST_TEXT: &str = "Meeting with the lighthouse keeper on Tuesday. Bring the tide tables, the spare lamp and the signed logbook.";

const STARTERS: [(&str, &str); 3] = [
    (
        "Meeting notes",
        "Present:\nDecided:\nTo do before next time:",
    ),
    ("Packing list", "Clothes:\nPapers:\nFor the road:"),
    (
        "Letter",
        "Dear Maren,\n\nThank you for your message.\n\nKind regards,",
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LetterCase {
    Upper,
    Lower,
    Sentence,
}

const CASES: [(LetterCase, &str); 3] = [
    (LetterCase::Sentence, "Sentence case"),
    (LetterCase::Lower, "Lower case"),
    (LetterCase::Upper, "Capitals"),
];

#[derive(Clone, Debug, PartialEq)]
struct Draft {
    text: String,
    past: Vec<String>,
    future: Vec<String>,
}

impl Draft {
    fn new() -> Self {
        Self {
            text: FIRST_TEXT.to_string(),
            past: Vec::new(),
            future: Vec::new(),
        }
    }

    fn write(&mut self, text: String) {
        if text == self.text {
            return;
        }
        let previous = std::mem::replace(&mut self.text, text);
        self.past.push(previous);
        self.future.clear();
    }

    fn undo(&mut self) {
        let Some(previous) = self.past.pop() else {
            return;
        };
        let current = std::mem::replace(&mut self.text, previous);
        self.future.push(current);
    }

    fn redo(&mut self) {
        let Some(next) = self.future.pop() else {
            return;
        };
        let current = std::mem::replace(&mut self.text, next);
        self.past.push(current);
    }

    fn change_case(&mut self, case: LetterCase) {
        let changed = cased_of(&self.text, case);
        self.write(changed);
    }

    fn tidy(&mut self) {
        let lines = self.text.lines().map(tidy_line_of);
        let tidied: Vec<String> = lines.collect();
        self.write(tidied.join("\n"));
    }
}

fn tidy_line_of(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    words.join(" ")
}

fn sentence_cased_of(text: &str) -> String {
    let mut starts = true;
    let mut cased = String::new();
    for letter in text.to_lowercase().chars() {
        if starts && letter.is_alphabetic() {
            cased.extend(letter.to_uppercase());
            starts = false;
            continue;
        }
        if matches!(letter, '.' | '\n') {
            starts = true;
        }
        cased.push(letter);
    }
    cased
}

fn cased_of(text: &str, case: LetterCase) -> String {
    match case {
        LetterCase::Upper => text.to_uppercase(),
        LetterCase::Lower => text.to_lowercase(),
        LetterCase::Sentence => sentence_cased_of(text),
    }
}

fn count_text_of(text: &str) -> String {
    let words = text.split_whitespace().count();
    let letters = text.chars().count();
    let word_noun = noun_of(words, "word", None);
    let letter_noun = noun_of(letters, "character", None);
    format!("{words} {word_noun}, {letters} {letter_noun}")
}

#[component]
pub fn Menubar01() -> Element {
    let mut draft = use_signal(Draft::new);
    let is_blank = draft.read().text.is_empty();
    let has_past = !draft.read().past.is_empty();
    let has_future = !draft.read().future.is_empty();
    let count = count_text_of(&draft.read().text);
    rsx! {
        div { class: CARD,
            Menubar { label: "Document", class: "bg-transparent shadow-none ring-0",
                MenubarMenu { value: "file", label: "File",
                    MenubarItem { disabled: is_blank, onclick: move |_| draft.write().write(String::new()),
                        "New blank page"
                    }
                    MenubarSub {
                        MenubarSubTrigger { "Start from" }
                        MenubarSubContent {
                            for (name , text) in STARTERS {
                                MenubarItem {
                                    key: "{name}",
                                    onclick: move |_| draft.write().write(text.to_string()),
                                    "{name}"
                                }
                            }
                        }
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        variant: MenubarItemVariant::Destructive,
                        onclick: move |_| draft.set(Draft::new()),
                        "Go back to the first version"
                    }
                }
                MenubarMenu { value: "edit", label: "Edit",
                    MenubarItem { disabled: !has_past, onclick: move |_| draft.write().undo(),
                        "Undo"
                        MenubarShortcut { "Ctrl Z" }
                    }
                    MenubarItem { disabled: !has_future, onclick: move |_| draft.write().redo(),
                        "Redo"
                        MenubarShortcut { "Ctrl Y" }
                    }
                    MenubarSeparator {}
                    MenubarItem { disabled: is_blank, onclick: move |_| draft.write().tidy(),
                        "Remove extra spaces"
                    }
                }
                MenubarMenu { value: "format", label: "Format", disabled: is_blank,
                    for (case , name) in CASES {
                        MenubarItem {
                            key: "{name}",
                            onclick: move |_| draft.write().change_case(case),
                            "{name}"
                        }
                    }
                }
            }
            div { class: PAGE,
                Textarea {
                    class: "min-h-40 resize-none border-0 bg-transparent p-0 leading-relaxed shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent",
                    aria_label: "Page text",
                    placeholder: "Write, or start from a page in the File menu",
                    value: draft.read().text.clone(),
                    on_value_change: move |next: String| draft.write().write(next),
                    onkeydown: move |event: KeyboardEvent| {
                        let is_command = event.modifiers().ctrl() || event.modifiers().meta();
                        if !is_command {
                            return;
                        }
                        let pressed = event.key().to_string();
                        match pressed.as_str() {
                            "z" => draft.write().undo(),
                            "y" => draft.write().redo(),
                            _ => return,
                        }
                        event.prevent_default();
                    },
                }
            }
            p { class: "text-muted-foreground px-3 py-1.5 text-xs tabular-nums", "{count}" }
        }
    }
}
