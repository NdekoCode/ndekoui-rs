use leptos::ev;
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use ndekoui_leptos::icons::{EyeIcon, EyeOffIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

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

fn reveal_glyph_of(is_revealed: bool) -> AnyView {
    if is_revealed {
        return view! { <EyeOffIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

fn focus_on_mount(input_ref: NodeRef<InputElement>) {
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
}

#[component]
pub fn PasswordField(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] error: Signal<Option<String>>,
    autocomplete: &'static str,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(optional)] auto_focus: bool,
    #[prop(into, optional)] aside: Option<ViewFn>,
    #[prop(into)] on_value_change: Callback<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let is_revealed = RwSignal::new(false);
    let input_ref = NodeRef::<InputElement>::new();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let glyph_key = Signal::derive(move || is_revealed.get().to_string());
    let toggle_reveal = move |_: ev::MouseEvent| is_revealed.update(|current| *current = !*current);
    if auto_focus {
        focus_on_mount(input_ref);
    }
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
                    on_value_change=on_value_change
                    class="pr-10"
                />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=move || reveal_label_of(is_revealed.get())
                    attr:aria-pressed=move || is_revealed.get().to_string()
                    on_click=toggle_reveal
                    class="text-muted-foreground absolute top-1/2 right-0.5 -translate-y-1/2"
                >
                    <Swap swap_key=glyph_key>{move || reveal_glyph_of(is_revealed.get())}</Swap>
                </Button>
            </div>
            <ErrorPresence error=error />
            {children.map(|children| children())}
        </Field>
    }
}
