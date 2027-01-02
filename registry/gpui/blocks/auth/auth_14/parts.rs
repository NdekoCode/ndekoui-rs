#![allow(dead_code, reason = "a page uses only some of the parts")]

use gpui::FocusHandle;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::Icon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

fn note_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .text_color(theme().muted_foreground)
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_xs()
        .line_height(rems(1.0))
}

fn title_block_look() -> Look {
    Look::new().flex().flex_col().gap_1p5()
}

fn mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

pub fn glyph(icon: Icon, look: Look) -> AnyElement {
    icon.draw().look(look).into_any_element()
}

pub fn focus_problem() {
    page::focus_on("[aria-invalid=\"true\"]");
}

pub fn focus_title() {
    page::focus_on("h1, h2");
}

pub fn focus_node(node: FocusHandle) {
    spawn(async move {
        control::focus(&node);
    });
}

#[track_caller]
pub fn use_delay(
    window: &mut Window,
    cx: &mut App,
    is_waiting: Signal<bool>,
    delay_ms: u64,
    on_end: impl FnMut() + Clone + 'static,
) {
    use_cleanup_effect(window, cx, move || {
        if !is_waiting() {
            return;
        }
        let timer = start_timeout(on_end.clone(), delay_ms);
        on_cleanup(move || timer.clear());
    });
}

pub struct BrandLine {
    key: Key,
    name: &'static str,
    children: Vec<AnyElement>,
}

component!(BrandLine);
ndekoui_gpui::default_new!(BrandLine);

#[allow(dead_code)]
impl BrandLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            children: Vec::new(),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl ParentElement for BrandLine {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BrandLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, children, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_2p5())
            .child(
                div()
                    .look(mark_look())
                    .data("aria-hidden", true)
                    .children(children),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(name),
            )
    }
}

pub struct StepTitle {
    key: Key,
    title: String,
    takes_focus: bool,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(StepTitle);
ndekoui_gpui::default_new!(StepTitle);

#[allow(dead_code)]
impl StepTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            takes_focus: false,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn takes_focus(mut self, takes_focus: bool) -> Self {
        self.takes_focus = takes_focus;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for StepTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StepTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            takes_focus,
            look,
            children,
            ..
        } = self;

        let extra = look.unwrap_or_default();
        let looks = cn([title_block_look(), extra]);
        let mount_title = move |event: FocusHandle| {
            if takes_focus {
                focus_node(event);
            }
        };
        div()
            .look(looks)
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .text_xl()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .tabindex(-1)
                    .on_mounted(mount_title)
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .children(children),
            )
    }
}

pub struct PreviewNote {
    key: Key,
    text: String,
    secret: Option<String>,
}

component!(PreviewNote);
ndekoui_gpui::default_new!(PreviewNote);

#[allow(dead_code)]
impl PreviewNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            secret: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn secret(mut self, secret: impl Into<String>) -> Self {
        self.secret = Some(secret.into());
        self
    }
}

impl RenderOnce for PreviewNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, secret, .. } = self;

        div()
            .look(note_look())
            .child(text)
            .when_some(secret, |parent, secret| {
                parent.child(" ").child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .font_weight(FontWeight::MEDIUM)
                                .tabular(),
                        )
                        .child(secret),
                )
            })
    }
}

#[allow(dead_code)]
pub struct TextField {
    key: Key,
    label: &'static str,
    value: Signal<String>,
    error: Signal<Option<String>>,
    kind: &'static str,
    autocomplete: &'static str,
    placeholder: &'static str,
    hint: Option<&'static str>,
    read_only: bool,
    takes_focus: bool,
}

component!(TextField);

#[allow(dead_code)]
impl TextField {
    #[track_caller]
    pub fn new(value: Signal<String>, error: Signal<Option<String>>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value,
            error,
            kind: "text",
            autocomplete: "off",
            placeholder: "",
            hint: None,
            read_only: false,
            takes_focus: false,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn kind(mut self, kind: &'static str) -> Self {
        self.kind = kind;
        self
    }

    pub fn autocomplete(mut self, autocomplete: &'static str) -> Self {
        self.autocomplete = autocomplete;
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = Some(hint);
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn takes_focus(mut self, takes_focus: bool) -> Self {
        self.takes_focus = takes_focus;
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            error,
            kind,
            placeholder,
            hint,
            read_only,
            takes_focus,
            ..
        } = self;

        let has_error = error.read().is_some();
        let change = {
            let error = error.clone();
            let value = value.clone();
            move |next: String| {
                value.set(next);
                error.set(None);
            }
        };
        let mount_input = move |event: FocusHandle| {
            if takes_focus {
                focus_node(event);
            }
        };
        Field::new()
            .look(Look::new().gap_0())
            .invalid(has_error)
            .child(FieldLabel::new().look(Look::new().mb_1p5()).child(label))
            .child(
                Input::new()
                    .r#type(kind)
                    .placeholder(placeholder)
                    .readonly(read_only)
                    .value(value())
                    .on_value_change(change)
                    .on_mounted(mount_input),
            )
            .child(ErrorPresence::new().error(error()))
            .when_some(hint, |parent, hint| {
                parent.child(
                    FieldDescription::new()
                        .look(Look::new().pt_1p5())
                        .child(hint),
                )
            })
    }
}
