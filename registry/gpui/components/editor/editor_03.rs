use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BoldIcon, CodeIcon, ItalicIcon, LinkIcon, ListIcon, QuoteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::blocks::{BOLD, CODE, ITALIC, TextEdit, byte_index_of, toggle_mark, units_of};
use super::parts::field::{select_range, with_selection};
use super::parts::surface::card_look;

const FIRST_TEXT: &str = "## Release 2.4

The importer now reads **three formats** and keeps the order of your columns.

- Dates follow the language of the workspace
- Empty rows are skipped, and counted in the report
- `--dry-run` shows the result before writing

> Nothing changes for files you already imported.

1. Update the command line
2. Run the import once more
";

fn source_look() -> Look {
    Look::new()
        .bg(transparent_black())
        .block()
        .min_h_80()
        .w_full()
        .p_4()
        .font_family(MONO)
        .text_size(px(13.0))
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground))
}

fn panes_look() -> Look {
    Look::new()
        .grid()
        .children_look(|look| {
            look.not_last(|look| look.border_color(theme().foreground.opacity(0.1)))
        })
        .when_data("view=split", |look| {
            look.md(|look| {
                look.grid_cols(2)
                    .children_look(|look| look.not_last(|look| look.border_r(px(1.0))))
            })
        })
}

fn source_pane_look() -> Look {
    Look::new()
        .min_w_0()
        .group_data("editor", "view=preview", |look| look.hidden())
}

fn preview_pane_look() -> Look {
    Look::new()
        .border_color(theme().foreground.opacity(0.1))
        .min_h_80()
        .min_w_0()
        .p_4()
        .group_data("editor", "view=write", |look| look.hidden())
        .group_data("editor", "view=split", |look| {
            look.max_md(|look| look.border_t_1())
        })
}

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

fn tool_icon_of(tool: Tool) -> AnyElement {
    match tool {
        Tool::Bold => BoldIcon::new().into_any_element(),
        Tool::Italic => ItalicIcon::new().into_any_element(),
        Tool::Code => CodeIcon::new().into_any_element(),
        Tool::Link => LinkIcon::new().into_any_element(),
        Tool::List => ListIcon::new().into_any_element(),
        Tool::Quote => QuoteIcon::new().into_any_element(),
    }
}

pub struct Editor03 {
    key: Key,
}

component!(Editor03);
ndekoui_gpui::default_new!(Editor03);

#[allow(dead_code)]
impl Editor03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || FIRST_TEXT.to_string());
        let view = use_signal(window, cx, || "split".to_string());
        let field_id = use_id(window, cx);
        let shortcut_id = field_id.clone();
        let words = word_count_of(&text.read());
        let is_blank = text.read().trim().is_empty();
        let use_tool = {
            let text = text.clone();
            move |id: String, tool: Tool| {
                with_selection(&id.clone(), {
                    let text = text.clone();
                    move |start, end| {
                        let text = text;
                        let edit = tool.apply(&text.peek(), start, end);
                        text.set(edit.text);
                        select_range(&id, edit.start, edit.end);
                    }
                });
            }
        };
        let press_key = {
            let use_tool = use_tool.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                let has_command = modifiers.control || modifiers.platform;
                let tool = shortcut_of(&html::key_of(&event).to_string());
                if let Some(tool) = tool.filter(|_| has_command) {
                    prevent_default();
                    use_tool(shortcut_id.clone(), tool);
                }
            }
        };
        div()
            .look(cn([
                Look::new()
                    .group("editor")
                    .w_full()
                    .max_w(rems(56.0))
                    .overflow_hidden(),
                card_look(),
            ]))
            .role(Role::Region)
            .aria_label("Markdown editor")
            .data(format!("view={}", view()), true)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .p_1p5(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_0p5().group_data(
                                "editor",
                                "view=preview",
                                |look| look.invisible(),
                            ))
                            .role(Role::Toolbar)
                            .aria_label("Markdown marks")
                            .children(Tool::ALL.into_iter().map(|tool| {
                                Button::new()
                                    .key(tool.label())
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .hover(|look| look.text_color(theme().foreground)),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(tool.label())
                                    .on_mouse_down(move |_: ClickEvent| prevent_default())
                                    .on_click({
                                        let id = field_id.clone();
                                        {
                                            let tool = tool.clone();
                                            let use_tool = use_tool.clone();
                                            move |_| use_tool(id.clone(), tool)
                                        }
                                    })
                                    .child(tool_icon_of(tool))
                            })),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().ml_auto())
                            .label("View")
                            .value(view())
                            .segments(view_segments())
                            .on_value_change({
                                let view = view.clone();
                                move |next| view.set(next)
                            }),
                    ),
            )
            .child(
                div()
                    .look(panes_look())
                    .data(format!("view={}", view()), true)
                    .child(
                        div().look(source_pane_look()).child(
                            html::textarea()
                                .look(source_look())
                                .grows_to(340.0)
                                .id(field_id)
                                .aria_label("Markdown source")
                                .placeholder("Write in Markdown")
                                .value(text())
                                .on_input({
                                    let text = text.clone();
                                    move |event| text.set(event.value())
                                })
                                .on_key_down(press_key),
                        ),
                    )
                    .child(
                        div()
                            .look(preview_pane_look())
                            .aria_label("Preview")
                            .role(Role::Region)
                            .when(is_blank, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("The preview appears as you write."),
                                )
                            })
                            .child(Markdown::new().text(text())),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_4()
                            .py_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().tabular())
                            .child(count_of(words, "word", None)),
                    )
                    .child(CopyButton::new().text(text()).label("Copy the Markdown")),
            )
    }
}
