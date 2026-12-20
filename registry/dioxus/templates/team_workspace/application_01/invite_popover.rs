//! Invites one person to the team by e-mail address: a typo or an address
//! already invited is said under the field instead of being sent.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::UserRoundPlusIcon;
use ndekoui_dioxus::use_id;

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
    taken_emails: Vec<String>,
    on_invite: EventHandler<String>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let field_id = use_id();
    let error_id = use_id();
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let error_text = error();
    let has_error = error_text.is_some();
    let described_by = described_by_of(has_error, &error_id);
    // The address field takes the focus as the popover opens, as
    // `autoFocus` does, whatever opened it.
    let focus_target = field_id.clone();
    let focus_field = use_callback(move |_: Option<InteractionType>| {
        let target_id = focus_target.clone();
        InitialFocusTarget::Element(target_id)
    });
    let change_open = move |(next_open, _): (bool, OpenChangeReason)| {
        if next_open {
            email.set(String::new());
            error.set(None);
        }
        is_open.set(next_open);
    };
    let change_email = move |text: String| {
        email.set(text);
        error.set(None);
    };
    let invite = move |event: FormEvent| {
        event.prevent_default();
        let address = normalize_address(&email.peek());
        if !is_email(&address) {
            error.set(Some(INVALID_ADDRESS.to_string()));
            return;
        }
        let is_taken = taken_emails.contains(&address);
        if is_taken {
            error.set(Some(format!("{address} is already invited")));
            return;
        }
        on_invite.call(address);
        is_open.set(false);
    };
    rsx! {
        Popover { open: is_open(), on_open_change: change_open,
            PopoverTrigger { class: trigger_class,
                UserRoundPlusIcon {}
                "Invite"
            }
            PopoverContent {
                align: Align::End,
                class: "w-80",
                initial_focus: focus_field,
                form { onsubmit: invite, class: "flex flex-col gap-3",
                    div { class: "flex flex-col gap-1",
                        PopoverTitle { "Invite to {team_name}" }
                        PopoverDescription { "They join as a member once they accept the e-mail" }
                    }
                    div { class: "flex flex-col gap-1.5",
                        label { r#for: field_id.clone(), class: "sr-only", "E-mail address" }
                        Input {
                            id: field_id.clone(),
                            r#type: "email",
                            placeholder: "name@company.com",
                            value: email(),
                            aria_invalid: "{has_error}",
                            aria_describedby: described_by,
                            on_value_change: change_email,
                        }
                        if let Some(text) = error_text {
                            p {
                                id: error_id.clone(),
                                class: "text-destructive-ink text-xs",
                                "{text}"
                            }
                        }
                    }
                    Button { r#type: "submit", class: "self-end", "Send invitation" }
                }
            }
        }
    }
}
