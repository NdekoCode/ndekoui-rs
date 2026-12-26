use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    FingerprintIcon, Icon, KeyIcon, LoaderCircleIcon, PencilIcon, PlusIcon, SmartphoneIcon,
    Trash2Icon,
};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, PANEL_FOOT, ROW, RowText, glyph,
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

#[component]
fn RenameForm(
    name: String,
    #[prop(into)] on_save: Callback<String>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let label = format!("New name for {name}");
    let draft = RwSignal::new(name);
    let field = NodeRef::<leptos::html::Input>::new();
    let is_blank = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    Effect::new(move |_| {
        let Some(input) = field.get() else {
            return;
        };
        let _ = input.focus();
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let next = draft.with_untracked(|draft| draft.trim().to_string());
        if !next.is_empty() {
            on_save.run(next);
        }
    };
    let cancel_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            on_cancel.run(());
        }
    };
    let change_draft = move |value: String| draft.set(value);
    view! {
        <form
            novalidate=true
            on:submit=submit
            class=cn(&["flex min-w-0 flex-1 items-center gap-1.5", ENTER])
        >
            <Input
                node_ref=field
                attr:aria-label=label
                value=draft
                on_value_change=change_draft
                on:keydown=cancel_on_escape
            />
            <Button r#type="submit" disabled=is_blank>
                "Save"
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                on_click=move |_| on_cancel.run(())
            >
                "Cancel"
            </Button>
        </form>
    }
}

fn name_in(passkeys: &[Passkey], id: u32) -> String {
    let passkey = passkeys.iter().find(|passkey| passkey.id == id);
    passkey.map_or_else(String::new, |passkey| passkey.name.clone())
}

#[component]
fn PasskeyRow(
    passkey: Passkey,
    passkeys: RwSignal<Vec<Passkey>>,
    mode: RwSignal<Mode>,
) -> impl IntoView {
    let id = passkey.id;
    let line = passkey.line;
    let name = Signal::derive(move || passkeys.with(|passkeys| name_in(passkeys, id)));
    let removal_title = Signal::derive(move || format!("Remove {}", name.get()));
    let removal_line = Signal::derive(move || {
        let count = passkeys.with(Vec::len);
        removal_line_of(count).to_string()
    });
    let rename = move |next: String| {
        passkeys.update(|passkeys| rename_in(passkeys, id, &next));
        mode.set(Mode::Reading);
    };
    let read = move |_: ev::MouseEvent| mode.set(Mode::Reading);
    let start_rename = move |_: ev::MouseEvent| mode.set(Mode::Renaming(id));
    let start_removal = move |_: ev::MouseEvent| mode.set(Mode::Removing(id));
    let remove = move |_: ev::MouseEvent| {
        passkeys.update(|passkeys| passkeys.retain(|passkey| passkey.id != id));
        mode.set(Mode::Reading);
        toast::success("Passkey removed", ToastOptions::new());
    };
    let content = move || {
        let current = mode.get();
        if current == Mode::Renaming(id) {
            let form = view! {
                <RenameForm
                    name=name.get_untracked()
                    on_save=rename
                    on_cancel=move |()| mode.set(Mode::Reading)
                />
            };
            return form.into_any();
        }
        if current == Mode::Removing(id) {
            let question = view! {
                <RowText title=removal_title line=removal_line />
                <div class="flex gap-1.5">
                    <Button variant=ButtonVariant::Ghost on_click=read>
                        "Keep"
                    </Button>
                    <Button variant=ButtonVariant::Destructive on_click=remove>
                        "Remove"
                    </Button>
                </div>
            };
            return question.into_any();
        }
        view! {
            <RowText title=name line=line />
            <div class="text-muted-foreground flex">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=move || format!("Rename {}", name.get())
                    on_click=start_rename
                >
                    <PencilIcon class="size-4" />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=move || format!("Remove {}", name.get())
                    on_click=start_removal
                >
                    <Trash2Icon class="size-4" />
                </Button>
            </div>
        }
        .into_any()
    };
    view! {
        <li class=cn(&[ROW, "flex-wrap sm:flex-nowrap", ENTER])>
            <span class=ICON_TILE>{glyph(icon_of(passkey.device), "size-4")}</span>
            {content}
        </li>
    }
}

#[component]
pub fn AuthKit32() -> impl IntoView {
    let passkeys = RwSignal::new(first_passkeys());
    let mode = RwSignal::new(Mode::Reading);
    let is_waiting = RwSignal::new(false);
    let timeouts = use_timeouts();
    let count = Memo::new(move |_| passkeys.with(Vec::len));
    let add = move |_: ev::MouseEvent| {
        is_waiting.set(true);
        let finish = move || {
            let id = passkeys.with_untracked(|passkeys| next_id_of(passkeys));
            passkeys.update(|passkeys| passkeys.push(new_passkey(id)));
            is_waiting.set(false);
            mode.set(Mode::Renaming(id));
        };
        timeouts.schedule(finish, WAIT_MS);
    };
    let cancel = move |_: ev::MouseEvent| {
        timeouts.clear_all();
        is_waiting.set(false);
    };
    let foot_line = move || {
        if is_waiting.get() {
            return "Follow the prompt of your browser".to_string();
        }
        count_of(count.get(), "passkey", None)
    };

    view! {
        <AccountPanel
            class="max-w-xl"
            title="Passkeys"
            line="Sign in with your face, your finger or a key"
        >
            <Show when=move || count.get() == 0>
                <div class="bg-foreground/[0.03] mx-4 mb-4 flex flex-col items-center gap-2 rounded-lg px-4 py-8 text-center sm:mx-5">
                    <FingerprintIcon class="text-muted-foreground size-5" />
                    <p class="text-muted-foreground max-w-64 text-pretty">
                        "No passkey yet. Until you add one, you sign in with your password."
                    </p>
                </div>
            </Show>
            <ul class="hairline-divide-y divide-border flex flex-col">
                <For each=move || passkeys.get() key=|passkey| passkey.id let:passkey>
                    <PasskeyRow passkey=passkey passkeys=passkeys mode=mode />
                </For>
            </ul>
            <div class=PANEL_FOOT>
                <span aria-live="polite">{foot_line}</span>
                <div class="flex gap-1.5">
                    <Show when=move || is_waiting.get()>
                        <Button variant=ButtonVariant::Ghost on_click=cancel>
                            "Cancel"
                        </Button>
                    </Show>
                    <Button disabled=is_waiting on_click=add>
                        <Show when=move || is_waiting.get() fallback=|| view! { <PlusIcon /> }>
                            <LoaderCircleIcon class="animate-spin" />
                        </Show>
                        {move || add_label_of(is_waiting.get())}
                    </Button>
                </div>
            </div>
        </AccountPanel>
    }
}
