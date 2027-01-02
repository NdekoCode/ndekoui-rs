use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, FileTextIcon, SlidersIcon, TerminalIcon};
use ndekoui_gpui::json::JsonTokenKind;
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, Target, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::FADE;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::json_view::json_tokens_of;

use super::data::{EditorId, Scope, Snippet, SnippetLanguage, Transport};

pub type ConfigKey = (EditorId, Transport, Scope);

const FADE_OUT: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_IN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CONFIG_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_OUT,
    animate: FADE_IN,
    exit: FADE_OUT,
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

fn code_line_look() -> Look {
    Look::new()
        .mx_neg_1p5()
        .rounded(theme().radius_sm)
        .px_1p5()
        .whitespace_nowrap()
}

fn token_look_of(kind: JsonTokenKind) -> Look {
    match kind {
        JsonTokenKind::Key => Look::new().text_color(theme().foreground),
        JsonTokenKind::String => Look::new().text_color(theme().primary_ink),
        JsonTokenKind::Number => Look::new().text_color(theme().muted_foreground),
        JsonTokenKind::Literal => Look::new().text_color(theme().muted_foreground),
        JsonTokenKind::Mark => Look::new().text_color(theme().muted_foreground.opacity(0.6)),
        JsonTokenKind::Space => Look::new(),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Shown {
    key: ConfigKey,
    lines: Vec<String>,
    fresh: Vec<String>,
}

fn fresh_lines_of(is_same_editor: bool, before: &[String], after: &[String]) -> Vec<String> {
    if !is_same_editor {
        return Vec::new();
    }
    let fresh = after.iter().filter(|line| !before.contains(line));
    fresh.cloned().collect()
}

fn shown_after(previous: Option<&Shown>, key: ConfigKey, lines: Vec<String>) -> Shown {
    let Some(previous) = previous else {
        let fresh = Vec::new();
        return Shown { key, lines, fresh };
    };
    if previous.key == key {
        return previous.clone();
    }
    let is_same_editor = previous.key.0 == key.0;
    let fresh = fresh_lines_of(is_same_editor, &previous.lines, &lines);
    Shown { key, lines, fresh }
}

fn fresh_look_of(is_fresh: bool) -> Look {
    if is_fresh {
        return Look::new()
            .transition(Moves::COLORS, 1000, Curve::Out)
            .starting(|look| look.bg(theme().primary.opacity(0.25)));
    }
    Look::new()
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.94)
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
}

fn copy_word_of(is_copied: bool, copy_label: &'static str) -> &'static str {
    if is_copied {
        return "Copied";
    }
    copy_label
}

struct LabelGlyph {
    key: Key,
    language: SnippetLanguage,
}

component!(LabelGlyph);

impl LabelGlyph {
    #[track_caller]
    pub fn new(language: SnippetLanguage) -> Self {
        Self {
            key: Key::here(),
            language,
        }
    }
}

impl RenderOnce for LabelGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { language, .. } = self;

        if language == SnippetLanguage::Bash {
            return TerminalIcon::new()
                .look(Look::new().size_3p5().flex_shrink_0())
                .into_any_element();
        }
        if language == SnippetLanguage::Fields {
            return SlidersIcon::new()
                .look(Look::new().size_3p5().flex_shrink_0())
                .into_any_element();
        }
        FileTextIcon::new()
            .look(Look::new().size_3p5().flex_shrink_0())
            .into_any_element()
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ConfigView {
    editor_id: EditorId,
    language: SnippetLanguage,
    lines: Vec<String>,
    fresh: Vec<String>,
}

fn key_of_config(config: &ConfigView) -> EditorId {
    config.editor_id
}

#[derive(Clone, Debug, PartialEq)]
struct CodeRow {
    key: String,
    line: String,
    is_fresh: bool,
}

fn code_rows_of(config: &ConfigView) -> Vec<CodeRow> {
    let lines = config.lines.iter().enumerate();
    let rows = lines.map(|(index, line)| CodeRow {
        key: format!("{index}:{line}"),
        line: line.clone(),
        is_fresh: config.fresh.contains(line),
    });
    rows.collect()
}

struct CodeLine {
    key: Key,
    line: String,
    language: SnippetLanguage,
    is_fresh: bool,
}

component!(CodeLine);

impl CodeLine {
    #[track_caller]
    pub fn new(language: SnippetLanguage) -> Self {
        Self {
            key: Key::here(),
            line: String::new(),
            language,
            is_fresh: false,
        }
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn is_fresh(mut self, is_fresh: bool) -> Self {
        self.is_fresh = is_fresh;
        self
    }
}

impl RenderOnce for CodeLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            line,
            language,
            is_fresh,
            ..
        } = self;

        let look = cn([code_line_look(), fresh_look_of(is_fresh)]);
        if language != SnippetLanguage::Json {
            return div().look(look).child(line).into_any_element();
        }
        let tokens = json_tokens_of(&line);

        html::sentence()
            .look(look)
            .children(tokens.into_iter().map(|token| {
                div()
                    .look(token_look_of(token.kind))
                    .child(token.text.clone())
            }))
            .into_any_element()
    }
}

struct ConfigPre {
    key: Key,
    config: ConfigView,
    presence: PresenceRow,
}

component!(ConfigPre);

impl ConfigPre {
    #[track_caller]
    pub fn new(config: ConfigView, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            config,
            presence,
        }
    }
}

impl RenderOnce for ConfigPre {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            config, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, CONFIG_FADE);
        let rows = code_rows_of(&config);
        let language = config.language;

        div()
            .look(cn([
                Look::new().font_family(MONO),
                Look::new()
                    .overflow_x_scroll()
                    .px_3()
                    .pb_3()
                    .font_family(MONO)
                    .text_xs()
                    .line_height(rems(1.5)),
                presence.look(),
            ]))
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new().flex().min_w_fit().flex_col(),
                    ]))
                    .children(rows.into_iter().map(|row| {
                        CodeLine::new(language)
                            .key(row.key.clone())
                            .line(row.line.clone())
                            .is_fresh(row.is_fresh)
                    })),
            )
            .carried(presence)
    }
}

pub struct ConfigBlock {
    key: Key,
    config_key: ConfigKey,
    snippet: Snippet,
    is_copied: bool,
    is_copy_pressed: bool,
    on_copy: EventHandler<()>,
}

component!(ConfigBlock);

#[allow(dead_code)]
impl ConfigBlock {
    #[track_caller]
    pub fn new(config_key: ConfigKey, snippet: Snippet) -> Self {
        Self {
            key: Key::here(),
            config_key,
            snippet,
            is_copied: false,
            is_copy_pressed: false,
            on_copy: Callback::new(|_| {}),
        }
    }

    pub fn is_copied(mut self, is_copied: bool) -> Self {
        self.is_copied = is_copied;
        self
    }

    pub fn is_copy_pressed(mut self, is_copy_pressed: bool) -> Self {
        self.is_copy_pressed = is_copy_pressed;
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(()) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }
}

impl RenderOnce for ConfigBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            config_key,
            snippet,
            is_copied,
            is_copy_pressed,
            on_copy,
            ..
        } = self;

        let shown = use_hook(window, cx, || {
            let lines = snippet.lines.clone();
            CopyValue::new(shown_after(None, config_key, lines))
        });
        let previous = shown.cloned();
        let lines = snippet.lines.clone();
        let current = shown_after(Some(&previous), config_key, lines);
        shown.set(current.clone());
        let config = ConfigView {
            editor_id: config_key.0,
            language: snippet.language,
            lines: snippet.lines.clone(),
            fresh: current.fresh,
        };
        let list = use_swap(window, cx, &config, key_of_config);
        let rows = list.rows();
        let language_key = format!("{:?}", snippet.language);
        let label = snippet.label;
        let copied_key = is_copied.to_string();
        let copy_word = copy_word_of(is_copied, snippet.copy_label);
        let copy_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_copy_pressed),
        ]);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_lg)
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_10()
                            .items_center()
                            .gap_2()
                            .pl_3()
                            .pr_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(language_key)
                                    .content(move || LabelGlyph::new(snippet.language)),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate().font_family(MONO))
                                    .child(Swap::new().swap_key(label).content(move || label)),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(copy_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_copy.call(()))
                            .child(Swap::new().swap_key(copied_key).content(move || {
                                Roots::new()
                                    .when(is_copied, |parent| {
                                        parent.child(CheckIcon::new().look(
                                            Look::new().text_color(theme().success_foreground),
                                        ))
                                    })
                                    .when(!is_copied, |parent| parent.child(CopyIcon::new()))
                            }))
                            .child(Swap::new().swap_key(copy_word).content(move || copy_word)),
                    ),
            )
            .child(
                AnimatedSize::new()
                    .look(Look::new().m_0())
                    .content_look(Look::new().relative().p_0())
                    .children(rows.into_iter().map(|row| {
                        ConfigPre::new(row.item, row.presence).key(format!("{:?}", row.key))
                    })),
            )
    }
}
