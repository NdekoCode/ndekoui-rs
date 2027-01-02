use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{KeyIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{ApiKey, Ask, KEY_SCOPES, secret_of, tail_of};
use super::panel::{PanelRow, RowMark, RowPanel};
use super::parts::{TextField, focus_problem};
use super::rules::required_problem_of;

struct KeyForm {
    key: Key,
    console: Console,
    on_close: EventHandler<()>,
}

roots!(KeyForm);

impl KeyForm {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderRoots for KeyForm {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            console, on_close, ..
        } = self;

        let name = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let scope = use_signal(window, cx, || KEY_SCOPES[0].to_string());
        let secret = use_signal(window, cx, || None::<String>);

        let create = {
            let error = error.clone();
            let name = name.clone();
            let scope = scope.clone();
            let secret = secret.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = required_problem_of(&name.peek(), "Name the key");
                let has_problem = problem.is_some();
                error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                let id = console.create_key(name.peek().trim(), &scope.peek());
                secret.set(Some(secret_of(id)));
            }
        };

        if let Some(secret) = secret() {
            return Roots::new()
                .child(
                    DialogHeader::new()
                        .child(DialogTitle::new().child("Copy your key now"))
                        .child(DialogDescription::new().child(
                            "It is shown once. If you lose it, revoke it and create another.",
                        )),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .flex()
                                .items_center()
                                .gap_2()
                                .rounded(theme().radius_lg)
                                .py_1p5()
                                .pr_2()
                                .pl_3(),
                        )
                        .role(Role::Status)
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(secret.clone()),
                        )
                        .child(CopyButton::new().text(secret.clone()).label("Copy the key")),
                )
                .child(
                    Button::new()
                        .look(Look::new().w_full())
                        .size(ButtonSize::Lg)
                        .on_click(move |_| on_close.call(()))
                        .child("I saved the key"),
                );
        }

        Roots::new()
            .child(
                DialogHeader::new()
                    .child(DialogTitle::new().child("Create an API key"))
                    .child(
                        DialogDescription::new().child("Name it after the tool that will use it."),
                    ),
            )
            .child(control::form(
                create,
                html::tag()
                    .look(Look::new().flex().flex_col().gap_4())
                    .data("auth-page", true)
                    .child(
                        TextField::new(name, error)
                            .label("Name")
                            .placeholder("Label printer"),
                    )
                    .child(
                        ChoiceSelect::new(&KEY_SCOPES)
                            .label("What the key can do")
                            .value(scope())
                            .on_change(move |next: String| scope.set(next)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .r#type("submit")
                            .size(ButtonSize::Lg)
                            .child("Create key"),
                    ),
            ))
    }
}

struct KeyRow {
    key: Key,
    console: Console,
    api_key: ApiKey,
}

component!(KeyRow);

impl KeyRow {
    #[track_caller]
    pub fn new(console: Console, api_key: ApiKey) -> Self {
        Self {
            key: Key::here(),
            console,
            api_key,
        }
    }
}

impl RenderOnce for KeyRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            console, api_key, ..
        } = self;

        let id = api_key.id;
        PanelRow::new()
            .lead(
                RowMark::new()
                    .child(KeyIcon::new().look(Look::new().size_4()))
                    .into_any_element(),
            )
            .title(api_key.name.clone())
            .line(format!(
                "{}, {}. {}",
                api_key.scope,
                tail_of(id),
                api_key.created
            ))
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .aria_label(format!("Revoke {}", api_key.name))
                    .on_click(move |_| console.ask_about(Ask::RevokeKey(id)))
                    .child("Revoke"),
            )
    }
}

pub struct KeysPage {
    key: Key,
    console: Console,
}

roots!(KeysPage);

#[allow(dead_code)]
impl KeysPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for KeysPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { console, .. } = self;

        let is_creating = use_signal(window, cx, || false);
        let keys = console.keys.cloned();
        Roots::new()
            .child(
                div().look(Look::new().flex().justify_end()).child(
                    Button::new()
                        .on_click({
                            let is_creating = is_creating.clone();
                            move |_| is_creating.set(true)
                        })
                        .child(PlusIcon::new())
                        .child("Create a key"),
                ),
            )
            .map(|parent| {
                if keys.is_empty() {
                    return parent.child(
                        EmptyState::new()
                            .title("No keys")
                            .description("Create one when a tool needs to read or write your data.")
                            .icon(KeyIcon::new().into_any_element()),
                    );
                }
                parent.child(
                    RowPanel::new().label("API keys").children(
                        keys.into_iter()
                            .map(|api_key| KeyRow::new(console, api_key.clone()).key(api_key.id)),
                    ),
                )
            })
            .child(
                Dialog::new()
                    .open(is_creating())
                    .on_open_change({
                        let is_creating = is_creating.clone();
                        move |next: bool| is_creating.set(next)
                    })
                    .child(
                        DialogContent::new().look(Look::new().max_w_96()).children(
                            KeyForm::new(console)
                                .on_close(move |_| is_creating.set(false))
                                .roots(window, cx),
                        ),
                    ),
            )
    }
}
