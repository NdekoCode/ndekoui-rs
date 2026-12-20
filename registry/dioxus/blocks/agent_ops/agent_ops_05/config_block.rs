use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, FileTextIcon, SlidersIcon, TerminalIcon};
use ndekoui_dioxus::json::JsonTokenKind;
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, Target, use_row_presence, use_swap};

use crate::components::lib::motion_presets::FADE;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::json_view::json_tokens_of;

use super::data::{EditorId, Scope, Snippet, SnippetLanguage, Transport};

/// The editor and the options a config is for: a new key means a new
/// config arrived.
pub type ConfigKey = (EditorId, Transport, Scope);

const FADE_OUT: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_IN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// Another editor's config fades in as the last one fades out.
const CONFIG_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_OUT,
    animate: FADE_IN,
    exit: FADE_OUT,
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

const CODE_LINE: &str = "-mx-1.5 rounded-sm px-1.5 whitespace-pre";

const fn token_class_of(kind: JsonTokenKind) -> &'static str {
    match kind {
        JsonTokenKind::Key => "text-foreground",
        JsonTokenKind::String => "text-primary-ink",
        JsonTokenKind::Number => "text-muted-foreground",
        JsonTokenKind::Literal => "text-muted-foreground",
        JsonTokenKind::Mark => "text-muted-foreground/60",
        JsonTokenKind::Space => "",
    }
}

/// The config last shown, and the lines the last change of an option
/// brought in.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    key: ConfigKey,
    lines: Vec<String>,
    fresh: Vec<String>,
}

/// A line is fresh when an option changed it; a new editor brings a whole
/// new config and none is.
fn fresh_lines_of(is_same_editor: bool, before: &[String], after: &[String]) -> Vec<String> {
    if !is_same_editor {
        return Vec::new();
    }
    let fresh = after.iter().filter(|line| !before.contains(line));
    fresh.cloned().collect()
}

/// What is shown once the config `key` with `lines` arrives.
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

/// A changed line lights once, then settles back into the block.
fn fresh_class_of(is_fresh: bool) -> &'static str {
    if is_fresh {
        return "transition-colors duration-1000 ease-out starting:bg-primary/25";
    }
    ""
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07] text-foreground";
    }
    ""
}

fn copy_word_of(is_copied: bool, copy_label: &'static str) -> &'static str {
    if is_copied {
        return "Copied";
    }
    copy_label
}

#[component]
fn LabelGlyph(language: SnippetLanguage) -> Element {
    if language == SnippetLanguage::Bash {
        return rsx! {
            TerminalIcon { class: "size-3.5 shrink-0" }
        };
    }
    if language == SnippetLanguage::Fields {
        return rsx! {
            SlidersIcon { class: "size-3.5 shrink-0" }
        };
    }
    rsx! {
        FileTextIcon { class: "size-3.5 shrink-0" }
    }
}

/// One editor's config in the block, with the lines an option just changed.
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

/// A line of a config, known by its place and its text.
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

/// A line of the config, tinted by piece when it is JSON, lit once when
/// an option brought it in.
#[component]
fn CodeLine(line: String, language: SnippetLanguage, is_fresh: bool) -> Element {
    let class = cn(&[CODE_LINE, fresh_class_of(is_fresh)]);
    if language != SnippetLanguage::Json {
        return rsx! {
            span { class, "{line}" }
        };
    }
    let tokens = json_tokens_of(&line);

    rsx! {
        span { class,
            for (index, token) in tokens.into_iter().enumerate() {
                span { key: "{index}", class: token_class_of(token.kind), "{token.text}" }
            }
        }
    }
}

/// One editor's config, fading in and out as the editor changes.
#[component]
fn ConfigPre(config: ConfigView, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, CONFIG_FADE);
    let rows = code_rows_of(&config);
    let language = config.language;

    rsx! {
        pre {
            class: "overflow-x-auto px-3 pb-3 font-mono text-xs leading-6",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            code { class: "flex min-w-max flex-col",
                for row in rows {
                    CodeLine {
                        key: "{row.key}",
                        line: row.line,
                        language,
                        is_fresh: row.is_fresh,
                    }
                }
            }
        }
    }
}

/// The config of the editor picked, with its label and a copy button.
/// Lines an option changes light once; another editor's config fades in.
#[component]
pub fn ConfigBlock(
    /// Changes with the editor and with each option, so the block knows a
    /// new config arrived.
    config_key: ConfigKey,
    snippet: Snippet,
    is_copied: bool,
    is_copy_pressed: bool,
    on_copy: EventHandler<()>,
) -> Element {
    let mut shown = use_hook(|| {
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
    let list = use_swap(&config, key_of_config);
    let rows = list.rows();
    let language_key = format!("{:?}", snippet.language);
    let label = snippet.label;
    let copied_key = is_copied.to_string();
    let copy_word = copy_word_of(is_copied, snippet.copy_label);
    let copy_class = cn(&["text-muted-foreground", pressed_quiet_of(is_copy_pressed)]);

    rsx! {
        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col rounded-lg",
            div { class: "flex h-10 items-center gap-2 ps-3 pe-1.5",
                span { class: "text-muted-foreground flex min-w-0 flex-1 items-center gap-2 text-xs",
                    Swap { swap_key: language_key,
                        LabelGlyph { language: snippet.language }
                    }
                    span { class: "min-w-0 truncate font-mono",
                        Swap { swap_key: label, "{label}" }
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_copy.call(()),
                    class: copy_class,
                    Swap { swap_key: copied_key,
                        if is_copied {
                            CheckIcon { class: "text-success-foreground" }
                        }
                        if !is_copied {
                            CopyIcon {}
                        }
                    }
                    Swap { swap_key: copy_word, "{copy_word}" }
                }
            }
            AnimatedSize { class: "m-0", content_class: "relative p-0",
                for row in rows {
                    ConfigPre {
                        key: "{row.key:?}",
                        config: row.item,
                        presence: row.presence,
                    }
                }
            }
        }
    }
}
