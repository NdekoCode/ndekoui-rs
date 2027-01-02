use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::noun_of;
use crate::components::ui::menubar::{
    Menubar, MenubarItem, MenubarItemVariant, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarSub, MenubarSubContent, MenubarSubTrigger,
};
use crate::components::ui::textarea::Textarea;

fn card_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1()
}

fn page_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

pub struct Menubar01 {
    key: Key,
}

component!(Menubar01);
ndekoui_gpui::default_new!(Menubar01);

#[allow(dead_code)]
impl Menubar01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Menubar01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, Draft::new);
        let is_blank = draft.read().text.is_empty();
        let has_past = !draft.read().past.is_empty();
        let has_future = !draft.read().future.is_empty();
        let count = count_text_of(&draft.read().text);
        div()
            .look(card_look())
            .child(
                Menubar::new()
                    .look(
                        Look::new()
                            .bg(transparent_black())
                            .shadow_none()
                            .ring_width(px(0.0)),
                    )
                    .label("Document")
                    .child(
                        MenubarMenu::new()
                            .value("file")
                            .label("File")
                            .child(
                                MenubarItem::new()
                                    .disabled(is_blank)
                                    .on_click({
                                        let draft = draft.clone();
                                        move |_| draft.write().write(String::new())
                                    })
                                    .child("New blank page"),
                            )
                            .child(
                                MenubarSub::new()
                                    .child(MenubarSubTrigger::new().child("Start from"))
                                    .child(MenubarSubContent::new().children(
                                        STARTERS.into_iter().map(|(name, text)| {
                                            MenubarItem::new()
                                                .key(name)
                                                .on_click({
                                                    let draft = draft.clone();
                                                    move |_| draft.write().write(text.to_string())
                                                })
                                                .child(name)
                                        }),
                                    )),
                            )
                            .child(MenubarSeparator::new())
                            .child(
                                MenubarItem::new()
                                    .variant(MenubarItemVariant::Destructive)
                                    .on_click({
                                        let draft = draft.clone();
                                        move |_| draft.set(Draft::new())
                                    })
                                    .child("Go back to the first version"),
                            ),
                    )
                    .child(
                        MenubarMenu::new()
                            .value("edit")
                            .label("Edit")
                            .child(
                                MenubarItem::new()
                                    .disabled(!has_past)
                                    .on_click({
                                        let draft = draft.clone();
                                        move |_| draft.write().undo()
                                    })
                                    .child("Undo")
                                    .child(MenubarShortcut::new().child("Ctrl Z")),
                            )
                            .child(
                                MenubarItem::new()
                                    .disabled(!has_future)
                                    .on_click({
                                        let draft = draft.clone();
                                        move |_| draft.write().redo()
                                    })
                                    .child("Redo")
                                    .child(MenubarShortcut::new().child("Ctrl Y")),
                            )
                            .child(MenubarSeparator::new())
                            .child(
                                MenubarItem::new()
                                    .disabled(is_blank)
                                    .on_click({
                                        let draft = draft.clone();
                                        move |_| draft.write().tidy()
                                    })
                                    .child("Remove extra spaces"),
                            ),
                    )
                    .child(
                        MenubarMenu::new()
                            .value("format")
                            .label("Format")
                            .disabled(is_blank)
                            .children(CASES.into_iter().map(|(case, name)| {
                                MenubarItem::new()
                                    .key(name)
                                    .on_click({
                                        let draft = draft.clone();
                                        move |_| draft.write().change_case(case)
                                    })
                                    .child(name)
                            })),
                    ),
            )
            .child(
                div().look(page_look()).child(
                    Textarea::new()
                        .look(
                            Look::new()
                                .min_h_40()
                                .border_0()
                                .bg(transparent_black())
                                .p_0()
                                .line_height(relative(1.625))
                                .shadow_none()
                                .ring_width(px(0.0))
                                .focus_visible(|look| look.ring_width(px(0.0)))
                                .dark(|look| look.bg(transparent_black())),
                        )
                        .aria_label("Page text")
                        .placeholder("Write, or start from a page in the File menu")
                        .value(draft.read().text.clone())
                        .on_value_change({
                            let draft = draft.clone();
                            move |next: String| draft.write().write(next)
                        })
                        .on_key_down(move |event: KeyDownEvent| {
                            let is_command = event.keystroke.modifiers.control
                                || event.keystroke.modifiers.platform;
                            if !is_command {
                                return;
                            }
                            let pressed = html::key_of(&event).to_string();
                            match pressed.as_str() {
                                "z" => draft.write().undo(),
                                "y" => draft.write().redo(),
                                _ => return,
                            }
                            prevent_default();
                        }),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_3()
                            .py_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(count),
            )
    }
}
