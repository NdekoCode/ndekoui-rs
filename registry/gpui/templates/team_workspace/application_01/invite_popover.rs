use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::UserRoundPlusIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Align, InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverContent,
    PopoverDescription, PopoverTitle, PopoverTrigger,
};

const INVALID_ADDRESS: &str = "Enter an address like name@company.com";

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

pub struct InvitePopover {
    key: Key,
    team_name: &'static str,
    taken_emails: Vec<String>,
    on_invite: EventHandler<String>,
}

component!(InvitePopover);

#[allow(dead_code)]
impl InvitePopover {
    #[track_caller]
    pub fn new(taken_emails: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            team_name: "",
            taken_emails,
            on_invite: Callback::new(|_| {}),
        }
    }

    pub fn team_name(mut self, team_name: &'static str) -> Self {
        self.team_name = team_name;
        self
    }

    pub fn on_invite(mut self, on_invite: impl Fn(String) + 'static) -> Self {
        self.on_invite = Callback::new(on_invite);
        self
    }
}

impl RenderOnce for InvitePopover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            team_name,
            taken_emails,
            on_invite,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let email = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let field_id = use_id(window, cx);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let error_text = error();
        let has_error = error_text.is_some();
        let focus_target = field_id.clone();
        let focus_field = use_callback(window, cx, move |_: Option<InteractionType>| {
            let target_id = focus_target.clone();
            InitialFocusTarget::Element(target_id)
        });
        let change_open = {
            let email = email.clone();
            let error = error.clone();
            let is_open = is_open.clone();
            move |(next_open, _): (bool, OpenChangeReason)| {
                if next_open {
                    email.set(String::new());
                    error.set(None);
                }
                is_open.set(next_open);
            }
        };
        let change_email = {
            let email = email.clone();
            let error = error.clone();
            move |text: String| {
                email.set(text);
                error.set(None);
            }
        };
        let invite = {
            let email = email.clone();
            let is_open = is_open.clone();
            move |_: FormEvent| {
                prevent_default();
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
            }
        };
        Popover::new()
            .open(is_open())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .child(UserRoundPlusIcon::new())
                    .child("Invite"),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_80())
                    .align(Align::End)
                    .initial_focus(Callback::new(move |event| focus_field.call(event)))
                    .child(control::form(
                        invite,
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1())
                                    .child(
                                        PopoverTitle::new().child(format!("Invite to {team_name}")),
                                    )
                                    .child(PopoverDescription::new().child(
                                        "They join as a member once they accept the e-mail",
                                    )),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        html::label()
                                            .look(Look::new().sr_only())
                                            .r#for(field_id.clone())
                                            .child("E-mail address"),
                                    )
                                    .child(
                                        Input::new()
                                            .id(field_id.clone())
                                            .r#type("email")
                                            .placeholder("name@company.com")
                                            .value(email())
                                            .aria_invalid(has_error)
                                            .on_value_change(change_email),
                                    )
                                    .when_some(error_text, |parent, text| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().destructive_ink)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(text),
                                        )
                                    }),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().self_end())
                                    .r#type("submit")
                                    .child("Send invitation"),
                            ),
                    )),
            )
    }
}
