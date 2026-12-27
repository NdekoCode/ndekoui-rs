use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{
    ChevronsUpDownIcon, Icon, IconProps, LockIcon, SettingsIcon, UserIcon, UserRoundPlusIcon,
};
use ndekoui_dioxus::use_id;

use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::user_menu_09::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage};

struct Action {
    label: &'static str,
    icon: Icon,
    letter: &'static str,
    done: &'static str,
}

static ACTIONS: [Action; 4] = [
    Action {
        label: "Profile",
        icon: UserIcon,
        letter: "P",
        done: "Profile opened",
    },
    Action {
        label: "Preferences",
        icon: SettingsIcon,
        letter: "E",
        done: "Preferences opened",
    },
    Action {
        label: "Invite a colleague",
        icon: UserRoundPlusIcon,
        letter: "I",
        done: "Invitation form opened",
    },
    Action {
        label: "Lock the screen",
        icon: LockIcon,
        letter: "L",
        done: "Screen locked",
    },
];

const REST_HINT: &str = "Press Shift and a letter";

fn action_for(letter: &str) -> Option<&'static Action> {
    let wanted = letter.to_uppercase();
    ACTIONS.iter().find(|action| action.letter == wanted)
}

const FOCUS_DELAY_MS: u64 = 40;

const FOCUS_ROWS: &str = r#"
const [id] = await dioxus.recv();
const rows = document.getElementById(id);
const isInside = rows?.contains(document.activeElement);
if (!isInside) {
  rows?.focus({ preventScroll: true });
}
"#;

fn focus_rows(id: &str) {
    let script = document::eval(FOCUS_ROWS);
    let _ = script.send((id,));
}

#[component]
fn KeyedRows(on_key: EventHandler<KeyboardEvent>, children: Element) -> Element {
    let id = use_id();
    let own_id = id.clone();
    use_cleanup_effect(move || {
        let own_id = own_id.clone();
        let timer = start_timeout(move || focus_rows(&own_id), FOCUS_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    rsx! {
        div {
            id,
            role: "none",
            tabindex: "-1",
            class: "outline-none",
            onkeydown: move |event| on_key.call(event),
            {children}
        }
    }
}

#[component]
pub fn UserMenu09() -> Element {
    let mut is_open = use_signal(|| false);
    let mut last = use_signal(|| REST_HINT);
    let mut run = move |action: &'static Action| {
        last.set(action.done);
        is_open.set(false);
    };
    let follow_keys = move |event: KeyboardEvent| {
        if !event.modifiers().shift() {
            return;
        }
        let Some(action) = action_for(&event.key().to_string()) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        run(action);
    };
    rsx! {
        div { class: "flex w-full max-w-64 flex-col gap-2", onkeydown: follow_keys,
            FaceStage {
                DropdownMenu { open: is_open(), on_open_change: move |next: bool| is_open.set(next),
                    DropdownMenuTrigger { class: FACE_TRIGGER,
                        Face { name: "Mika Sorel", hint: "mika@halden.example" }
                        ChevronsUpDownIcon { class: FACE_CHEVRON }
                    }
                    DropdownMenuContent { class: "w-61",
                        KeyedRows { on_key: follow_keys,
                            for action in ACTIONS.iter() {
                                DropdownMenuItem { key: "{action.label}", onclick: move |_| run(action),
                                    {(action.icon)(IconProps::default())}
                                    "{action.label}"
                                    DropdownMenuShortcut {
                                        KbdGroup {
                                            Kbd { "Shift" }
                                            Kbd { "{action.letter}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { role: "status", class: "text-muted-foreground px-3 text-xs", "{last}" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
