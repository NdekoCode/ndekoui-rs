use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::code_field::{CODE_LENGTH, CodeField};
use crate::components::auth_kit::parts::timing::use_after;

const CHECK_MS: u64 = 900;

const MISMATCH: &str = "That code does not match. Check it and try again";

#[derive(Clone, Copy, PartialEq)]
pub struct CodeCheck {
    code: Signal<String>,
    error: Signal<Option<String>>,
    checking: Signal<Option<String>>,
}

impl CodeCheck {
    pub fn is_checking(self) -> bool {
        self.checking.read().is_some()
    }

    pub fn change(self, text: String) {
        self.code.set(text);
        self.error.set(None);
    }

    pub fn complete(self, text: String) {
        self.checking.set(Some(text));
    }

    pub fn submit(self) {
        if self.checking.peek().is_some() {
            return;
        }
        let typed = self.code.peek().clone();
        let is_complete = typed.len() == CODE_LENGTH;
        if !is_complete {
            let problem = format!("Enter the {CODE_LENGTH} digits");
            self.error.set(Some(problem));
            return;
        }
        self.checking.set(Some(typed));
    }

    pub fn reset(self) {
        self.code.set(String::new());
        self.error.set(None);
        self.checking.set(None);
    }
}

#[track_caller]
pub fn use_code_check(
    window: &mut Window,
    cx: &mut App,
    expected: &'static str,
    mut on_right: impl FnMut() + Copy + 'static,
) -> CodeCheck {
    let code = use_signal(window, cx, String::new);
    let error = use_signal(window, cx, || None::<String>);
    let checking = use_signal(window, cx, || None::<String>);
    let finish = {
        let checking = checking.clone();
        let error = error.clone();
        move || {
            let typed = checking.peek().clone();
            checking.set(None);
            let is_right = typed.as_deref() == Some(expected);
            if is_right {
                on_right();
                return;
            }
            error.set(Some(MISMATCH.to_string()));
        }
    };
    use_after(
        window,
        cx,
        {
            let checking = checking.clone();
            move || checking.read().is_some()
        },
        CHECK_MS,
        finish,
    );
    CodeCheck {
        code,
        error,
        checking,
    }
}

pub struct CodeCheckField {
    key: Key,
    check: CodeCheck,
    label: String,
    auto_focus: bool,
}

component!(CodeCheckField);

#[allow(dead_code)]
impl CodeCheckField {
    #[track_caller]
    pub fn new(check: CodeCheck) -> Self {
        Self {
            key: Key::here(),
            check,
            label: String::new(),
            auto_focus: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }
}

impl RenderOnce for CodeCheckField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            check,
            label,
            auto_focus,
            ..
        } = self;

        CodeField::new()
            .label(label)
            .value(check.code.cloned())
            .when_some(check.error.cloned(), |parent, error| parent.error(error))
            .read_only(check.is_checking())
            .auto_focus(auto_focus)
            .on_value_change({
                let check = check.clone();
                move |text: String| check.change(text)
            })
            .on_value_complete(move |text: String| check.complete(text))
    }
}
