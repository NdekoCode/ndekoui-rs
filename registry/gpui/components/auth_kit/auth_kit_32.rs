use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    FingerprintIcon, Icon, KeyIcon, LoaderCircleIcon, PencilIcon, PlusIcon, SmartphoneIcon,
    Trash2Icon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, html, toast};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, RowText, enter_look, glyph, icon_tile_look, panel_foot_look, row_look,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

const WAIT_MS: u64 = 1800;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Device {
    Phone,
    Computer,
    SecurityKey,
}

#[derive(Clone, PartialEq, Eq)]
struct Passkey {
    id: u32,
    name: String,
    device: Device,
    line: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Reading,
    Renaming(u32),
    Removing(u32),
}

fn icon_of(device: Device) -> Icon {
    match device {
        Device::Phone => SmartphoneIcon,
        Device::Computer => FingerprintIcon,
        Device::SecurityKey => KeyIcon,
    }
}

fn first_passkeys() -> Vec<Passkey> {
    vec![
        Passkey {
            id: 1,
            name: "Work laptop".to_string(),
            device: Device::Computer,
            line: "Added in March, last used today",
        },
        Passkey {
            id: 2,
            name: "Phone".to_string(),
            device: Device::Phone,
            line: "Added in March, last used on 19 December",
        },
        Passkey {
            id: 3,
            name: "Spare key in the drawer".to_string(),
            device: Device::SecurityKey,
            line: "Added in June, never used",
        },
    ]
}

fn new_passkey(id: u32) -> Passkey {
    Passkey {
        id,
        name: format!("Passkey {id}"),
        device: Device::Computer,
        line: "Added just now, never used",
    }
}

fn next_id_of(passkeys: &[Passkey]) -> u32 {
    let highest = passkeys.iter().map(|passkey| passkey.id).max();
    highest.unwrap_or_default() + 1
}

fn removal_line_of(count: usize) -> &'static str {
    if count == 1 {
        return "This is your last one. You will sign in with your password.";
    }
    "That device will no longer sign you in."
}

fn add_label_of(is_waiting: bool) -> &'static str {
    if is_waiting {
        return "Waiting for your device";
    }
    "Add a passkey"
}

fn rename_in(passkeys: &mut [Passkey], id: u32, name: &str) {
    for passkey in passkeys.iter_mut() {
        if passkey.id == id {
            passkey.name = name.to_string();
        }
    }
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

struct RenameForm {
    key: Key,
    name: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(RenameForm);

impl RenameForm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            on_save: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(String) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for RenameForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            name,
            on_save,
            on_cancel,
            ..
        } = self;

        let label = format!("New name for {name}");
        let draft = use_signal(window, cx, || name);
        let is_blank = draft.read().trim().is_empty();
        let submit = {
            let draft = draft.clone();
            move |_: FormEvent| {
                prevent_default();
                let next = draft.peek().trim().to_string();
                if !next.is_empty() {
                    on_save.call(next);
                }
            }
        };
        let cancel_on_escape = {
            let on_cancel = on_cancel.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    on_cancel.call(());
                }
            }
        };
        control::form(
            submit,
            div()
                .look(cn([
                    Look::new()
                        .flex()
                        .min_w_0()
                        .flex_1()
                        .items_center()
                        .gap_1p5(),
                    enter_look(),
                ]))
                .child(
                    Input::new()
                        .aria_label(label)
                        .value(draft())
                        .on_value_change(move |value: String| draft.set(value))
                        .on_key_down(cancel_on_escape)
                        .on_mounted(focus_mounted),
                )
                .child(
                    Button::new()
                        .r#type("submit")
                        .disabled(is_blank)
                        .child("Save"),
                )
                .child(
                    Button::new()
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .on_click(move |_| on_cancel.call(()))
                        .child("Cancel"),
                ),
        )
    }
}

pub struct AuthKit32 {
    key: Key,
}

component!(AuthKit32);
ndekoui_gpui::default_new!(AuthKit32);

#[allow(dead_code)]
impl AuthKit32 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit32 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let passkeys = use_signal(window, cx, first_passkeys);
        let mode = use_signal(window, cx, || Mode::Reading);
        let is_waiting = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let list = passkeys();
        let count = list.len();
        let current = mode();
        let add = {
            let is_waiting = is_waiting.clone();
            let mode = mode.clone();
            let passkeys = passkeys.clone();
            let timeouts = timeouts.clone();
            move |_: ClickEvent| {
                is_waiting.set(true);
                let finish = {
                    let is_waiting = is_waiting.clone();
                    let mode = mode.clone();
                    let passkeys = passkeys.clone();
                    move || {
                        let id = next_id_of(&passkeys.peek());
                        passkeys.write().push(new_passkey(id));
                        is_waiting.set(false);
                        mode.set(Mode::Renaming(id));
                    }
                };
                timeouts.schedule(finish, WAIT_MS);
            }
        };
        let cancel = {
            let is_waiting = is_waiting.clone();
            move |_: ClickEvent| {
                timeouts.clear_all();
                is_waiting.set(false);
            }
        };
        let remove = {
            let mode = mode.clone();
            let passkeys = passkeys.clone();
            move |id: u32| {
                passkeys.write().retain(|passkey| passkey.id != id);
                mode.set(Mode::Reading);
                toast::success("Passkey removed", ToastOptions::new());
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Passkeys")
            .line("Sign in with your face, your finger or a key")
            .when(
                count == 0,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .mx_4()
                                        .mb_4()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_2()
                                        .rounded(theme().radius_lg)
                                        .px_4()
                                        .py_8()
                                        .text_center()
                                        .sm(|look| look.mx_5()),
                                )
                                .child(
                                    FingerprintIcon::new()
                                        .look(
                                            Look::new().text_color(theme().muted_foreground).size_5(),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new().text_color(theme().muted_foreground).max_w_64(),
                                        )
                                        .child(
                                            "No passkey yet. Until you add one, you sign in with your password.",
                                        ),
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
                            .flex_col(),
                    )
                    .role(Role::List)
                    .children(
                        list
                            .into_iter()
                            .map(|passkey| {
                                div()
                                    .id(passkey.id.to_string())
                                    .look(
                                        cn([
                                            row_look(),
                                            Look::new().flex_wrap().sm(|look| look.flex_nowrap()),
                                            enter_look(),
                                        ]),
                                    )
                                    .child(
                                        div()
                                            .look(icon_tile_look())
                                            .child(glyph(icon_of(passkey.device), Look::new().size_4())),
                                    )
                                    .map(|parent| {
                                        if current == Mode::Renaming(passkey.id) {
                                            return parent
                                                .child(
                                                    RenameForm::new()
                                                        .name(passkey.name.clone())
                                                        .on_save({
                                                            let mode = mode.clone();
                                                            let passkeys = passkeys.clone();
                                                            move |name: String| {
                                                                rename_in(&mut passkeys.write(), passkey.id, &name);
                                                                mode.set(Mode::Reading);
                                                            }
                                                        })
                                                        .on_cancel({
                                                            let mode = mode.clone();
                                                            move |_: ()| mode.set(Mode::Reading)
                                                        }),
                                                );
                                        }
                                        if current == Mode::Removing(passkey.id) {
                                            return parent
                                                .child(
                                                    RowText::new()
                                                        .title(format!("Remove {}", passkey.name))
                                                        .line(removal_line_of(count)),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().gap_1p5())
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Ghost)
                                                                .on_click({
                                                                    let mode = mode.clone();
                                                                    move |_| mode.set(Mode::Reading)
                                                                })
                                                                .child("Keep"),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Destructive)
                                                                .on_click({
                                                                    let remove = remove.clone();
                                                                    move |_| remove(passkey.id)
                                                                })
                                                                .child("Remove"),
                                                        ),
                                                );
                                        }
                                        parent
                                            .child(
                                                RowText::new()
                                                    .title(passkey.name.clone())
                                                    .line(passkey.line),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().text_color(theme().muted_foreground).flex(),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::IconSm)
                                                            .aria_label(format!("Rename {}", passkey.name))
                                                            .on_click({
                                                                let mode = mode.clone();
                                                                let passkey = passkey.clone();
                                                                move |_| mode.set(Mode::Renaming(passkey.id))
                                                            })
                                                            .child(PencilIcon::new().look(Look::new().size_4())),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::IconSm)
                                                            .aria_label(format!("Remove {}", passkey.name))
                                                            .on_click({
                                                                let mode = mode.clone();
                                                                move |_| mode.set(Mode::Removing(passkey.id))
                                                            })
                                                            .child(Trash2Icon::new().look(Look::new().size_4())),
                                                    ),
                                            )
                                    })
                            }),
                    ),
            )
            .child(
                div()
                    .look(panel_foot_look())
                    .child(
                        div()
                            .map(|parent| {
                                if is_waiting() {
                                    return parent.child("Follow the prompt of your browser");
                                }
                                parent.child(count_of(count, "passkey", None))
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_1p5())
                            .when(
                                is_waiting(),
                                |parent| {
                                    parent
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(cancel)
                                                .child("Cancel"),
                                        )
                                },
                            )
                            .child(
                                Button::new()
                                    .disabled(is_waiting())
                                    .on_click(add)
                                    .map(|parent| {
                                        if is_waiting() {
                                            return parent
                                                .child(
                                                    LoaderCircleIcon::new()
                                                        .look(Look::new().animate(Animation::Spin)),
                                                );
                                        }
                                        parent.child(PlusIcon::new())
                                    })
                                    .child(add_label_of(is_waiting())),
                            ),
                    ),
            )
    }
}
