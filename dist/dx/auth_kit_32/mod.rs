use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    FingerprintIcon, Icon, KeyIcon, LoaderCircleIcon, PencilIcon, PlusIcon, SmartphoneIcon,
    Trash2Icon,
};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_32::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, PANEL_FOOT, ROW, RowText, glyph,
};
use crate::components::use_timeouts::use_timeouts;
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;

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

fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

#[component]
fn RenameForm(name: String, on_save: EventHandler<String>, on_cancel: EventHandler<()>) -> Element {
    let label = format!("New name for {name}");
    let mut draft = use_signal(|| name);
    let is_blank = draft.read().trim().is_empty();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let next = draft.peek().trim().to_string();
        if !next.is_empty() {
            on_save.call(next);
        }
    };
    let cancel_on_escape = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            on_cancel.call(());
        }
    };
    rsx! {
        form { novalidate: true, onsubmit: submit, class: cn(&["flex min-w-0 flex-1 items-center gap-1.5", ENTER]),
            Input {
                aria_label: label,
                value: draft(),
                on_value_change: move |value: String| draft.set(value),
                onkeydown: cancel_on_escape,
                onmounted: focus_mounted,
            }
            Button { r#type: "submit", disabled: is_blank, "Save" }
            Button { r#type: "button", variant: ButtonVariant::Ghost, onclick: move |_| on_cancel.call(()), "Cancel" }
        }
    }
}

#[component]
pub fn AuthKit32() -> Element {
    let mut passkeys = use_signal(first_passkeys);
    let mut mode = use_signal(|| Mode::Reading);
    let mut is_waiting = use_signal(|| false);
    let timeouts = use_timeouts();
    let list = passkeys();
    let count = list.len();
    let current = mode();
    let add = move |_: MouseEvent| {
        is_waiting.set(true);
        let finish = move || {
            let id = next_id_of(&passkeys.peek());
            passkeys.write().push(new_passkey(id));
            is_waiting.set(false);
            mode.set(Mode::Renaming(id));
        };
        timeouts.schedule(finish, WAIT_MS);
    };
    let cancel = move |_: MouseEvent| {
        timeouts.clear_all();
        is_waiting.set(false);
    };
    let mut remove = move |id: u32| {
        passkeys.write().retain(|passkey| passkey.id != id);
        mode.set(Mode::Reading);
        toast::success("Passkey removed", ToastOptions::new());
    };

    rsx! {
        AccountPanel {
            class: "max-w-xl",
            title: "Passkeys",
            line: "Sign in with your face, your finger or a key",
            if count == 0 {
                div { class: "bg-foreground/[0.03] mx-4 mb-4 flex flex-col items-center gap-2 rounded-lg px-4 py-8 text-center sm:mx-5",
                    FingerprintIcon { class: "text-muted-foreground size-5" }
                    p { class: "text-muted-foreground max-w-64 text-pretty",
                        "No passkey yet. Until you add one, you sign in with your password."
                    }
                }
            }
            ul { class: "hairline-divide-y divide-border flex flex-col",
                for passkey in list {
                    li { key: "{passkey.id}", class: cn(&[ROW, "flex-wrap sm:flex-nowrap", ENTER]),
                        span { class: ICON_TILE, {glyph(icon_of(passkey.device), "size-4")} }
                        if current == Mode::Renaming(passkey.id) {
                            RenameForm {
                                name: passkey.name.clone(),
                                on_save: move |name: String| {
                                    rename_in(&mut passkeys.write(), passkey.id, &name);
                                    mode.set(Mode::Reading);
                                },
                                on_cancel: move |_: ()| mode.set(Mode::Reading),
                            }
                        } else if current == Mode::Removing(passkey.id) {
                            RowText {
                                title: format!("Remove {}", passkey.name),
                                line: removal_line_of(count),
                            }
                            div { class: "flex gap-1.5",
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    onclick: move |_| mode.set(Mode::Reading),
                                    "Keep"
                                }
                                Button {
                                    variant: ButtonVariant::Destructive,
                                    onclick: move |_| remove(passkey.id),
                                    "Remove"
                                }
                            }
                        } else {
                            RowText { title: passkey.name.clone(), line: passkey.line }
                            div { class: "text-muted-foreground flex",
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    aria_label: "Rename {passkey.name}",
                                    onclick: move |_| mode.set(Mode::Renaming(passkey.id)),
                                    PencilIcon { class: "size-4" }
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    aria_label: "Remove {passkey.name}",
                                    onclick: move |_| mode.set(Mode::Removing(passkey.id)),
                                    Trash2Icon { class: "size-4" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: PANEL_FOOT,
                span { "aria-live": "polite",
                    if is_waiting() {
                        "Follow the prompt of your browser"
                    } else {
                        {count_of(count, "passkey", None)}
                    }
                }
                div { class: "flex gap-1.5",
                    if is_waiting() {
                        Button { variant: ButtonVariant::Ghost, onclick: cancel, "Cancel" }
                    }
                    Button { disabled: is_waiting(), onclick: add,
                        if is_waiting() {
                            LoaderCircleIcon { class: "animate-spin" }
                        } else {
                            PlusIcon {}
                        }
                        {add_label_of(is_waiting())}
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
