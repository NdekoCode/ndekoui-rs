use leptos::prelude::*;

use crate::components::auth_kit::parts::code_field::{CODE_LENGTH, CodeField};
use crate::components::auth_kit::parts::timing::use_after;

const CHECK_MS: u64 = 900;

const MISMATCH: &str = "That code does not match. Check it and try again";

#[derive(Clone, Copy, PartialEq)]
pub struct CodeCheck {
    code: RwSignal<String>,
    error: RwSignal<Option<String>>,
    checking: RwSignal<Option<String>>,
}

impl CodeCheck {
    pub fn is_checking(self) -> bool {
        self.checking.with(Option::is_some)
    }

    pub fn change(self, text: String) {
        self.code.set(text);
        self.error.set(None);
    }

    pub fn complete(self, text: String) {
        self.checking.set(Some(text));
    }

    pub fn submit(self) {
        if self.checking.with_untracked(Option::is_some) {
            return;
        }
        let typed = self.code.get_untracked();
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

pub fn use_code_check(expected: &'static str, on_right: impl Fn() + Copy + 'static) -> CodeCheck {
    let code = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let checking = RwSignal::new(None::<String>);
    let finish = move || {
        let typed = checking.get_untracked();
        checking.set(None);
        let is_right = typed.as_deref() == Some(expected);
        if is_right {
            on_right();
            return;
        }
        error.set(Some(MISMATCH.to_string()));
    };
    use_after(move || checking.with(Option::is_some), CHECK_MS, finish);
    CodeCheck {
        code,
        error,
        checking,
    }
}

#[component]
pub fn CodeCheckField(
    check: CodeCheck,
    #[prop(into)] label: String,
    #[prop(optional)] auto_focus: bool,
) -> impl IntoView {
    view! {
        <CodeField
            label=label
            value=check.code
            error=check.error
            read_only=Signal::derive(move || check.is_checking())
            auto_focus=auto_focus
            on_value_change=move |text: String| check.change(text)
            on_value_complete=move |text: String| check.complete(text)
        />
    }
}
