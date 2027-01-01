use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{EllipsisIcon, PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::auth_kit::parts::account_kit::{
    RowText, email_problem_of, enter_look, row_look,
};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuTrigger,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .text_size(px(13.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn section_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_4()
        .px_4()
        .py_5()
        .sm(|look| look.px_5())
}

const FIRST_NAME: &str = "Ines Valcourt";

const FIRST_TITLE: &str = "Product designer";

#[derive(Clone, PartialEq)]
struct Address {
    email: String,
    is_primary: bool,
    is_verified: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Account {
    brand: BrandSlug,
    name: &'static str,
    handle: &'static str,
}

const ACCOUNTS: [Account; 3] = [
    Account {
        brand: BrandSlug::Google,
        name: "Google",
        handle: "ines@fernhollow.example",
    },
    Account {
        brand: BrandSlug::GitHub,
        name: "GitHub",
        handle: "ines-valcourt",
    },
    Account {
        brand: BrandSlug::Figma,
        name: "Figma",
        handle: "Ines Valcourt",
    },
];

fn first_addresses() -> Vec<Address> {
    vec![
        Address {
            email: "ines@fernhollow.example".to_string(),
            is_primary: true,
            is_verified: true,
        },
        Address {
            email: "ines.valcourt@postbox.example".to_string(),
            is_primary: false,
            is_verified: true,
        },
        Address {
            email: "hello@inesdraws.example".to_string(),
            is_primary: false,
            is_verified: false,
        },
    ]
}

fn address_line_of(address: &Address) -> &'static str {
    if address.is_primary {
        return "Sign in and every notification";
    }
    if address.is_verified {
        return "Sign in only";
    }
    "Open the link we sent to use it"
}

fn new_email_problem_of(email: &str, addresses: &[Address]) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let wanted = email.trim().to_lowercase();
    let is_listed = addresses.iter().any(|address| address.email == wanted);
    if is_listed {
        return Some("This email is already on your account".to_string());
    }
    None
}

fn with_primary(addresses: &[Address], email: &str) -> Vec<Address> {
    let mut next = addresses.to_vec();
    for address in &mut next {
        address.is_primary = address.email == email;
    }
    next
}

fn account_line_of(account: Account, is_connected: bool) -> &'static str {
    if is_connected {
        return account.handle;
    }
    "Not connected"
}

fn connect_action_of(is_connected: bool) -> &'static str {
    if is_connected {
        return "Disconnect";
    }
    "Connect"
}

struct ProfileSection {
    key: Key,
    shown_name: Signal<String>,
}

component!(ProfileSection);

impl ProfileSection {
    #[track_caller]
    pub fn new(shown_name: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            shown_name,
        }
    }
}

impl RenderOnce for ProfileSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { shown_name, .. } = self;

        let saved = use_signal(window, cx, || {
            (FIRST_NAME.to_string(), FIRST_TITLE.to_string())
        });
        let name = use_signal(window, cx, || FIRST_NAME.to_string());
        let title = use_signal(window, cx, || FIRST_TITLE.to_string());
        let has_changes = saved() != (name(), title());
        let is_nameless = name.read().trim().is_empty();
        let save = {
            let name = name.clone();
            let saved = saved.clone();
            let title = title.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_blocked = name.peek().trim().is_empty();
                if is_blocked {
                    return;
                }
                let next = (name.peek().clone(), title.peek().clone());
                shown_name.set(next.0.clone());
                saved.set(next);
                toast::success("Profile saved", ToastOptions::new());
            }
        };
        let discard = {
            let name = name.clone();
            let title = title.clone();
            move |_: ClickEvent| {
                let (first_name, first_title) = saved.peek().clone();
                name.set(first_name);
                title.set(first_title);
            }
        };
        control::form(
            save,
            div()
                .look(section_look())
                .child(
                    div()
                        .look(Look::new().grid().gap_4().sm(|look| look.grid_cols(2)))
                        .child(
                            Field::new()
                                .look(Look::new().gap_1p5())
                                .invalid(is_nameless)
                                .child(FieldLabel::new().child("Full name"))
                                .child(
                                    Input::new()
                                        .value(name())
                                        .on_value_change(move |value: String| name.set(value)),
                                ),
                        )
                        .child(
                            Field::new()
                                .look(Look::new().gap_1p5())
                                .child(FieldLabel::new().child("Job title"))
                                .child(
                                    Input::new()
                                        .value(title())
                                        .on_value_change(move |value: String| title.set(value)),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().justify_between().gap_3())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .map(|parent| {
                                    if is_nameless {
                                        return parent.child(
                                            div()
                                                .look(
                                                    Look::new().text_color(theme().destructive_ink),
                                                )
                                                .child("Your name cannot be empty"),
                                        );
                                    }
                                    parent.child("Everyone in your organisations sees this")
                                }),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_shrink_0().gap_1p5())
                                .when(has_changes, |parent| {
                                    parent.child(
                                        Button::new()
                                            .look(enter_look())
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(discard)
                                            .child("Discard"),
                                    )
                                })
                                .child(
                                    Button::new()
                                        .r#type("submit")
                                        .disabled(!has_changes || is_nameless)
                                        .child("Save"),
                                ),
                        ),
                ),
        )
    }
}

struct AddressRow {
    key: Key,
    address: Address,
    on_verify: EventHandler<()>,
    on_primary: EventHandler<()>,
    on_remove: EventHandler<()>,
}

component!(AddressRow);

impl AddressRow {
    #[track_caller]
    pub fn new(address: Address) -> Self {
        Self {
            key: Key::here(),
            address,
            on_verify: Callback::new(|_| {}),
            on_primary: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_verify(mut self, on_verify: impl Fn(()) + 'static) -> Self {
        self.on_verify = Callback::new(on_verify);
        self
    }

    pub fn on_primary(mut self, on_primary: impl Fn(()) + 'static) -> Self {
        self.on_primary = Callback::new(on_primary);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AddressRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            address,
            on_verify,
            on_primary,
            on_remove,
            ..
        } = self;

        let is_primary = address.is_primary;
        let is_verified = address.is_verified;
        let email = &address.email;
        div()
            .look(cn([row_look(), enter_look()]))
            .child(
                RowText::new()
                    .title(email.clone().to_string())
                    .line(address_line_of(&address)),
            )
            .when(is_primary, |parent| {
                parent.child(Badge::new().variant(BadgeVariant::Default).child("Primary"))
            })
            .when(!is_verified, |parent| {
                parent.child(
                    Badge::new()
                        .variant(BadgeVariant::Warning)
                        .child("Unverified"),
                )
            })
            .child(
                DropdownMenu::new()
                    .disabled(is_primary)
                    .child(
                        DropdownMenuTrigger::new()
                            .look(button_variants(ButtonVariant::Ghost, ButtonSize::IconSm))
                            .disabled(is_primary)
                            .aria_label(format!("Actions for {email}"))
                            .child(EllipsisIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w_48())
                            .align(Align::End)
                            .map(|parent| {
                                if is_verified {
                                    return parent.child(
                                        DropdownMenuItem::new()
                                            .on_click(move |_| on_primary.call(()))
                                            .child("Make primary"),
                                    );
                                }
                                parent.child(
                                    DropdownMenuItem::new()
                                        .on_click(move |_| on_verify.call(()))
                                        .child("I opened the link"),
                                )
                            })
                            .child(
                                DropdownMenuItem::new()
                                    .variant(DropdownMenuItemVariant::Destructive)
                                    .on_click(move |_| on_remove.call(()))
                                    .child("Remove"),
                            ),
                    ),
            )
    }
}

struct EmailSection {
    key: Key,
}

roots!(EmailSection);

impl EmailSection {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for EmailSection {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let addresses = use_signal(window, cx, first_addresses);
        let is_adding = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let has_error = error.read().is_some();
        let add = {
            let addresses = addresses.clone();
            let draft = draft.clone();
            let error = error.clone();
            let is_adding = is_adding.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = new_email_problem_of(&draft.peek(), &addresses.peek());
                let has_problem = problem.is_some();
                error.set(problem);
                if has_problem {
                    return;
                }
                let email = draft.peek().trim().to_lowercase();
                addresses.write().push(Address {
                    email,
                    is_primary: false,
                    is_verified: false,
                });
                draft.set(String::new());
                is_adding.set(false);
                toast::success("Check that inbox for a link", ToastOptions::new());
            }
        };
        let toggle = {
            let draft = draft.clone();
            let error = error.clone();
            let is_adding = is_adding.clone();
            move |_: ClickEvent| {
                draft.set(String::new());
                error.set(None);
                is_adding.toggle();
            }
        };
        let verify = {
            let addresses = addresses.clone();
            move |email: &str| {
                for address in addresses.write().iter_mut() {
                    if address.email == email {
                        address.is_verified = true;
                    }
                }
            }
        };
        let make_primary = {
            let addresses = addresses.clone();
            move |email: &str| {
                let next = with_primary(&addresses.peek(), email);
                addresses.set(next);
            }
        };
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(theme().hairline).border_color(theme().border)
                                })
                            })
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .children(addresses().into_iter().map(|address| {
                        AddressRow::new(address.clone())
                            .key(address.email.clone())
                            .on_verify({
                                let email = address.email.clone();
                                {
                                    let verify = verify.clone();
                                    move |_: ()| verify(&email)
                                }
                            })
                            .on_primary({
                                let email = address.email.clone();
                                {
                                    let make_primary = make_primary.clone();
                                    move |_: ()| make_primary(&email)
                                }
                            })
                            .on_remove({
                                let email = address.email.clone();
                                {
                                    let addresses = addresses.clone();
                                    move |_: ()| {
                                        addresses.write().retain(|listed| listed.email != email)
                                    }
                                }
                            })
                    })),
            )
            .child(
                Fold::new().open(is_adding()).child(control::form(
                    add,
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_start()
                                .gap_2()
                                .px_4()
                                .pt_3()
                                .sm(|look| look.px_5()),
                        )
                        .child(
                            Field::new()
                                .look(Look::new().min_w_0().flex_1().gap_0())
                                .invalid(has_error)
                                .child(
                                    Input::new()
                                        .r#type("email")
                                        .aria_label("New email")
                                        .placeholder("name@company.com")
                                        .value(draft())
                                        .on_value_change({
                                            let error = error.clone();
                                            move |value: String| {
                                                draft.set(value);
                                                error.set(None);
                                            }
                                        }),
                                )
                                .child(ErrorPresence::new().error(error())),
                        )
                        .child(Button::new().r#type("submit").child("Add email")),
                )),
            )
            .child(
                div()
                    .look(Look::new().px_3().py_3().sm(|look| look.px_4()))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .aria_expanded(is_adding())
                            .on_click(toggle)
                            .map(|parent| {
                                if is_adding() {
                                    return parent.child(XIcon::new()).child("Cancel");
                                }
                                parent.child(PlusIcon::new()).child("Add an email")
                            }),
                    ),
            )
    }
}

struct AccountSection {
    key: Key,
}

roots!(AccountSection);

impl AccountSection {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for AccountSection {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let connected = use_signal(window, cx, || [true, true, false]);
        let states = connected();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(theme().hairline).border_color(theme().border)
                                })
                            })
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .children(ACCOUNTS.into_iter().enumerate().map(|(index, account)| {
                        div()
                            .id(account.name)
                            .look(row_look())
                            .child(BrandTile::new().brand(account.brand))
                            .child(
                                RowText::new()
                                    .title(account.name)
                                    .line(account_line_of(account, states[index])),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().rounded(theme().radius_md))
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .aria_label(format!(
                                        "{} {}",
                                        connect_action_of(states[index]),
                                        account.name
                                    ))
                                    .on_click({
                                        let connected = connected.clone();
                                        let index = index.clone();
                                        let states = states.clone();
                                        move |_| connected.write()[index] = !states[index]
                                    })
                                    .child(connect_action_of(states[index])),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_4()
                            .py_3()
                            .text_xs()
                            .line_height(rems(1.0))
                            .sm(|look| look.px_5()),
                    )
                    .child("A connected account lets you sign in without typing your email."),
            )
    }
}

pub struct AuthKit31 {
    key: Key,
}

component!(AuthKit31);
ndekoui_gpui::default_new!(AuthKit31);

#[allow(dead_code)]
impl AuthKit31 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit31 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown_name = use_signal(window, cx, || FIRST_NAME.to_string());
        div()
            .look(panel_look())
            .role(Role::Region)
            .aria_label("Your account")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_3()
                            .px_4()
                            .pt_4()
                            .pb_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(Avatar::new().look(Look::new().size_11()).seed(FIRST_NAME))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(shown_name.to_string()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Member since March"),
                            ),
                    ),
            )
            .child(
                Tabs::new()
                    .default_value("profile")
                    .child(
                        TabsList::new()
                            .look(Look::new().px_2().sm(|look| look.px_3()))
                            .variant(TabsListVariant::Underline)
                            .child(TabsTab::new().value("profile").child("Profile"))
                            .child(TabsTab::new().value("emails").child("Emails"))
                            .child(TabsTab::new().value("accounts").child("Accounts")),
                    )
                    .child(
                        TabsPanel::new()
                            .value("profile")
                            .keep_mounted(true)
                            .child(ProfileSection::new(shown_name)),
                    )
                    .child(
                        TabsPanel::new()
                            .value("emails")
                            .keep_mounted(true)
                            .children(EmailSection::new().roots(window, cx)),
                    )
                    .child(
                        TabsPanel::new()
                            .value("accounts")
                            .keep_mounted(true)
                            .children(AccountSection::new().roots(window, cx)),
                    ),
            )
    }
}
