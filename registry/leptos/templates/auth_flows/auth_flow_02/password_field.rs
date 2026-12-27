#![allow(dead_code, reason = "a page uses only some of the parts")]

use leptos::ev;
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, CircleIcon, EyeIcon, EyeOffIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::rules::{RULE_COUNT, rules_of};

fn input_type_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide password";
    }
    "Show password"
}

fn rule_class_of(is_met: bool) -> &'static str {
    if is_met {
        return "text-foreground flex items-center gap-2 transition-colors duration-150";
    }
    "text-muted-foreground flex items-center gap-2 transition-colors duration-150"
}

fn reveal_glyph_of(is_revealed: bool) -> AnyView {
    if is_revealed {
        return view! { <EyeOffIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

fn rule_glyph_of(is_met: bool) -> AnyView {
    if is_met {
        return view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any();
    }
    view! { <CircleIcon class="size-3.5 opacity-60" /> }.into_any()
}

#[component]
pub fn PasswordField(
    #[prop(default = "Password")] label: &'static str,
    value: RwSignal<String>,
    error: RwSignal<Option<String>>,
    #[prop(default = "current-password")] autocomplete: &'static str,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(optional)] takes_focus: bool,
    #[prop(into, optional)] aside: Option<ViewFn>,
) -> impl IntoView {
    let is_revealed = RwSignal::new(false);
    let input_ref = NodeRef::<InputElement>::new();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let glyph_key = Signal::derive(move || is_revealed.get().to_string());
    let change = move |next: String| {
        value.set(next);
        error.set(None);
    };
    let toggle_reveal = move |_: ev::MouseEvent| is_revealed.update(|current| *current = !*current);
    Effect::new(move |_| {
        if !takes_focus {
            return;
        }
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    view! {
        <Field invalid=has_error class="gap-0">
            <div class="mb-1.5 flex items-center justify-between gap-3">
                <FieldLabel>{label}</FieldLabel>
                {aside.map(|aside| aside.run())}
            </div>
            <div class="relative">
                <Input
                    node_ref=input_ref
                    attr:r#type=move || input_type_of(is_revealed.get())
                    attr:autocomplete=autocomplete
                    attr:autocapitalize="none"
                    attr:spellcheck="false"
                    attr:readonly=move || read_only.get()
                    value=value
                    on_value_change=change
                    class="pr-10"
                />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=move || reveal_label_of(is_revealed.get())
                    on_click=toggle_reveal
                    class="text-muted-foreground absolute top-1/2 right-0.5 -translate-y-1/2"
                >
                    <Swap swap_key=glyph_key>{move || reveal_glyph_of(is_revealed.get())}</Swap>
                </Button>
            </div>
            <ErrorPresence error=error />
        </Field>
    }
}

fn rule_view(index: usize, password: RwSignal<String>) -> impl IntoView {
    let rule = Memo::new(move |_| password.with(|text| rules_of(text)[index]));
    let glyph_key = Signal::derive(move || rule.get().is_met.to_string());
    view! {
        <li class=move || rule_class_of(rule.get().is_met)>
            <Swap swap_key=glyph_key class="size-4">
                {move || rule_glyph_of(rule.get().is_met)}
            </Swap>
            {move || rule.get().label}
        </li>
    }
}

#[component]
pub fn RuleList(password: RwSignal<String>) -> impl IntoView {
    let rows = (0..RULE_COUNT).map(move |index| rule_view(index, password));
    let summary = move || {
        let rules = password.with(|text| rules_of(text));
        let met_count = rules.iter().filter(|rule| rule.is_met).count();
        format!("{met_count} of {RULE_COUNT} rules met")
    };
    view! {
        <ul class="grid gap-1.5 text-xs">{rows.collect_view()}</ul>
        <span aria-live="polite" class="sr-only">
            {summary}
        </span>
    }
}
