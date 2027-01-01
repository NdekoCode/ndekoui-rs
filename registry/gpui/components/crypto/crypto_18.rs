use gpui::{Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ContactIcon, PlusIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::crypto::parts::confirm::Confirm;
use crate::components::crypto::parts::contacts::{Contact, address_problem_of, contacts};
use crate::components::crypto::parts::panel::{EmptyNote, Panel};
use crate::components::crypto::parts::wallet::{NETWORKS, Network, network_of};
use crate::components::lib::words::count_of;
use crate::components::ui::address_text::AddressText;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const SAMPLE_ADDRESS: &str = "vld1u0wqpr63tqjxf7ua9zfbg7cct3rk4b5cw4h6p2";

#[derive(Clone, Debug, PartialEq)]
struct Problem {
    name: Option<String>,
    address: Option<String>,
}

fn network_for(address: &str) -> Option<&'static Network> {
    NETWORKS
        .iter()
        .find(|network| address.starts_with(network.prefix))
}

fn name_problem_of(name: &str, book: &[Contact]) -> Option<String> {
    let wanted = name.trim();
    if wanted.is_empty() {
        return Some("Give this contact a name".to_string());
    }
    let is_taken = book
        .iter()
        .any(|contact| contact.name.eq_ignore_ascii_case(wanted));
    is_taken.then(|| "This name is already in the book".to_string())
}

fn entry_problem_of(address: &str, book: &[Contact]) -> Option<String> {
    let wanted = address.trim();
    if wanted.is_empty() {
        return Some("Paste an address".to_string());
    }
    let Some(network) = network_for(wanted) else {
        return Some("No known network uses this kind of address".to_string());
    };
    let known = book.iter().find(|contact| contact.address == wanted);
    if let Some(contact) = known {
        return Some(format!("Already saved as {}", contact.name));
    }
    address_problem_of(wanted, network)
}

fn problem_of(name: &str, address: &str, book: &[Contact]) -> Problem {
    Problem {
        name: name_problem_of(name, book),
        address: entry_problem_of(address, book),
    }
}

fn contact_of(name: &str, address: &str) -> Contact {
    let address = address.trim();
    let network = network_for(address).unwrap_or(&NETWORKS[0]);
    Contact {
        name: name.trim().to_string(),
        address: address.to_string(),
        network: network.id,
    }
}

fn found_contacts(book: &[Contact], search: &str) -> Vec<Contact> {
    let wanted = search.trim().to_lowercase();
    book.iter()
        .filter(|contact| contact.name.to_lowercase().contains(&wanted))
        .cloned()
        .collect()
}

fn remove_words_of(name: &str) -> String {
    format!("{name} leaves the book. You will need the full address to add it again.")
}

struct ContactRow {
    key: Key,
    contact: Contact,
    on_remove: EventHandler<String>,
}

component!(ContactRow);

impl ContactRow {
    #[track_caller]
    pub fn new(contact: Contact) -> Self {
        Self {
            key: Key::here(),
            contact,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ContactRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            contact, on_remove, ..
        } = self;

        let name = contact.name.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_1p5()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(Avatar::new().seed(contact.name.clone()))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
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
                        AddressText::new()
                            .look(Look::new().text_color(theme().muted_foreground).ml_neg_1())
                            .value(contact.address.clone()),
                    ),
            )
            .child(
                TokenMark::new()
                    .seed(contact.network)
                    .size(TokenMarkSize::Xs)
                    .title(network_of(contact.network).name),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove {}", contact.name))
                    .on_click(move |_| on_remove.call(name.clone()))
                    .child(Trash2Icon::new().look(Look::new().size_3p5())),
            )
    }
}

pub struct Crypto18 {
    key: Key,
}

component!(Crypto18);
ndekoui_gpui::default_new!(Crypto18);

#[allow(dead_code)]
impl Crypto18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let book = use_signal(window, cx, contacts);
        let search = use_signal(window, cx, String::new);
        let is_adding = use_signal(window, cx, || false);
        let name = use_signal(window, cx, String::new);
        let address = use_signal(window, cx, String::new);
        let has_tried = use_signal(window, cx, || false);
        let is_leaving = use_signal(window, cx, || false);
        let leaving = use_signal(window, cx, String::new);
        let found = found_contacts(&book(), &search());
        let has_none = found.is_empty();
        let problem = problem_of(&name(), &address(), &book());
        let name_error = problem.name.clone().filter(|_| has_tried());
        let address_error = problem.address.clone().filter(|_| has_tried());

        let close_form = {
            let address = address.clone();
            let has_tried = has_tried.clone();
            let is_adding = is_adding.clone();
            let name = name.clone();
            move || {
                name.set(String::new());
                address.set(String::new());
                has_tried.set(false);
                is_adding.set(false);
            }
        };
        let save = {
            let address = address.clone();
            let book = book.clone();
            let close_form = close_form.clone();
            let name = name.clone();
            let search = search.clone();
            move |_: FormEvent| {
                prevent_default();
                has_tried.set(true);
                let problem = problem_of(&name(), &address(), &book());
                let is_refused = problem.name.is_some() || problem.address.is_some();
                if is_refused {
                    return;
                }
                let contact = contact_of(&name(), &address());
                book.write().insert(0, contact);
                search.set(String::new());
                close_form();
                toast::success("Contact saved", ToastOptions::new());
            }
        };
        let remove = {
            let book = book.clone();
            let leaving = leaving.clone();
            move |_| {
                let name = leaving();
                book.write().retain(|contact| contact.name != name);
            }
        };

        Panel::new()
            .title("Address book")
            .hint(count_of(book().len(), "contact", None))
            .action(if !is_adding() {
                Button::new()
                    .look(Look::new().rounded(theme().radius_md))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let is_adding = is_adding.clone();
                        move |_| is_adding.set(true)
                    })
                    .child(PlusIcon::new().look(Look::new().size_3p5()))
                    .child("Add")
                    .into_any_element()
            } else {
                Empty.into_any_element()
            })
            .map(|parent| {
                if is_adding() {
                    return parent.child(control::form(
                        save,
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .rounded(theme().radius_lg)
                                    .p_3(),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(name_error.is_some())
                                    .child(
                                        FieldLabel::new().look(Look::new().mb_1p5()).child("Name"),
                                    )
                                    .child(
                                        Input::new()
                                            .value(name())
                                            .on_value_change(move |next: String| name.set(next)),
                                    )
                                    .child(ErrorPresence::new().error(name_error)),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(address_error.is_some())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mb_1p5()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_2(),
                                            )
                                            .child(FieldLabel::new().child("Address"))
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground),
                                                    )
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_click({
                                                        let address = address.clone();
                                                        move |_| {
                                                            address.set(SAMPLE_ADDRESS.to_string())
                                                        }
                                                    })
                                                    .child("Use an example"),
                                            ),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().font_family(MONO))
                                            .value(address())
                                            .on_value_change(move |next: String| address.set(next)),
                                    )
                                    .child(ErrorPresence::new().error(address_error)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().justify_end().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_| close_form())
                                            .child("Cancel"),
                                    )
                                    .child(Button::new().r#type("submit").child("Save contact")),
                            ),
                    ));
                }
                parent.child(
                    Input::new()
                        .r#type("search")
                        .aria_label("Search a contact")
                        .placeholder("Search a contact")
                        .value(search())
                        .on_value_change(move |next: String| search.set(next)),
                )
            })
            .map(|parent| {
                if has_none {
                    return parent.child(
                        EmptyNote::new()
                            .icon(ContactIcon::new().into_any_element())
                            .title("Nobody here")
                            .hint("No contact has this name. Add one with its address."),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .children(found.into_iter().map(|contact| {
                            ContactRow::new(contact.clone())
                                .key(contact.address.clone())
                                .on_remove({
                                    let is_leaving = is_leaving.clone();
                                    let leaving = leaving.clone();
                                    move |name: String| {
                                        leaving.set(name);
                                        is_leaving.set(true);
                                    }
                                })
                        })),
                )
            })
            .child(
                Confirm::new()
                    .is_open(is_leaving())
                    .title("Remove this contact?")
                    .text(remove_words_of(&leaving()))
                    .action("Remove")
                    .on_close(move |_| is_leaving.set(false))
                    .on_confirm(remove),
            )
    }
}
