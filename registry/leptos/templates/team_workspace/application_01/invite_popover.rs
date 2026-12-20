//! Invites one person to the team by e-mail address: a typo or an address
//! already invited is said under the field instead of being sent.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::UserRoundPlusIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Align, InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverContent,
    PopoverDescription, PopoverTitle, PopoverTrigger,
};

const INVALID_ADDRESS: &str = "Enter an address like name@company.com";

/// The characters JavaScript's `\s` matches.
fn is_js_space(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// Whether `value` reads as an e-mail address: no spaces, one `@`, and a
/// dot inside the part after it.
fn is_email(value: &str) -> bool {
    let has_space = value.chars().any(is_js_space);
    if has_space {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    let has_second_at = domain.contains('@');
    if local.is_empty() || has_second_at {
        return false;
    }
    let dots = domain
        .char_indices()
        .filter(|(_, character)| *character == '.');
    let mut inner_dots = dots.map(|(index, _)| index);
    let last_index = domain.len().saturating_sub(1);
    inner_dots.any(|index| index > 0 && index < last_index)
}

fn normalize_address(value: &str) -> String {
    let trimmed = value.trim_matches(is_js_space);
    trimmed.to_lowercase()
}

fn described_by_of(has_error: bool, error_id: &str) -> Option<String> {
    if has_error {
        return Some(error_id.to_string());
    }
    None
}

/// Invites one person to the team by e-mail address: a typo or an address
/// already invited is said under the field instead of being sent.
#[component]
pub fn InvitePopover(
    team_name: &'static str,
    #[prop(into)] taken_emails: Signal<Vec<String>>,
    on_invite: Callback<String>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let input_ref = NodeRef::<html::Input>::new();
    let field_id = StoredValue::new(use_id());
    let error_id = StoredValue::new(use_id());
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let described_by = Signal::derive(move || {
        let is_shown = has_error.get();
        error_id.with_value(|id| described_by_of(is_shown, id))
    });
    let invalid = move || has_error.get().to_string();
    let error_text = move || error.get().unwrap_or_default();
    // The address field takes the focus as the popover opens, as
    // `autoFocus` does, whatever opened it.
    let focus_field = Callback::new(move |_: Option<InteractionType>| {
        let Some(input) = input_ref.get_untracked() else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(input.into())
    });
    let change_open = Callback::new(move |(next_open, _): (bool, OpenChangeReason)| {
        if next_open {
            email.set(String::new());
            error.set(None);
        }
        is_open.set(next_open);
    });
    let change_email = Callback::new(move |text: String| {
        email.set(text);
        error.set(None);
    });
    let invite = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let address = email.with_untracked(|typed| normalize_address(typed));
        if !is_email(&address) {
            error.set(Some(INVALID_ADDRESS.to_string()));
            return;
        }
        let is_taken = taken_emails.with_untracked(|taken| taken.contains(&address));
        if is_taken {
            error.set(Some(format!("{address} is already invited")));
            return;
        }
        on_invite.run(address);
        is_open.set(false);
    };
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger class=trigger_class>
                <UserRoundPlusIcon />
                "Invite"
            </PopoverTrigger>
            <PopoverContent align=Align::End class="w-80" initial_focus=focus_field>
                <form on:submit=invite class="flex flex-col gap-3">
                    <div class="flex flex-col gap-1">
                        <PopoverTitle>{format!("Invite to {team_name}")}</PopoverTitle>
                        <PopoverDescription>
                            "They join as a member once they accept the e-mail"
                        </PopoverDescription>
                    </div>
                    <div class="flex flex-col gap-1.5">
                        <label for=field_id.get_value() class="sr-only">
                            "E-mail address"
                        </label>
                        <Input
                            id=field_id.get_value()
                            node_ref=input_ref
                            attr:r#type="email"
                            attr:placeholder="name@company.com"
                            value=email
                            attr:aria-invalid=invalid
                            aria_describedby=described_by
                            on_value_change=change_email
                        />
                        <Show when=move || has_error.get()>
                            <p id=error_id.get_value() class="text-destructive-ink text-xs">
                                {error_text}
                            </p>
                        </Show>
                    </div>
                    <Button r#type="submit" class="self-end">
                        "Send invitation"
                    </Button>
                </form>
            </PopoverContent>
        </Popover>
    }
}
