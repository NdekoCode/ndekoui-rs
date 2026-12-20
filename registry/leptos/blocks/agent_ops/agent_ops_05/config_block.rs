use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, FileTextIcon, SlidersIcon, TerminalIcon};
use ndekoui_leptos::json::JsonTokenKind;
use ndekoui_leptos::motion::{
    PresenceList, PresenceMotion, PresenceRow, Target, use_row_presence, use_swap,
};

use crate::components::lib::motion_presets::FADE;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::json_view::json_tokens_of;

use super::data::{EditorId, Scope, Snippet, SnippetLanguage, Transport};
use super::item_in;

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

fn label_glyph_of(language: SnippetLanguage) -> AnyView {
    if language == SnippetLanguage::Bash {
        return view! { <TerminalIcon class="size-3.5 shrink-0" /> }.into_any();
    }
    if language == SnippetLanguage::Fields {
        return view! { <SlidersIcon class="size-3.5 shrink-0" /> }.into_any();
    }
    view! { <FileTextIcon class="size-3.5 shrink-0" /> }.into_any()
}

fn copy_glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="text-success-foreground" /> }.into_any();
    }
    view! { <CopyIcon /> }.into_any()
}

/// A line as text, or tinted by piece when it is JSON.
fn code_content_of(line: &str, language: SnippetLanguage) -> AnyView {
    if language != SnippetLanguage::Json {
        return line.to_string().into_any();
    }
    let tokens = json_tokens_of(line);
    let spans = tokens.into_iter().map(|token| {
        let class = token_class_of(token.kind);
        view! { <span class=class>{token.text}</span> }
    });
    spans.collect_view().into_any()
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
    language: SnippetLanguage,
}

fn code_rows_of(config: &ConfigView) -> Vec<CodeRow> {
    let lines = config.lines.iter().enumerate();
    let rows = lines.map(|(index, line)| CodeRow {
        key: format!("{index}:{line}"),
        line: line.clone(),
        language: config.language,
    });
    rows.collect()
}

/// A line of the config, lit once when an option brought it in.
#[component]
fn CodeLine(line: String, language: SnippetLanguage, config: Memo<ConfigView>) -> impl IntoView {
    let content = code_content_of(&line, language);
    let text = StoredValue::new(line);
    let class = move || {
        let line = text.get_value();
        let is_fresh = config.with(|config| config.fresh.contains(&line));
        cn(&[CODE_LINE, fresh_class_of(is_fresh)])
    };

    view! { <span class=class>{content}</span> }
}

/// One editor's config, fading in and out as the editor changes.
#[component]
fn ConfigPre(
    fallback: ConfigView,
    list: PresenceList<EditorId, ConfigView>,
    presence: PresenceRow,
) -> impl IntoView {
    let presence = use_row_presence(presence, CONFIG_FADE);
    let editor_id = fallback.editor_id;
    let config = Memo::new(move |_| {
        let found = item_in(&list, &editor_id);
        found.unwrap_or_else(|| fallback.clone())
    });
    let rows = move || config.with(code_rows_of);

    view! {
        <pre
            class="overflow-x-auto px-3 pb-3 font-mono text-xs leading-6"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <code class="flex min-w-max flex-col">
                <For each=rows key=|row| row.key.clone() let:row>
                    <CodeLine line=row.line language=row.language config=config />
                </For>
            </code>
        </pre>
    }
}

/// The config of the editor picked, with its label and a copy button.
/// Lines an option changes light once; another editor's config fades in.
#[component]
pub fn ConfigBlock(
    /// Changes with the editor and with each option, so the block knows a
    /// new config arrived.
    #[prop(into)]
    config_key: Signal<ConfigKey>,
    #[prop(into)] snippet: Signal<Snippet>,
    #[prop(into)] is_copied: Signal<bool>,
    #[prop(into)] is_copy_pressed: Signal<bool>,
    on_copy: Callback<()>,
) -> impl IntoView {
    let shown = Memo::new(move |previous: Option<&Shown>| {
        let key = config_key.get();
        let lines = snippet.with(|snippet| snippet.lines.clone());
        shown_after(previous, key, lines)
    });
    let language = Memo::new(move |_| snippet.with(|snippet| snippet.language));
    let label = Signal::derive(move || snippet.with(|snippet| snippet.label.to_string()));
    let language_key = Signal::derive(move || format!("{:?}", language.get()));
    let copied_key = Signal::derive(move || is_copied.get().to_string());
    let copy_word = Signal::derive(move || {
        let copy_label = snippet.with(|snippet| snippet.copy_label);
        copy_word_of(is_copied.get(), copy_label).to_string()
    });
    let copy_class = Signal::derive(move || {
        let pressed_class = pressed_quiet_of(is_copy_pressed.get());
        cn(&["text-muted-foreground", pressed_class])
    });
    let config = Signal::derive(move || {
        let key = config_key.get();
        let fresh = shown.with(|shown| shown.fresh.clone());
        let lines = snippet.with(|snippet| snippet.lines.clone());
        ConfigView {
            editor_id: key.0,
            language: language.get(),
            lines,
            fresh,
        }
    });
    let list = use_swap(config, key_of_config);

    view! {
        <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col rounded-lg">
            <div class="flex h-10 items-center gap-2 ps-3 pe-1.5">
                <span class="text-muted-foreground flex min-w-0 flex-1 items-center gap-2 text-xs">
                    <Swap swap_key=language_key>{label_glyph_of(language.get_untracked())}</Swap>
                    <span class="min-w-0 truncate font-mono">
                        <Swap swap_key=label>{label.get_untracked()}</Swap>
                    </span>
                </span>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_copy.run(())
                    class=copy_class
                >
                    <Swap swap_key=copied_key>{copy_glyph_of(is_copied.get_untracked())}</Swap>
                    <Swap swap_key=copy_word>{copy_word.get_untracked()}</Swap>
                </Button>
            </div>
            <AnimatedSize class="m-0" content_class="relative p-0">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <ConfigPre fallback=row.item list=list presence=row.presence />
                </For>
            </AnimatedSize>
        </div>
    }
}
