use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::workspace_switcher::parts::workspace::{
    switch_chevron_look, switch_trigger_look,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Environment {
    Production,
    Staging,
    Preview,
}

impl Environment {
    const ALL: [Self; 3] = [Self::Production, Self::Staging, Self::Preview];

    fn parse(value: &str) -> Self {
        match value {
            "Production" => Self::Production,
            "Staging" => Self::Staging,
            _ => Self::Preview,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Production => "Production",
            Self::Staging => "Staging",
            Self::Preview => "Preview",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Production => "Real customers, real orders",
            Self::Staging => "A copy that changes every night",
            Self::Preview => "Made for the branch price-tags",
        }
    }

    fn dot(self) -> Look {
        match self {
            Self::Production => Look::new().bg(theme().destructive),
            Self::Staging => Look::new().bg(theme().warning),
            Self::Preview => Look::new().bg(theme().info),
        }
    }
}

fn dot_look() -> Look {
    Look::new()
        .size_2()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
}

const GUARD_WORD: &str = "production";

fn note_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn note_look_of(environment: Environment) -> Look {
    if environment == Environment::Production {
        return Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .text_color(theme().muted_foreground)
}

fn note_of(environment: Environment) -> &'static str {
    if environment == Environment::Production {
        return "Every change reaches customers at once.";
    }
    "You can try anything here, customers see nothing."
}

fn is_guard_word(text: &str) -> bool {
    let typed = text.trim().to_lowercase();
    typed == GUARD_WORD
}

struct GuardDialog {
    key: Key,
    is_asking: Signal<bool>,
    on_confirm: EventHandler<()>,
}

component!(GuardDialog);

impl GuardDialog {
    #[track_caller]
    pub fn new(is_asking: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            is_asking,
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(()) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for GuardDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_asking,
            on_confirm,
            ..
        } = self;

        let is_asking = is_asking;
        let typed = use_signal(window, cx, String::new);
        let is_ready = is_guard_word(&typed.read());
        let confirm = {
            let typed = typed.clone();
            move || {
                typed.set(String::new());
                on_confirm.call(());
            }
        };
        let confirm_with_enter = confirm.clone();
        let confirm_with_press = confirm;
        AlertDialog::new()
            .open(is_asking())
            .on_open_change({
                let typed = typed.clone();
                move |next: bool| {
                    is_asking.set(next);
                    typed.set(String::new());
                }
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child("Open production"))
                            .child(
                                AlertDialogDescription::new()
                                    .child(
                                        "What you change there reaches real customers. Type production to go on.",
                                    ),
                            ),
                    )
                    .child(
                        Input::new()
                            .aria_label("Type production")
                            .placeholder(GUARD_WORD)
                            .value(typed())
                            .on_value_change(move |text: String| typed.set(text))
                            .on_key_down({
                                let is_ready = is_ready.clone();
                                move |event: KeyDownEvent| {
                                    let wants_to_go = html::key_of(&event) == WebKey::Enter;
                                    if wants_to_go && is_ready {
                                        confirm_with_enter();
                                    }
                                }
                            }),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Stay here"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .disabled(!is_ready)
                                    .on_click(move |_| confirm_with_press())
                                    .child("Open production"),
                            ),
                    ),
            )
    }
}

pub struct WorkspaceSwitcher04 {
    key: Key,
}

component!(WorkspaceSwitcher04);
ndekoui_gpui::default_new!(WorkspaceSwitcher04);

#[allow(dead_code)]
impl WorkspaceSwitcher04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let environment = use_signal(window, cx, || Environment::Staging);
        let is_asking = use_signal(window, cx, || false);
        let current = environment();
        let choose = {
            let environment = environment.clone();
            let is_asking = is_asking.clone();
            move |value: String| {
                let next = Environment::parse(&value);
                let needs_guard = next == Environment::Production && next != environment();
                if needs_guard {
                    is_asking.set(true);
                    return;
                }
                environment.set(next);
            }
        };
        let confirm = {
            let is_asking = is_asking.clone();
            move |()| {
                environment.set(Environment::Production);
                is_asking.set(false);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_72().flex_col().gap_2())
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(switch_trigger_look())
                            .child(div().look(cn([dot_look(), current.dot(), Look::new().mx_1()])))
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
                                            .child(current.label()),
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
                                            .child("Online store"),
                                    ),
                            )
                            .child(ChevronsUpDownIcon::new().look(switch_chevron_look())),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w_72())
                            .child(DropdownMenuLabel::new().child("Environment"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(current.label())
                                    .on_value_change(choose)
                                    .children(Environment::ALL.into_iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option.label())
                                            .look(Look::new().h_11())
                                            .value(option.label())
                                            .close_on_click(true)
                                            .child(div().look(cn([dot_look(), option.dot()])))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .flex_col(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().truncate().font_weight(
                                                                    FontWeight::MEDIUM,
                                                                ),
                                                            )
                                                            .child(option.label()),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .truncate()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(option.hint()),
                                                    ),
                                            )
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .look(cn([note_look(), note_look_of(current)]))
                    .role(Role::Status)
                    .child(note_of(current)),
            )
            .child(GuardDialog::new(is_asking).on_confirm(confirm))
    }
}
