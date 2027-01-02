use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ContactIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber, country_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .rounded(theme().radius_2xl)
        .p_1()
}

fn form_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const MOST: usize = 4;

#[derive(Clone, Debug, PartialEq)]
struct Contact {
    name: String,
    phone: PhoneNumber,
}

fn contact_of(name: &str, iso: &'static str, digits: &str) -> Contact {
    Contact {
        name: name.to_string(),
        phone: PhoneNumber::new(iso, digits),
    }
}

fn first_contacts() -> Vec<Contact> {
    vec![
        contact_of("Mireille Tabor", "FR", "555019842"),
        contact_of("Jonas Eklind", "SE", "555012377"),
    ]
}

fn problem_of(contacts: &[Contact], phone: &PhoneNumber) -> Option<String> {
    let known = contacts.iter().find(|contact| contact.phone == *phone);
    if let Some(contact) = known {
        return Some(format!("{} already has this number.", contact.name));
    }
    let is_short = !phone.is_empty() && !phone.is_complete();
    is_short.then(|| "Keep going, a few digits are missing.".to_string())
}

fn room_text_of(count: usize) -> String {
    let left = MOST.saturating_sub(count);
    match left {
        0 => "The list is full. Remove a person to add another.".to_string(),
        1 => "Room for 1 more person.".to_string(),
        _ => format!("Room for {left} more people."),
    }
}

pub struct PhoneInput02 {
    key: Key,
}

component!(PhoneInput02);
ndekoui_gpui::default_new!(PhoneInput02);

#[allow(dead_code)]
impl PhoneInput02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PhoneInput02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let contacts = use_signal(window, cx, first_contacts);
        let name = use_signal(window, cx, String::new);
        let phone = use_signal(window, cx, || PhoneNumber::new("FR", ""));
        let problem = problem_of(&contacts.read(), &phone.read());
        let is_full = contacts.read().len() >= MOST;
        let is_ready = !name.read().trim().is_empty() && phone.read().is_complete();
        let is_blocked = !is_ready || is_full || problem.is_some();
        let room_text = room_text_of(contacts.read().len());
        let is_empty = contacts.read().is_empty();
        let add = {
            let contacts = contacts.clone();
            let is_blocked = is_blocked.clone();
            let name = name.clone();
            let phone = phone.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_blocked {
                    return;
                }
                let contact = Contact {
                    name: name.read().trim().to_string(),
                    phone: phone.cloned(),
                };
                let iso = contact.phone.iso;
                contacts.write().push(contact);
                name.set(String::new());
                phone.set(PhoneNumber::new(iso, ""));
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Emergency contacts")
            .child(control::form(
                add,
                div()
                    .look(form_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Who to call in an emergency"),
                    )
                    .child(
                        Field::new().child(FieldLabel::new().child("Name")).child(
                            Input::new()
                                .disabled(is_full)
                                .value(name())
                                .on_value_change(move |next: String| name.set(next)),
                        ),
                    )
                    .child(
                        PhoneInput::new()
                            .label("Phone number")
                            .value(phone())
                            .error(problem.clone())
                            .disabled(is_full)
                            .on_value_change(move |next: PhoneNumber| phone.set(next)),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .disabled(is_blocked)
                            .child("Add this person"),
                    ),
            ))
            .when(is_empty, |parent| {
                parent.child(
                    EmptyState::new()
                        .title("Nobody to call yet")
                        .description("Add at least one person before the hike.")
                        .icon(ContactIcon::new().into_any_element()),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().px_3().pt_2())
                    .role(Role::List)
                    .children(
                        contacts
                            .cloned()
                            .into_iter()
                            .enumerate()
                            .map(|(index, contact)| {
                                div()
                                    .id(contact.phone.international())
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_12()
                                            .items_center()
                                            .gap_3()
                                            .transition(Moves::OPACITY, 200, Curve::Default)
                                            .starting(|look| look.opacity(0.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .w_3()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child((index + 1).to_string()),
                                    )
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_7().flex_shrink_0())
                                            .seed(contact.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(contact.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .truncate()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(format!(
                                                        "{}, {}",
                                                        contact.phone.international(),
                                                        country_of(contact.phone.iso).name
                                                    )),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(format!("Remove {}", contact.name))
                                            .on_click({
                                                let contacts = contacts.clone();
                                                move |_| {
                                                    contacts.write().remove(index);
                                                }
                                            })
                                            .child(XIcon::new()),
                                    )
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_3()
                            .py_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(room_text),
            )
    }
}
