use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{
    ChevronsUpDownIcon, Icon, LockIcon, SettingsIcon, UserIcon, UserRoundPlusIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look,
};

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

fn focus_rows(id: &str) {
    focus_rows_script(id);
}

struct KeyedRows {
    key: Key,
    on_key: EventHandler<KeyDownEvent>,
    children: Vec<AnyElement>,
}

component!(KeyedRows);

impl KeyedRows {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_key: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn on_key(mut self, on_key: impl Fn(KeyDownEvent) + 'static) -> Self {
        self.on_key = Callback::new(on_key);
        self
    }
}

impl ParentElement for KeyedRows {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for KeyedRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            on_key, children, ..
        } = self;

        let id = use_id(window, cx);
        let own_id = id.clone();
        use_cleanup_effect(window, cx, move || {
            let own_id = own_id.clone();
            let timer = start_timeout(move || focus_rows(&own_id), FOCUS_DELAY_MS);
            on_cleanup(move || timer.clear());
        });
        html::tag()
            .look(Look::new())
            .id(id)
            .tabindex(-1)
            .on_key_down(move |event| on_key.call(event))
            .children(children)
    }
}

pub struct UserMenu09 {
    key: Key,
}

component!(UserMenu09);
ndekoui_gpui::default_new!(UserMenu09);

#[allow(dead_code)]
impl UserMenu09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let last = use_signal(window, cx, || REST_HINT);
        let run = {
            let is_open = is_open.clone();
            let last = last.clone();
            move |action: &'static Action| {
                last.set(action.done);
                is_open.set(false);
            }
        };
        let follow_keys = {
            let run = run.clone();
            move |event: KeyDownEvent| {
                if !event.keystroke.modifiers.shift {
                    return;
                }
                let Some(action) = action_for(&html::key_of(&event).to_string()) else {
                    return;
                };
                prevent_default();
                stop_propagation();
                run(action);
            }
        };
        html::tag()
            .look(Look::new().flex().w_full().max_w_64().flex_col().gap_2())
            .on_key_down(follow_keys)
            .child(
                FaceStage::new().child(
                    DropdownMenu::new()
                        .open(is_open())
                        .on_open_change(move |next: bool| is_open.set(next))
                        .child(
                            DropdownMenuTrigger::new()
                                .look(face_trigger_look())
                                .child(Face::new().name("Mika Sorel").hint("mika@halden.example"))
                                .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                        )
                        .child(
                            DropdownMenuContent::new()
                                .look(Look::new().w(rems(15.25)))
                                .child(KeyedRows::new().on_key(follow_keys).children(
                                    ACTIONS.iter().map(|action| {
                                        DropdownMenuItem::new()
                                            .key(action.label)
                                            .on_click({
                                                let action = action;
                                                let run = run.clone();
                                                move |_| run(action)
                                            })
                                            .child((action.icon).draw().into_any_element())
                                            .child(action.label)
                                            .child(
                                                DropdownMenuShortcut::new().child(
                                                    KbdGroup::new()
                                                        .child(Kbd::new().child("Shift"))
                                                        .child(Kbd::new().child(action.letter)),
                                                ),
                                            )
                                    }),
                                )),
                        ),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::Status)
                    .child(last.to_string()),
            )
    }
}

pub(super) fn focus_rows_script(id: &str) {
    if !page::has_focus_inside(id) {
        page::focus_id(id);
    }
}
