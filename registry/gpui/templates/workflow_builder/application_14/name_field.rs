use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::PencilIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

fn rename_input_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().foreground)
        .ring(px(3.0), theme().ring.opacity(0.25))
        .w_full()
        .min_w_0()
        .rounded(theme().radius_sm)
        .px_1()
        .text_base()
        .line_height(rems(1.5))
        .md(|look| look.text_size(px(13.0)))
}

fn name_button_look() -> Look {
    Look::new()
        .group("name")
        .mx_neg_1()
        .flex()
        .h_6()
        .min_w_0()
        .cursor_text()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_sm)
        .px_1()
        .text_left()
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn pencil_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3()
        .flex_shrink_0()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("name", |look| look.opacity(1.0))
        .group_focus_visible("name", |look| look.opacity(1.0))
}

fn new_name_of(next: &str, value: &str) -> Option<String> {
    let name = next.trim();
    let is_filled = !name.is_empty();
    let is_new_name = is_filled && name != value;
    if !is_new_name {
        return None;
    }
    Some(name.to_string())
}

fn settle_once(
    is_settled: CopyValue<bool>,
    on_settle: EventHandler<(Option<String>, bool)>,
    next: &str,
    value: &str,
    is_from_key: bool,
) {
    if *is_settled.peek() {
        return;
    }
    is_settled.set(true);
    let name = new_name_of(next, value);
    on_settle.call((name, is_from_key));
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

pub struct RenameInput {
    key: Key,
    value: String,
    label: String,
    on_settle: EventHandler<(Option<String>, bool)>,
    look: Option<Look>,
}

component!(RenameInput);
ndekoui_gpui::default_new!(RenameInput);

#[allow(dead_code)]
impl RenameInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            label: String::new(),
            on_settle: Callback::new(|_| {}),
            look: None,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_settle(mut self, on_settle: impl Fn((Option<String>, bool)) + 'static) -> Self {
        self.on_settle = Callback::new(on_settle);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for RenameInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            label,
            on_settle,
            look,
            ..
        } = self;

        let first = value.clone();
        let draft = use_signal(window, cx, move || first);
        let is_settled = use_hook(window, cx, || CopyValue::new(false));
        let key_value = value.clone();
        let settle_from_keys = {
            let draft = draft.clone();
            let is_settled = is_settled.clone();
            let on_settle = on_settle.clone();
            move |event: KeyDownEvent| {
                if html::is_composing(&event) {
                    return;
                }
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    prevent_default();
                    let typed = draft.peek().clone();
                    settle_once(is_settled, on_settle.clone(), &typed, &key_value, true);
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    stop_propagation();
                    settle_once(is_settled, on_settle.clone(), &key_value, &key_value, true);
                }
            }
        };
        let blur_value = value;
        let settle_on_blur = {
            let draft = draft.clone();
            move |_: ()| {
                let typed = draft.peek().clone();
                settle_once(is_settled, on_settle.clone(), &typed, &blur_value, false);
            }
        };
        let type_in = {
            let draft = draft.clone();
            move |event: FormEvent| {
                let text = event.value();
                draft.set(text);
            }
        };
        let select_all = move |_: ()| {
            page::select_active();
        };
        let caller_looks = look.unwrap_or_default();
        let looks = cn([rename_input_look(), caller_looks]);
        html::input()
            .look(looks)
            .value(draft.to_string())
            .aria_label(label)
            .on_input(type_in)
            .on_mounted(focus_mounted)
            .on_focus(select_all)
            .on_key_down(settle_from_keys)
            .on_blur(settle_on_blur)
    }
}

pub struct NameField {
    key: Key,
    value: String,
    label: String,
    action: String,
    on_rename: EventHandler<String>,
    look: Option<Look>,
}

component!(NameField);
ndekoui_gpui::default_new!(NameField);

#[allow(dead_code)]
impl NameField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            label: String::new(),
            action: String::new(),
            on_rename: Callback::new(|_| {}),
            look: None,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = action.into();
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn(String) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for NameField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            label,
            action,
            on_rename,
            look,
            ..
        } = self;

        let is_editing = use_signal(window, cx, || false);
        let should_focus = use_hook(window, cx, || CopyValue::new(false));
        let settle = {
            let is_editing = is_editing.clone();
            let should_focus = should_focus.clone();
            move |(name, is_from_key): (Option<String>, bool)| {
                is_editing.set(false);
                if let Some(name) = name {
                    on_rename.call(name);
                }
                if is_from_key {
                    should_focus.set(true);
                }
            }
        };
        let focus_if_asked = move |event: FocusHandle| {
            let is_asked = *should_focus.peek();
            if !is_asked {
                return;
            }
            should_focus.set(false);
            focus_mounted(event);
        };
        let caller_looks = look.unwrap_or_default();
        if is_editing() {
            let input_look = cn([
                Look::new().h_6().font_weight(FontWeight::MEDIUM),
                caller_looks,
            ]);
            return RenameInput::new()
                .look(input_look)
                .value(value)
                .label(label)
                .on_settle(settle)
                .into_any_element();
        }
        let button_look = cn([name_button_look(), caller_looks]);
        let aria_label = format!("{action}: {value}");
        html::button()
            .look(button_look)
            .aria_label(aria_label)
            .on_click(move |_| is_editing.set(true))
            .on_mounted(focus_if_asked)
            .child(div().look(Look::new().min_w_0().truncate()).child(value))
            .child(PencilIcon::new().look(pencil_look()))
            .into_any_element()
    }
}
