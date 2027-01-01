use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::{CheckIcon, MessageSquareIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::textarea::Textarea;

use super::parts::diff::{Kind, Line, count_of_kind, lines_between};
use super::parts::looks::{
    Counts, card_look, code_look, head_look, mark_look_of, mark_of, number_look, number_text_of,
    row_look_of,
};

#[derive(Clone)]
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

fn item_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current=true", |look| {
            look.bg(theme().foreground.opacity(0.07))
        })
}

fn add_note_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .absolute()
        .left_1()
        .top_0p5()
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("line", |look| look.opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)).opacity(1.0))
        .svg_look(|look| look.size_3p5())
}

fn note_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .m_2()
        .flex()
        .max_w(rems(28.0))
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .font_family(FONT)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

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

fn note_text_look_of(is_solved: bool) -> Look {
    if is_solved {
        return Look::new()
            .text_color(theme().muted_foreground)
            .text_size(px(13.0))
            .line_through();
    }
    Look::new().text_size(px(13.0))
}

fn field_id_of(base: &str) -> String {
    format!("{base}-note")
}

fn line_id_of(base: &str, line: usize) -> String {
    format!("{base}-line-{line}")
}

struct NoteView {
    key: Key,
    note: Note,
    review: Signal<Review>,
}

component!(NoteView);

impl NoteView {
    #[track_caller]
    pub fn new(note: Note, review: Signal<Review>) -> Self {
        Self {
            key: Key::here(),
            note,
            review,
        }
    }
}

impl RenderOnce for NoteView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { note, review, .. } = self;

        let id = note.id;
        let author = note.author;
        div()
            .look(note_look())
            .child(
                Avatar::new()
                    .look(Look::new().size_6().flex_shrink_0())
                    .seed(author),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_6()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(author),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let id = id.clone();
                                        let review = review.clone();
                                        move |_| review.write().toggle_solved(id)
                                    })
                                    .child(solve_text_of(review.read().is_solved(id))),
                            ),
                    )
                    .child(
                        div()
                            .look(note_text_look_of(review.read().is_solved(id)))
                            .child(note.text.clone()),
                    ),
            )
    }
}

struct NoteForm {
    key: Key,
    base: Signal<String>,
    review: Signal<Review>,
}

component!(NoteForm);

impl NoteForm {
    #[track_caller]
    pub fn new(base: Signal<String>, review: Signal<Review>) -> Self {
        Self {
            key: Key::here(),
            base,
            review,
        }
    }
}

impl RenderOnce for NoteForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { base, review, .. } = self;

        let back_to = {
            let base = base.clone();
            move |line: Option<usize>| {
                if let Some(line) = line {
                    focus_on(&line_id_of(&base.peek(), line));
                }
            }
        };
        let submit = {
            let back_to = back_to.clone();
            let review = review.clone();
            move |_: FormEvent| {
                prevent_default();
                let line = review.peek().writing;
                review.write().post();
                back_to(line);
            }
        };
        let cancel = {
            let review = review.clone();
            move || {
                let line = review.peek().writing;
                review.write().stop_writing();
                back_to(line);
            }
        };
        let press_key = {
            let cancel = cancel.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() == "Escape" {
                    stop_propagation();
                    cancel();
                }
            }
        };
        control::form(
            submit,
            html::tag()
                .look(cn([note_look(), Look::new().flex_col()]))
                .on_key_down(press_key)
                .child(
                    Textarea::new()
                        .look(Look::new().min_h_16())
                        .id(field_id_of(&base.peek()))
                        .aria_label("Your comment")
                        .placeholder("Your comment")
                        .value(review.read().draft.clone())
                        .on_value_change({
                            let review = review.clone();
                            move |next: String| review.write().draft = next
                        }),
                )
                .child(
                    div()
                        .look(Look::new().flex().gap_1p5())
                        .child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .disabled(!review.read().can_post())
                                .child("Comment"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| cancel())
                                .child("Cancel"),
                        ),
                ),
        )
    }
}

struct FileLine {
    key: Key,
    file: usize,
    line: Line,
    base: Signal<String>,
    review: Signal<Review>,
}

component!(FileLine);

impl FileLine {
    #[track_caller]
    pub fn new(line: Line, base: Signal<String>, review: Signal<Review>) -> Self {
        Self {
            key: Key::here(),
            file: 0,
            line,
            base,
            review,
        }
    }

    pub fn file(mut self, file: usize) -> Self {
        self.file = file;
        self
    }
}

impl RenderOnce for FileLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            file,
            line,
            base,
            review,
            ..
        } = self;

        let index = line.index;
        let write_note = {
            let base = base.clone();
            let index = index.clone();
            let review = review.clone();
            move |_: ClickEvent| {
                review.write().write_on(index);
                focus_on(&field_id_of(&base.peek()));
            }
        };
        div()
            .child(
                div()
                    .look(cn([
                        Look::new().group("line").relative().flex(),
                        row_look_of(line.kind),
                    ]))
                    .child(
                        html::button()
                            .look(add_note_look())
                            .id(line_id_of(&base.peek(), index))
                            .aria_label(format!("Comment on line {}", index + 1))
                            .on_click(write_note)
                            .child(PlusIcon::new()),
                    )
                    .child(
                        div()
                            .look(cn([number_look(), Look::new().w(rems(3.5))]))
                            .child(number_text_of(line.new_number.or(line.old_number))),
                    )
                    .child(
                        div()
                            .look(mark_look_of(line.kind))
                            .child(mark_of(line.kind)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new().min_w_0().flex_1().pr_4().whitespace_normal(),
                            ]))
                            .child(line.text.clone()),
                    ),
            )
            .children(
                review
                    .read()
                    .notes_on(file, index)
                    .into_iter()
                    .map(|note| NoteView::new(note.clone(), review).key(note.id)),
            )
            .when(review.read().writing == Some(index), |parent| {
                parent.child(NoteForm::new(base, review))
            })
    }
}

struct FileRow {
    key: Key,
    file: usize,
    review: Signal<Review>,
}

component!(FileRow);

impl FileRow {
    #[track_caller]
    pub fn new(review: Signal<Review>) -> Self {
        Self {
            key: Key::here(),
            file: 0,
            review,
        }
    }

    pub fn file(mut self, file: usize) -> Self {
        self.file = file;
        self
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { file, review, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_2().pl_2())
            .child(
                Checkbox::new()
                    .aria_label(format!("Read {}", FILES[file].path))
                    .checked(review.read().seen.contains(&file))
                    .on_checked_change({
                        let file = file.clone();
                        let review = review.clone();
                        move |_: bool| review.write().toggle_seen(file)
                    }),
            )
            .child(
                html::button()
                    .look(item_look())
                    .when_some(current_of(review.read().file == file), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let file = file.clone();
                        let review = review.clone();
                        move |_| review.write().open(file)
                    })
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(FILES[file].path),
                    )
                    .when(review.read().open_notes(file) > 0, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().primary_ink)
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .font_family(FONT)
                                        .tabular()
                                        .svg_look(|look| look.size_3p5()),
                                )
                                .child(MessageSquareIcon::new())
                                .child(review.read().open_notes(file).to_string()),
                        )
                    }),
            )
    }
}

pub struct DiffViewer04 {
    key: Key,
}

component!(DiffViewer04);
ndekoui_gpui::default_new!(DiffViewer04);

#[allow(dead_code)]
impl DiffViewer04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DiffViewer04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let review = use_signal(window, cx, Review::new);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let finish_file = {
            let review = review.clone();
            move |_: ClickEvent| {
                let file = review.peek().file;
                let was_seen = review.peek().seen.contains(&file);
                if !was_seen {
                    review.write().toggle_seen(file);
                }
                let next = (file + 1) % FILES.len();
                review.write().open(next);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .max_w(rems(56.0))
                    .md(|look| look.min_h_96().flex_row()),
            ]))
            .role(Role::Region)
            .aria_label("Files to read")
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_2()
                            .md(|look| {
                                look.hairline_r().w(rems(15.0)).flex_shrink_0().border_b_0()
                            }),
                    )
                    .role(Role::Complementary)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_2()
                                    .pt_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(review.read().message()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .role(Role::List)
                            .aria_label("Files")
                            .children(
                                (0..FILES.len())
                                    .map(|file| FileRow::new(review).key(file).file(file)),
                            ),
                    ),
            )
            .children([review.read().file].into_iter().map(|file| {
                div()
                    .id(file)
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .transition(Moves::OPACITY, 200, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(
                        div()
                            .look(head_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .font_family(MONO)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(FILES[file].path),
                            )
                            .child(
                                Counts::new()
                                    .added(count_in(file, Kind::Added))
                                    .removed(count_in(file, Kind::Removed)),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().ml_auto())
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(finish_file)
                                    .child(CheckIcon::new())
                                    .child("Read, next file"),
                            ),
                    )
                    .child(div().look(cn([code_look(), Look::new().py_2()])).children(
                        lines_in(file).into_iter().map(|line| {
                            FileLine::new(line.clone(), base, review)
                                .key(line.index)
                                .file(file)
                        }),
                    ))
            }))
    }
}
