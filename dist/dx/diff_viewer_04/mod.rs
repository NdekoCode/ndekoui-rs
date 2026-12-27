use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, MessageSquareIcon, PlusIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::page_moves::focus_on;
use crate::components::textarea::Textarea;

use self::parts::diff::{Kind, Line, count_of_kind, lines_between};
use self::parts::looks::{
    CARD, CODE, Counts, HEAD, NUMBER, mark_class_of, mark_of, number_text_of, row_class_of,
};

struct File {
    path: &'static str,
    old: &'static str,
    new: &'static str,
}

const FILES: [File; 3] = [
    File {
        path: "src/plan.rs",
        old: "pub struct Plan {\n    pub days: u8,\n}",
        new: "pub struct Plan {\n    pub days: u8,\n    pub discount: u8,\n}\n\nimpl Plan {\n    pub fn is_weekly(&self) -> bool {\n        self.days == 7\n    }\n}",
    },
    File {
        path: "src/van.rs",
        old: "pub const SEATS: usize = 2;\n\npub fn fits(loaves: usize) -> bool {\n    loaves < 60\n}",
        new: "pub const SEATS: usize = 2;\n\npub const LOAVES: usize = 60;\n\npub fn fits(loaves: usize) -> bool {\n    loaves <= LOAVES\n}",
    },
    File {
        path: "docs/oven.md",
        old: "Heat the oven for one hour.\nSet it to 240 degrees.\nWait for the bell.",
        new: "Heat the oven for one hour.\nSet it to 230 degrees.",
    },
];

const ITEM: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/40 aria-[current=true]:bg-foreground/[0.07] flex h-9 min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md px-2 text-left font-mono text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const ADD_NOTE: &str = "bg-primary text-primary-foreground focus-visible:ring-ring/50 absolute left-1 top-0.5 flex size-5 cursor-pointer items-center justify-center rounded-sm opacity-0 outline-none transition-opacity duration-150 group-hover/line:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px] pointer-coarse:opacity-60 [&_svg]:size-3.5";

const NOTE: &str = "bg-background hairline-ring ring-border m-2 flex max-w-md gap-3 rounded-lg p-3 font-sans transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-opacity";

#[derive(Clone, Debug, PartialEq)]
struct Note {
    id: usize,
    file: usize,
    line: usize,
    author: &'static str,
    text: String,
    is_solved: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Review {
    file: usize,
    seen: Vec<usize>,
    notes: Vec<Note>,
    writing: Option<usize>,
    draft: String,
}

impl Review {
    fn new() -> Self {
        let first = Note {
            id: 0,
            file: 1,
            line: 6,
            author: "Suri Okafor",
            text: "Sixty exactly fits now. Did we measure it with the new crates?".to_string(),
            is_solved: false,
        };
        Self {
            file: 1,
            seen: vec![0],
            notes: vec![first],
            writing: None,
            draft: String::new(),
        }
    }

    fn open(&mut self, file: usize) {
        self.file = file;
        self.stop_writing();
    }

    fn toggle_seen(&mut self, file: usize) {
        if self.seen.contains(&file) {
            self.seen.retain(|kept| *kept != file);
            return;
        }
        self.seen.push(file);
    }

    fn write_on(&mut self, line: usize) {
        self.writing = Some(line);
        self.draft = String::new();
    }

    fn stop_writing(&mut self) {
        self.writing = None;
        self.draft = String::new();
    }

    fn can_post(&self) -> bool {
        !self.draft.trim().is_empty()
    }

    fn post(&mut self) {
        let Some(line) = self.writing.filter(|_| self.can_post()) else {
            return;
        };
        self.notes.push(Note {
            id: self.notes.len(),
            file: self.file,
            line,
            author: "Ines Varga",
            text: self.draft.trim().to_string(),
            is_solved: false,
        });
        self.stop_writing();
    }

    fn notes_on(&self, file: usize, line: usize) -> Vec<Note> {
        let mut notes = self.notes.clone();
        notes.retain(|note| note.file == file && note.line == line);
        notes
    }

    fn open_notes(&self, file: usize) -> usize {
        let notes = self.notes.iter().filter(|note| note.file == file);
        notes.filter(|note| !note.is_solved).count()
    }

    fn is_solved(&self, id: usize) -> bool {
        self.notes[id].is_solved
    }

    fn toggle_solved(&mut self, id: usize) {
        let is_solved = self.notes[id].is_solved;
        self.notes[id].is_solved = !is_solved;
    }

    fn message(&self) -> String {
        format!("{} of {} files read", self.seen.len(), FILES.len())
    }
}

fn lines_in(file: usize) -> Vec<Line> {
    lines_between(FILES[file].old, FILES[file].new)
}

fn count_in(file: usize, kind: Kind) -> usize {
    count_of_kind(&lines_in(file), kind)
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

fn solve_text_of(is_solved: bool) -> &'static str {
    if is_solved {
        return "Open again";
    }
    "Solved"
}

fn note_text_class_of(is_solved: bool) -> &'static str {
    if is_solved {
        return "text-muted-foreground text-[13px] line-through text-pretty wrap-break-word";
    }
    "text-[13px] text-pretty wrap-break-word"
}

fn field_id_of(base: &str) -> String {
    format!("{base}-note")
}

fn line_id_of(base: &str, line: usize) -> String {
    format!("{base}-line-{line}")
}

#[component]
fn NoteView(note: Note, mut review: Signal<Review>) -> Element {
    let id = note.id;
    let author = note.author;
    rsx! {
        div { class: NOTE,
            Avatar { seed: author, class: "size-6 shrink-0" }
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                div { class: "flex h-6 items-center justify-between gap-2",
                    span { class: "truncate text-xs font-medium", {author} }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| review.write().toggle_solved(id),
                        {solve_text_of(review.read().is_solved(id))}
                    }
                }
                p { class: note_text_class_of(review.read().is_solved(id)), {note.text} }
            }
        }
    }
}

#[component]
fn NoteForm(base: Signal<String>, mut review: Signal<Review>) -> Element {
    let back_to = move |line: Option<usize>| {
        if let Some(line) = line {
            focus_on(&line_id_of(&base.peek(), line));
        }
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let line = review.peek().writing;
        review.write().post();
        back_to(line);
    };
    let mut cancel = move || {
        let line = review.peek().writing;
        review.write().stop_writing();
        back_to(line);
    };
    let press_key = move |event: KeyboardEvent| {
        if event.key().to_string() == "Escape" {
            event.stop_propagation();
            cancel();
        }
    };
    rsx! {
        form { class: cn(&[NOTE, "flex-col"]), onsubmit: submit, onkeydown: press_key,
            Textarea {
                id: field_id_of(&base.peek()),
                aria_label: "Your comment",
                placeholder: "Your comment",
                class: "min-h-16",
                value: review.read().draft.clone(),
                on_value_change: move |next: String| review.write().draft = next,
            }
            div { class: "flex gap-1.5",
                Button {
                    r#type: "submit",
                    size: ButtonSize::Sm,
                    disabled: !review.read().can_post(),
                    "Comment"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| cancel(),
                    "Cancel"
                }
            }
        }
    }
}

#[component]
fn FileLine(file: usize, line: Line, base: Signal<String>, mut review: Signal<Review>) -> Element {
    let index = line.index;
    let write_note = move |_: MouseEvent| {
        review.write().write_on(index);
        focus_on(&field_id_of(&base.peek()));
    };
    rsx! {
        div {
            div { class: cn(&["group/line relative flex", row_class_of(line.kind)]),
                button {
                    r#type: "button",
                    id: line_id_of(&base.peek(), index),
                    aria_label: format!("Comment on line {}", index + 1),
                    class: ADD_NOTE,
                    onclick: write_note,
                    PlusIcon {}
                }
                span { class: cn(&[NUMBER, "w-14"]),
                    {number_text_of(line.new_number.or(line.old_number))}
                }
                span { class: mark_class_of(line.kind), {mark_of(line.kind)} }
                code { class: "min-w-0 flex-1 pr-4 whitespace-pre-wrap wrap-anywhere", {line.text} }
            }
            for note in review.read().notes_on(file, index) {
                NoteView { key: "{note.id}", note, review }
            }
            if review.read().writing == Some(index) {
                NoteForm { base, review }
            }
        }
    }
}

#[component]
fn FileRow(file: usize, mut review: Signal<Review>) -> Element {
    rsx! {
        li { class: "flex items-center gap-2 pl-2",
            Checkbox {
                aria_label: format!("Read {}", FILES[file].path),
                checked: review.read().seen.contains(&file),
                on_checked_change: move |_: bool| review.write().toggle_seen(file),
            }
            button {
                r#type: "button",
                aria_current: current_of(review.read().file == file),
                class: ITEM,
                onclick: move |_| review.write().open(file),
                span { class: "min-w-0 flex-1 truncate", {FILES[file].path} }
                if review.read().open_notes(file) > 0 {
                    span {
                        class: "text-primary-ink flex items-center gap-1 font-sans tabular-nums [&_svg]:size-3.5",
                        MessageSquareIcon {}
                        {review.read().open_notes(file).to_string()}
                    }
                }
            }
        }
    }
}

#[component]
pub fn DiffViewer04() -> Element {
    let mut review = use_signal(Review::new);
    let id = use_id();
    let base = use_signal(|| id);
    let finish_file = move |_: MouseEvent| {
        let file = review.peek().file;
        let was_seen = review.peek().seen.contains(&file);
        if !was_seen {
            review.write().toggle_seen(file);
        }
        let next = (file + 1) % FILES.len();
        review.write().open(next);
    };
    rsx! {
        section {
            aria_label: "Files to read",
            class: cn(&[CARD, "max-w-4xl md:min-h-96 md:flex-row"]),
            aside {
                class: "hairline-b border-border flex flex-col gap-2 p-2 md:hairline-r md:w-60 md:shrink-0 md:border-b-0",
                p { role: "status", class: "text-muted-foreground px-2 pt-1 text-xs tabular-nums",
                    {review.read().message()}
                }
                ul { aria_label: "Files", class: "flex flex-col gap-0.5",
                    for file in 0..FILES.len() {
                        FileRow { key: "{file}", file, review }
                    }
                }
            }
            for file in [review.read().file] {
                div {
                    key: "{file}",
                    class: "flex min-w-0 flex-1 flex-col transition-opacity duration-200 starting:opacity-0",
                    header { class: HEAD,
                        h3 { class: "min-w-0 truncate font-mono text-xs font-medium",
                            {FILES[file].path}
                        }
                        Counts {
                            added: count_in(file, Kind::Added),
                            removed: count_in(file, Kind::Removed),
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "ml-auto",
                            onclick: finish_file,
                            CheckIcon {}
                            "Read, next file"
                        }
                    }
                    div { class: cn(&[CODE, "py-2"]),
                        for line in lines_in(file) {
                            FileLine { key: "{line.index}", file, line, base, review }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
