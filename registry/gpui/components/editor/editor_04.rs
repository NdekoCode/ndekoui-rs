use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::highlight::{ThemedToken, tokens_of};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, FileTextIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;

use super::parts::blocks::{TextEdit, byte_index_of, units_of};
use super::parts::field::{select_range, with_selection};
use super::parts::surface::card_look;

const INDENT: &str = "  ";

fn code_text_look() -> Look {
    Look::new()
        .font_family(MONO)
        .text_size(px(13.0))
        .line_height(rems(1.5))
        .whitespace_nowrap()
}

fn field_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .size_full()
        .overflow_hidden()
        .bg(transparent_black())
        .py_3()
        .pr_4()
        .pl_3()
        .text_color(transparent_black())
        .selection(|look| look.bg(theme().primary.opacity(0.25)))
}

fn token_look() -> Look {
    Look::new()
        .using(|look, vars| look.text_color(vars.color("light")))
        .dark(|look| look.using(|look, vars| look.text_color(vars.color("dark"))))
}

fn file_tab_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-selected", |look| {
            look.bg(theme().card)
                .text_color(theme().foreground)
                .ring(theme().hairline, theme().border)
        })
        .svg_look(|look| look.size_3p5())
}

fn line_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground.opacity(0.6))
        .block()
        .px_3()
        .text_right()
        .when_data("current", |look| look.text_color(theme().foreground))
}

#[derive(Clone)]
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

fn token_style_of(token: &ThemedToken) -> Look {
    let Some(tone) = token.tone else {
        return Look::new();
    };
    let light = tone.light();
    let dark = tone.dark();
    Look::new()
        .var("light", css_color(light))
        .var("dark", css_color(dark))
}

fn token_look_of(token: &ThemedToken) -> Look {
    match token.tone {
        Some(_) => token_look(),
        None => Look::new(),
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

struct DrawnCode {
    key: Key,
    text: String,
    language: &'static str,
}

component!(DrawnCode);

impl DrawnCode {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            language: "",
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn language(mut self, language: &'static str) -> Self {
        self.language = language;
        self
    }
}

impl RenderOnce for DrawnCode {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, language, .. } = self;

        div()
            .look(cn([
                Look::new().font_family(MONO),
                cn([
                    Look::new()
                        .pointer_events_none()
                        .min_h_72()
                        .py_3()
                        .pr_4()
                        .pl_3(),
                    code_text_look(),
                ]),
            ]))
            .data("aria-hidden", true)
            .children(
                tokens_of(&text, language)
                    .into_iter()
                    .enumerate()
                    .map(|(index, line)| {
                        html::sentence()
                            .id(index)
                            .look(Look::new().block().min_h_6())
                            .children(line.into_iter().enumerate().map(|(position, token)| {
                                div()
                                    .id(position)
                                    .look(cn([token_look_of(&token), token_style_of(&token)]))
                                    .child(token.text.clone())
                            }))
                    }),
            )
    }
}

pub struct Editor04 {
    key: Key,
}

component!(Editor04);
ndekoui_gpui::default_new!(Editor04);

#[allow(dead_code)]
impl Editor04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drafts = use_signal(window, cx, first_drafts);
        let active = use_signal(window, cx, || 0_usize);
        let caret = use_signal(window, cx, || 0_usize);
        let field_id = use_id(window, cx);
        let read_id = use_signal(window, cx, || field_id.clone());
        let file = &FILES[active()];
        let draft = drafts.read()[active()].clone();
        let current_line = line_of(&draft.text, caret());
        let column = column_of(&draft.text, caret());
        let is_changed = draft.is_changed();
        let read_caret = {
            let caret = caret.clone();
            let read_id = read_id.clone();
            move || {
                with_selection(&read_id.peek(), {
                    let caret = caret.clone();
                    move |start, _end| {
                        let caret = caret;
                        caret.set(start);
                    }
                });
            }
        };
        let save = {
            let active = active.clone();
            let drafts = drafts.clone();
            move || {
                let mut drafts = drafts.write();
                let draft = &mut drafts[*active.peek()];
                draft.saved = draft.text.clone();
            }
        };
        let edit = {
            let active = active.clone();
            let caret = caret.clone();
            let drafts = drafts.clone();
            move |key: EditKey| {
                let id = read_id.peek().clone();
                with_selection(&id.clone(), {
                    let active = active.clone();
                    let caret = caret.clone();
                    let drafts = drafts.clone();
                    move |start, end| {
                        let drafts = drafts;
                        let caret = caret;
                        let index = *active.peek();
                        let next = edit_of(key, &drafts.peek()[index].text, start, end);
                        drafts.write()[index].text = next.text;
                        caret.set(next.start);
                        select_range(&id, next.start, next.end);
                    }
                });
            }
        };
        let press_key = {
            let save = save.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                let has_command = modifiers.control || modifiers.platform;
                let key = html::key_of(&event).to_string();
                let Some(key) = edit_key_of(&key, modifiers.shift, has_command) else {
                    return;
                };
                prevent_default();
                if key == EditKey::Save {
                    save();
                    return;
                }
                edit(key);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new().w_full().max_w(rems(42.0)).overflow_hidden(),
            ]))
            .role(Role::Region)
            .aria_label("Code editor")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .items_center()
                            .gap_1()
                            .p_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .gap_1()
                                    .overflow_x_scroll()
                                    .p_px(),
                            )
                            .role(Role::TabList)
                            .aria_label("Open files")
                            .children(FILES.iter().enumerate().map(|(index, file)| {
                                html::button()
                                    .key(file.name)
                                    .look(file_tab_look())
                                    .role(Role::Tab)
                                    .aria_selected(index == active())
                                    .on_click({
                                        let active = active.clone();
                                        let caret = caret.clone();
                                        let index = index.clone();
                                        move |_| {
                                            active.set(index);
                                            caret.set(0);
                                        }
                                    })
                                    .child(FileTextIcon::new())
                                    .child(file.name)
                                    .when(drafts.read()[index].is_changed(), |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().primary)
                                                        .size_1p5()
                                                        .rounded_full(),
                                                )
                                                .role(Role::Image)
                                                .aria_label("Not saved"),
                                        )
                                    })
                            })),
                    )
                    .child(
                        CopyButton::new()
                            .text(draft.text.clone())
                            .label("Copy the file"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().max_h_96().overflow_scroll())
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .bg(theme().card)
                                    .sticky()
                                    .left_0()
                                    .z(10)
                                    .flex_shrink_0()
                                    .py_3()
                                    .tabular()
                                    .select_none(),
                                code_text_look(),
                            ]))
                            .data("aria-hidden", true)
                            .children((1..=line_count_of(&draft.text)).map(|line| {
                                div()
                                    .id(line)
                                    .look(line_look())
                                    .data("current", line == current_line)
                                    .data("current=false", !(line == current_line))
                                    .data("current=true", line == current_line)
                                    .child(line.to_string())
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().min_w_fit().flex_1())
                            .child(
                                DrawnCode::new()
                                    .text(draft.text.clone())
                                    .language(file.language),
                            )
                            .child(
                                html::textarea()
                                    .key(file.name)
                                    .look(cn([field_look(), code_text_look()]))
                                    .id(field_id)
                                    .aria_label(format!("Code of {}", file.name))
                                    .value(draft.text.clone())
                                    .on_input({
                                        let active = active.clone();
                                        let drafts = drafts.clone();
                                        let read_caret = read_caret.clone();
                                        move |event| {
                                            drafts.write()[active()].text = event.value();
                                            read_caret();
                                        }
                                    })
                                    .on_key_down(press_key)
                                    .on_key_up({
                                        let read_caret = read_caret.clone();
                                        move |_| read_caret()
                                    })
                                    .on_click(move |_| read_caret()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .min_h_10()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(div().child(format!("Line {current_line}, column {column}")))
                    .child(
                        div()
                            .look(Look::new().max_sm(|look| look.hidden()))
                            .child("Tab indents, press Shift Tab to go back"),
                    )
                    .map(|parent| {
                        if is_changed {
                            return parent.child(
                                div()
                                    .look(Look::new().ml_auto().flex().gap_1p5())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| {
                                                let mut drafts = drafts.write();
                                                let draft = &mut drafts[active()];
                                                draft.text = draft.saved.clone();
                                            })
                                            .child(RotateCcwIcon::new())
                                            .child("Revert"),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| save())
                                            .child(CheckIcon::new())
                                            .child("Save"),
                                    ),
                            );
                        }
                        parent.child(
                            div()
                                .look(Look::new().ml_auto())
                                .role(Role::Status)
                                .child("Saved"),
                        )
                    }),
            )
    }
}
