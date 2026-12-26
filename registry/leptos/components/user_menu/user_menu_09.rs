use leptos::prelude::*;
use leptos::{ev, html};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    ChevronsUpDownIcon, Icon, IconProps, LockIcon, SettingsIcon, UserIcon, UserRoundPlusIcon,
};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::user_menu::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage};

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

#[component]
fn KeyedRows(
    #[prop(into)] on_key: Callback<ev::KeyboardEvent>,
    children: Children,
) -> impl IntoView {
    let rows = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        let Some(rows) = rows.get() else {
            return;
        };
        let focus_rows = move || {
            let active = document().active_element();
            let is_inside = rows.contains(active.as_deref());
            if !is_inside {
                let _ = rows.focus();
            }
        };
        let timer = start_timeout(focus_rows, FOCUS_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    view! {
        <div
            node_ref=rows
            role="none"
            tabindex="-1"
            class="outline-none"
            on:keydown=move |event| on_key.run(event)
        >
            {children()}
        </div>
    }
}

#[component]
pub fn UserMenu09() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let last = RwSignal::new(REST_HINT);
    let run = move |action: &'static Action| {
        last.set(action.done);
        is_open.set(false);
    };
    let follow_keys = move |event: ev::KeyboardEvent| {
        if !event.shift_key() {
            return;
        }
        let Some(action) = action_for(&event.key()) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        run(action);
    };
    let rows = move || {
        let rows = ACTIONS.iter().map(move |action| {
            view! {
                <DropdownMenuItem on_click=move |_: ev::MouseEvent| run(action)>
                    {(action.icon)(IconProps::builder().build())}
                    {action.label}
                    <DropdownMenuShortcut>
                        <KbdGroup>
                            <Kbd>"Shift"</Kbd>
                            <Kbd>{action.letter}</Kbd>
                        </KbdGroup>
                    </DropdownMenuShortcut>
                </DropdownMenuItem>
            }
        });
        rows.collect_view()
    };
    view! {
        <div class="flex w-full max-w-64 flex-col gap-2" on:keydown=follow_keys>
            <FaceStage>
                <DropdownMenu
                    open=is_open
                    on_open_change=move |next: bool| is_open.set(next)
                >
                    <DropdownMenuTrigger class=FACE_TRIGGER>
                        <Face name="Mika Sorel" hint="mika@halden.example" />
                        <ChevronsUpDownIcon class=FACE_CHEVRON />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent class="w-61">
                        <KeyedRows on_key=follow_keys>{rows()}</KeyedRows>
                    </DropdownMenuContent>
                </DropdownMenu>
            </FaceStage>
            <p role="status" class="text-muted-foreground px-3 text-xs">
                {move || last.get()}
            </p>
        </div>
    }
}
