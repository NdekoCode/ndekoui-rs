use gpui::{ClickEvent, Empty, FocusHandle, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{KeyIcon, PlusIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, RowText, enter_look, icon_tile_look, row_look,
};
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

const READ: &str = "read";

const WRITE: &str = "write";

const ENDINGS: [&str; 4] = ["t4wq", "m8zc", "r2hn", "v6kd"];

const SECRET_MIDDLE: &str = "Lk8sPz3VbQn5TyXa";

#[derive(Clone, PartialEq, Eq)]
struct ApiKey {
    id: usize,
    name: String,
    ending: &'static str,
    access: String,
    used: &'static str,
}

#[derive(Clone, PartialEq, Eq)]
struct NewSecret {
    name: String,
    secret: String,
}

fn first_keys() -> Vec<ApiKey> {
    vec![
        ApiKey {
            id: 1,
            name: "Website build".to_string(),
            ending: "9fbe",
            access: READ.to_string(),
            used: "Last used 4 minutes ago",
        },
        ApiKey {
            id: 2,
            name: "Invoice export to the accounting tool".to_string(),
            ending: "k3ud",
            access: WRITE.to_string(),
            used: "Last used on 28 November",
        },
    ]
}

fn access_segments() -> Vec<Segment> {
    vec![
        Segment::new(READ, "Read"),
        Segment::new(WRITE, "Read and write"),
    ]
}

fn access_label_of(access: &str) -> &'static str {
    if access == WRITE {
        return "Read and write";
    }
    "Read"
}

fn key_line_of(key: &ApiKey) -> String {
    format!("hal_••••{}. {}", key.ending, key.used)
}

fn next_id_of(keys: &[ApiKey]) -> usize {
    let highest = keys.iter().map(|key| key.id).max();
    highest.unwrap_or_default() + 1
}

fn new_key(id: usize, name: &str, access: &str) -> ApiKey {
    ApiKey {
        id,
        name: name.to_string(),
        ending: ENDINGS[id % ENDINGS.len()],
        access: access.to_string(),
        used: "Never used",
    }
}

fn secret_of(key: &ApiKey) -> String {
    format!("hal_{SECRET_MIDDLE}{}", key.ending)
}

fn name_problem_of(name: &str, keys: &[ApiKey]) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Name it after what will use it".to_string());
    }
    let is_taken = keys
        .iter()
        .any(|key| key.name.eq_ignore_ascii_case(trimmed));
    if is_taken {
        return Some("Another key already has this name".to_string());
    }
    None
}

struct SecretNote {
    key: Key,
    created: NewSecret,
    on_done: EventHandler<()>,
}

component!(SecretNote);

impl SecretNote {
    #[track_caller]
    pub fn new(created: NewSecret) -> Self {
        Self {
            key: Key::here(),
            created,
            on_done: Callback::new(|_| {}),
        }
    }

    pub fn on_done(mut self, on_done: impl Fn(()) + 'static) -> Self {
        self.on_done = Callback::new(on_done);
        self
    }
}

impl RenderOnce for SecretNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            created, on_done, ..
        } = self;

        div()
            .look(
                cn([
                    Look::new()
                        .bg(theme().success.opacity(0.1))
                        .mx_4()
                        .mb_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .rounded(theme().radius_lg)
                        .p_3()
                        .sm(|look| look.mx_5()),
                    enter_look(),
                ]),
            )
            .role(Role::Status)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(format!("{} is ready", created.name)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "Copy the key now. We keep no readable copy, so it will not be shown again.",
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .h_9()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_md)
                            .pl_3()
                            .pr_1(),
                    )
                    .child(
                        div()
                            .look(
                                cn([
                                    Look::new().font_family(MONO),
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                ]),
                            )
                            .child(created.secret.clone()),
                    )
                    .child(
                        CopyButton::new()
                            .text(created.secret.clone())
                            .label("Copy the key"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().self_start())
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_done.call(()))
                    .child("I saved it"),
            )
    }
}

pub struct AuthKit40 {
    key: Key,
}

component!(AuthKit40);
ndekoui_gpui::default_new!(AuthKit40);

#[allow(dead_code)]
impl AuthKit40 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit40 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let keys = use_signal(window, cx, first_keys);
        let is_creating = use_signal(window, cx, || false);
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let access = use_signal(window, cx, || READ.to_string());
        let created = use_signal(window, cx, || None::<NewSecret>);
        let target = use_signal(window, cx, || None::<ApiKey>);
        let is_asking = use_signal(window, cx, || false);
        let name_field = use_signal(window, cx, || None::<FocusHandle>);
        let has_error = name_error.read().is_some();
        let list = keys();
        let is_empty = list.is_empty();
        use_effect(window, cx, {
            let is_creating = is_creating.clone();
            let name_field = name_field.clone();
            move || {
                if !is_creating() {
                    return;
                }
                let Some(field) = name_field.peek().clone() else {
                    return;
                };
                spawn(async move {
                    control::focus(&field);
                });
            }
        });
        let create = {
            let access = access.clone();
            let created = created.clone();
            let is_creating = is_creating.clone();
            let keys = keys.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = name_problem_of(&name.peek(), &keys.peek());
                let has_problem = problem.is_some();
                name_error.set(problem);
                if has_problem {
                    return;
                }
                let id = next_id_of(&keys.peek());
                let key = new_key(id, name.peek().trim(), &access.peek());
                let secret = secret_of(&key);
                let key_name = key.name.clone();
                created.set(Some(NewSecret {
                    name: key_name,
                    secret,
                }));
                keys.write().insert(0, key);
                name.set(String::new());
                is_creating.set(false);
            }
        };
        let cancel = {
            let is_creating = is_creating.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            move |_: ClickEvent| {
                name.set(String::new());
                name_error.set(None);
                is_creating.set(false);
            }
        };
        let revoke = {
            let created = created.clone();
            let is_asking = is_asking.clone();
            let target = target.clone();
            move |_: ClickEvent| {
                let Some(key) = target.peek().clone() else {
                    return;
                };
                keys.write().retain(|listed| listed.id != key.id);
                is_asking.set(false);
                let is_new = created
                    .peek()
                    .as_ref()
                    .is_some_and(|secret| secret.name == key.name);
                if is_new {
                    created.set(None);
                }
                toast::success(format!("{} revoked", key.name), ToastOptions::new());
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("API keys")
            .line("A key acts in your name. Give each tool its own.")
            .action(
                if !is_creating() {
                    Button::new()
                        .look(enter_look())
                        .on_click({
                            let is_creating = is_creating.clone();
                            move |_| is_creating.set(true)
                        })
                        .child(PlusIcon::new())
                        .child("Create a key")
                        .into_any_element()
                } else {
                    Empty.into_any_element()
                },
            )
            .child(
                Fold::new()
                    .open(is_creating())
                    .child(
                        control::form(
                            create,
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .mx_4()
                                        .mb_4()
                                        .flex()
                                        .flex_col()
                                        .gap_4()
                                        .rounded(theme().radius_lg)
                                        .p_3()
                                        .sm(|look| look.mx_5()),
                                )
                                .child(
                                    Field::new()
                                        .look(Look::new().gap_0())
                                        .invalid(has_error)
                                        .child(
                                            FieldLabel::new()
                                                .look(Look::new().mb_1p5())
                                                .child("What is it for"),
                                        )
                                        .child(
                                            Input::new()
                                                .placeholder("Nightly backup")
                                                .value(name())
                                                .on_mounted(move |event: FocusHandle| {
                                                    name_field.set(Some(event))
                                                })
                                                .on_value_change({
                                                    let name_error = name_error.clone();
                                                    move |value: String| {
                                                        name.set(value);
                                                        name_error.set(None);
                                                    }
                                                }),
                                        )
                                        .child(ErrorPresence::new().error(name_error())),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .justify_between()
                                                .gap_3(),
                                        )
                                        .child(
                                            Segments::new()
                                                .value(access())
                                                .segments(access_segments())
                                                .label("Access")
                                                .on_value_change(move |value: String| access.set(value)),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().gap_1p5())
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Ghost)
                                                        .on_click(cancel)
                                                        .child("Cancel"),
                                                )
                                                .child(Button::new().r#type("submit").child("Create key")),
                                        ),
                                ),
                        ),
                    ),
            )
            .when_some(
                created(),
                |parent, secret| {
                    parent
                        .child(
                            SecretNote::new(secret)
                                .on_done(move |_: ()| created.set(None)),
                        )
                },
            )
            .when(
                is_empty,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .text_color(theme().muted_foreground)
                                        .mx_4()
                                        .mb_4()
                                        .rounded(theme().radius_lg)
                                        .px_4()
                                        .py_8()
                                        .text_center()
                                        .sm(|look| look.mx_5()),
                                )
                                .child(
                                    "No key yet. Nothing outside Halden can act in your name.",
                                ),
                        )
                },
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look
                                    .not_last(|look| {
                                        look.border_b(theme().hairline).border_color(theme().border)
                                    })
                            })
                            .flex()
                            .flex_col()
                            .pb_1(),
                    )
                    .role(Role::List)
                    .children(
                        list
                            .into_iter()
                            .map(|key| {
                                div()
                                    .id(key.id)
                                    .look(cn([row_look(), enter_look()]))
                                    .child(div().look(icon_tile_look()).child(KeyIcon::new()))
                                    .child(
                                        RowText::new()
                                            .title(key.name.clone())
                                            .line(key_line_of(&key)),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(Look::new().hidden().sm(|look| look.flex()))
                                            .variant(BadgeVariant::Secondary)
                                            .child(access_label_of(&key.access)),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(format!("Revoke {}", key.name))
                                            .on_click({
                                                let is_asking = is_asking.clone();
                                                let target = target.clone();
                                                move |_| {
                                                    target.set(Some(key.clone()));
                                                    is_asking.set(true);
                                                }
                                            })
                                            .child(Trash2Icon::new().look(Look::new().size_4())),
                                    )
                            }),
                    ),
            )
            .child(
                AlertDialog::new()
                    .open(is_asking())
                    .on_open_change(move |is_open: bool| is_asking.set(is_open))
                    .child(
                        AlertDialogContent::new()
                            .when_some(
                                target(),
                                |parent, key| {
                                    parent
                                        .child(
                                            AlertDialogHeader::new()
                                                .child(
                                                    AlertDialogTitle::new()
                                                        .child(format!("Revoke {}", key.name)),
                                                )
                                                .child(
                                                    AlertDialogDescription::new()
                                                        .child(
                                                            "Whatever uses it is refused from now on. A revoked key cannot be restored.",
                                                        ),
                                                ),
                                        )
                                        .child(
                                            AlertDialogFooter::new()
                                                .child(AlertDialogCancel::new().child("Keep the key"))
                                                .child(
                                                    AlertDialogAction::new()
                                                        .variant(ButtonVariant::Destructive)
                                                        .on_click(revoke)
                                                        .child("Revoke key"),
                                                ),
                                        )
                                },
                            ),
                    ),
            )
    }
}
