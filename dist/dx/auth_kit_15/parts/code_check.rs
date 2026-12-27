use dioxus::prelude::*;

use crate::components::auth_kit_15::parts::code_field::{CODE_LENGTH, CodeField};
use crate::components::auth_kit_15::parts::timing::use_after;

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

    pub fn change(mut self, text: String) {
        self.code.set(text);
        self.error.set(None);
    }

    pub fn complete(mut self, text: String) {
        self.checking.set(Some(text));
    }

    pub fn submit(mut self) {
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

    pub fn reset(mut self) {
        self.code.set(String::new());
        self.error.set(None);
        self.checking.set(None);
    }
}

pub fn use_code_check(
    expected: &'static str,
    mut on_right: impl FnMut() + Copy + 'static,
) -> CodeCheck {
    let code = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut checking = use_signal(|| None::<String>);
    let finish = move || {
        let typed = checking.peek().clone();
        checking.set(None);
        let is_right = typed.as_deref() == Some(expected);
        if is_right {
            on_right();
            return;
        }
        error.set(Some(MISMATCH.to_string()));
    };
    use_after(move || checking.read().is_some(), CHECK_MS, finish);
    CodeCheck {
        code,
        error,
        checking,
    }
}

#[component]
pub fn CodeCheckField(
    check: CodeCheck,
    #[props(into)] label: String,
    #[props(default)] auto_focus: bool,
) -> Element {
    rsx! {
        CodeField {
            label,
            value: check.code.cloned(),
            error: check.error.cloned(),
            read_only: check.is_checking(),
            auto_focus,
            on_value_change: move |text: String| check.change(text),
            on_value_complete: move |text: String| check.complete(text),
        }
    }
}
