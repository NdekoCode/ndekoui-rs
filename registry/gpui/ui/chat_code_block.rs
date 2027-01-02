use std::ops::Range;
use std::rc::Rc;

use gpui::{BoxShadow, HighlightStyle, Rgba, StyledText, black};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::highlight::{ThemedToken, tokens_of};
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::{MONO, theme};
use ndekoui_gpui::time::wait_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const DEFAULT_LANGUAGE: &str = "tsx";

const COPIED_FOR_MS: u64 = 1600;

const LIGHT_TEXT: &str = "#24292E";

const DARK_TEXT: &str = "#E1E4E8";

fn code_block() -> Look {
    let fall = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .flex()
        .flex_col()
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .text_color(theme().card_foreground)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[fall])
}

fn code_area() -> Look {
    Look::new()
        .w_full()
        .font_family(MONO)
        .text_size(px(13.0))
        .line_height(relative(1.625))
}

fn code_block_group() -> Look {
    Look::new()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .py(px(6.0))
        .pl_4()
        .pr(px(6.0))
}

fn code_block_language() -> Look {
    Look::new()
        .font_family(MONO)
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme().muted_foreground)
}

pub struct CodeBlock {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(CodeBlock);
ndekoui_gpui::default_new!(CodeBlock);

impl CodeBlock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for CodeBlock {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .look(cn([code_block(), self.look]))
            .children(self.children)
    }
}

type Lines = Rc<Vec<Vec<ThemedToken>>>;

/// The last code read, so that a redraw does not read it again.
#[derive(Clone)]
struct Highlighted {
    code: SharedString,
    language: SharedString,
    lines: Lines,
}

impl Highlighted {
    fn new(code: SharedString, language: SharedString) -> Self {
        let lines = tokens_of(&code, &language);
        Self {
            code,
            language,
            lines: Rc::new(lines),
        }
    }

    fn is_for(&self, code: &SharedString, language: &SharedString) -> bool {
        let is_same_code = self.code == *code;
        let is_same_language = self.language == *language;
        is_same_code && is_same_language
    }
}

fn color_of(hex: &str) -> Hsla {
    let color = Rgba::try_from(hex).unwrap_or_default();
    color.into()
}

fn plain_color() -> Hsla {
    if theme().is_dark {
        return color_of(DARK_TEXT);
    }
    color_of(LIGHT_TEXT)
}

fn token_color_of(token: &ThemedToken) -> Option<Hsla> {
    let tone = token.tone?;
    if theme().is_dark {
        return Some(color_of(tone.dark()));
    }
    Some(color_of(tone.light()))
}

fn styled_code_of(lines: &[Vec<ThemedToken>]) -> StyledText {
    let mut text = String::new();
    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        for token in line {
            let start = text.len();
            text.push_str(&token.text);
            let Some(color) = token_color_of(token) else {
                continue;
            };
            let ink = HighlightStyle {
                color: Some(color),
                ..HighlightStyle::default()
            };
            highlights.push((start..text.len(), ink));
        }
    }
    StyledText::new(text).with_highlights(highlights)
}

pub struct CodeBlockCode {
    key: Key,
    code: SharedString,
    language: SharedString,
    look: Look,
}

component!(CodeBlockCode);
ndekoui_gpui::default_new!(CodeBlockCode);

impl CodeBlockCode {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            code: SharedString::default(),
            language: SharedString::from(DEFAULT_LANGUAGE),
            look: Look::new(),
        }
    }

    pub fn code(mut self, code: impl Into<SharedString>) -> Self {
        self.code = code.into();
        self
    }

    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = language.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CodeBlockCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let code = self.code;
        let language = self.language;
        let kept = use_hook(window, cx, || CopyValue::new(None::<Highlighted>));
        let last = kept.get();
        let last = last.filter(|last| last.is_for(&code, &language));
        let highlighted = last.unwrap_or_else(|| {
            let next = Highlighted::new(code, language);
            kept.set(Some(next.clone()));
            next
        });
        let code = div()
            .flex_shrink_0()
            .min_w_full()
            .px_4()
            .py_3()
            .whitespace_nowrap()
            .text_color(plain_color())
            .child(styled_code_of(&highlighted.lines));
        div()
            .id("code")
            .flex()
            .overflow_x_scroll()
            .look(cn([code_area(), self.look]))
            .child(code)
    }
}

pub struct CodeBlockGroup {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(CodeBlockGroup);
ndekoui_gpui::default_new!(CodeBlockGroup);

impl CodeBlockGroup {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for CodeBlockGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CodeBlockGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .look(cn([code_block_group(), self.look]))
            .children(self.children)
    }
}

pub struct CodeBlockLanguage {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(CodeBlockLanguage);
ndekoui_gpui::default_new!(CodeBlockLanguage);

impl CodeBlockLanguage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for CodeBlockLanguage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CodeBlockLanguage {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .look(cn([code_block_language(), self.look]))
            .children(self.children)
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy code"
}

fn copy_glyph_of(is_copied: bool) -> AnyElement {
    let look = Look::new().size(px(14.0));
    if is_copied {
        return CheckIcon::new().look(look).into_any_element();
    }
    CopyIcon::new().look(look).into_any_element()
}

fn cancel_reset(reset: CopyValue<Option<Task>>) {
    let pending = reset.write().take();
    if let Some(task) = pending {
        task.cancel();
    }
}

fn flag_copied(is_copied: Signal<bool>, reset: CopyValue<Option<Task>>) {
    cancel_reset(reset);
    is_copied.set(true);
    let unflag = spawn(async move {
        wait_ms(COPIED_FOR_MS).await;
        is_copied.set(false);
    });
    reset.set(Some(unflag));
}

pub struct CodeBlockCopyButton {
    key: Key,
    code: SharedString,
    on_copy_error: Option<Callback<()>>,
    look: Look,
}

component!(CodeBlockCopyButton);
ndekoui_gpui::default_new!(CodeBlockCopyButton);

impl CodeBlockCopyButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            code: SharedString::default(),
            on_copy_error: None,
            look: Look::new(),
        }
    }

    pub fn code(mut self, code: impl Into<SharedString>) -> Self {
        self.code = code.into();
        self
    }

    pub fn on_copy_error(mut self, on_copy_error: impl Fn(()) + 'static) -> Self {
        self.on_copy_error = Some(Callback::new(on_copy_error));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CodeBlockCopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_copied = use_signal(window, cx, || false);
        let reset = use_hook(window, cx, || CopyValue::new(None::<Task>));
        use_drop(window, cx, move || cancel_reset(reset));
        let copied = is_copied.get();
        let code = self.code;
        let on_copy_error = self.on_copy_error;
        let copy = move |_| {
            let copied_text = code.to_string();
            let on_copy_error = on_copy_error.clone();
            spawn(async move {
                let has_written = write_text(copied_text).await;
                if has_written {
                    flag_copied(is_copied, reset);
                    return;
                }
                if let Some(on_copy_error) = on_copy_error {
                    on_copy_error.call(());
                }
            });
        };
        let look = Look::new().text_color(theme().muted_foreground);
        let glyph = Swap::new()
            .swap_key(copied.to_string())
            .content(move || copy_glyph_of(copied));
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .aria_label(copy_label_of(copied))
            .look(cn([look, self.look]))
            .on_click(copy)
            .child(glyph)
    }
}
