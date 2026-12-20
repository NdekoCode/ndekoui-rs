use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, InfoIcon};

use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{
    INIT_ARGS, MANAGERS, MANUAL_STEPS, Manager, ManualStep, PACKAGE, adder_of, runner_of,
};
use super::session::InstallTab;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const CODE_TRAY: &str = "bg-foreground/[0.04] rounded-lg";

const CODE_BLOCK: &str =
    "relative overflow-x-auto py-2.5 ps-3 pe-10 font-mono text-[12.5px] leading-relaxed";

const COMMAND_TRAY: &str =
    "relative flex items-center gap-2 py-1.5 ps-3 pe-1.5 font-mono text-[13px]";

const ADD_TRAY: &str =
    "relative overflow-x-auto py-2.5 ps-3 pe-10 font-mono text-[12.5px] whitespace-nowrap";

const MANAGER_ITEM: &str = "h-6 rounded-md px-2.5 font-mono text-xs";

const STEP_NUMBER: &str = "keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-medium tabular-nums";

/// The words before the package keep their key while the package manager changes, so only they
/// roll.
fn command_words_of(lead: &'static str, rest: &'static str) -> Vec<WordRollWord> {
    let lead_key = format!("lead-{lead}");
    let lead_node = rsx! { "{lead}" };
    let lead_word = WordRollWord::node(lead_key, lead, lead_node);
    let rest_node = rsx! { "{rest}" };
    let rest_word = WordRollWord::node("rest", rest, rest_node);
    vec![lead_word, rest_word]
}

pub fn init_command_of(manager: Manager) -> String {
    let runner = runner_of(manager);
    format!("{runner} {INIT_ARGS}")
}

fn add_command_of(manager: Manager) -> String {
    let adder = adder_of(manager);
    format!("{adder} {PACKAGE}")
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy the command"
}

fn copy_icon_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon { class: "size-3.5" }
        };
    }
    rsx! {
        CopyIcon { class: "size-3.5" }
    }
}

fn manager_of(values: &[String]) -> Option<Manager> {
    let value = values.first()?;
    let option = MANAGERS
        .iter()
        .find(|candidate| candidate.value.id() == value.as_str())?;
    Some(option.value)
}

fn tab_of(value: &str) -> Option<InstallTab> {
    if value == "cli" {
        return Some(InstallTab::Cli);
    }
    if value == "manual" {
        return Some(InstallTab::Manual);
    }
    None
}

/// Whether the demonstration presses the package manager `manager`.
fn is_manager_pressed(pressed: Option<&'static str>, manager: Manager) -> bool {
    let control = pressed.and_then(|control| control.strip_prefix("pm-"));
    control == Some(manager.id())
}

fn manager_class_of(pressed: Option<&'static str>, manager: Manager) -> String {
    let is_pressed = is_manager_pressed(pressed, manager);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&[MANAGER_ITEM, pressed_look])
}

fn pressed_look_of(pressed: Option<&'static str>, control: &str) -> &'static str {
    let is_pressed = pressed == Some(control);
    pressed_quiet_of(is_pressed)
}

fn code_line_of(code: Option<&'static str>) -> Element {
    let Some(code) = code else {
        return rsx! {};
    };
    rsx! {
        CodeLine { code }
    }
}

fn manual_step_of(
    index: usize,
    step: &'static ManualStep,
    add_words: &[WordRollWord],
    add_command: &str,
) -> Element {
    let number = index + 1;
    let is_package_step = step.id == "package";
    let add_tray_class = cn(&[CODE_TRAY, ADD_TRAY]);
    let words = add_words.to_vec();
    let command = add_command.to_string();
    rsx! {
        li { key: "{step.id}", class: "flex gap-3",
            span { class: STEP_NUMBER, "{number}" }
            div { class: "flex min-w-0 flex-1 flex-col gap-2",
                p { class: "pt-0.5 text-[13px] leading-5", "{step.title}" }
                if is_package_step {
                    div { class: "relative",
                        div { class: add_tray_class,
                            WordRoll { words }
                        }
                        CopyButton {
                            text: command,
                            label: "Copy the command",
                            class: "absolute end-1.5 top-1.5",
                        }
                    }
                }
                {code_line_of(step.code)}
            }
        }
    }
}

/// A line of code in a tray, with its own copy button.
#[component]
pub fn CodeLine(code: &'static str) -> Element {
    let class = cn(&[CODE_TRAY, CODE_BLOCK]);
    rsx! {
        div { class: "relative",
            pre { class,
                code { "{code}" }
            }
            CopyButton {
                text: code,
                label: "Copy the code",
                class: "absolute end-1.5 top-1.5",
            }
        }
    }
}

/// The two ways to install: one command to copy, or the steps by hand, both written for the
/// package manager picked beside them.
#[component]
pub fn Install(
    manager: Manager,
    tab: InstallTab,
    is_command_copied: bool,
    pressed: Option<&'static str>,
    on_pick_manager: EventHandler<Manager>,
    on_pick_tab: EventHandler<InstallTab>,
    on_copy_command: EventHandler<()>,
) -> Element {
    let runner = runner_of(manager);
    let init_words = command_words_of(runner, INIT_ARGS);
    let adder = adder_of(manager);
    let add_words = command_words_of(adder, PACKAGE);
    let add_command = add_command_of(manager);
    let picked = manager.id().to_string();
    let picked_managers = vec![picked];
    let cli_look = pressed_look_of(pressed, "tab-cli");
    let manual_look = pressed_look_of(pressed, "tab-manual");
    let copy_look = pressed_look_of(pressed, "copy-command");
    let copy_class = cn(&["text-muted-foreground size-7", copy_look]);
    let copy_label = copy_label_of(is_command_copied);
    let icon_key = is_command_copied.to_string();
    let command_tray_class = cn(&[CODE_TRAY, COMMAND_TRAY]);
    let pick_manager = move |values: Vec<String>| {
        let Some(picked) = manager_of(&values) else {
            return;
        };
        on_pick_manager.call(picked);
    };
    let pick_tab = move |value: String| {
        let Some(picked) = tab_of(&value) else {
            return;
        };
        on_pick_tab.call(picked);
    };
    rsx! {
        Tabs { value: tab.id(), on_value_change: pick_tab, class: "gap-4",
            div { class: "flex flex-wrap items-center justify-between gap-3",
                TabsList { variant: TabsListVariant::Segmented,
                    TabsTab { value: "cli", class: cli_look, "Command line" }
                    TabsTab { value: "manual", class: manual_look, "By hand" }
                }
                ToggleGroup {
                    aria_label: "Package manager",
                    value: picked_managers,
                    on_value_change: pick_manager,
                    travel: true,
                    indicator_class: THUMB,
                    class: "bg-foreground/[0.04] rounded-lg p-0.5",
                    for option in MANAGERS.iter() {
                        ToggleGroupItem {
                            key: "{option.label}",
                            value: option.value.id(),
                            class: manager_class_of(pressed, option.value),
                            "{option.label}"
                        }
                    }
                }
            }
            TabsPanel { value: "cli", class: "flex flex-col gap-3",
                div { class: command_tray_class,
                    span { aria_hidden: "true", class: "text-muted-foreground", "$" }
                    code { class: "relative min-w-0 flex-1 overflow-x-auto py-1 whitespace-nowrap",
                        WordRoll { words: init_words }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: copy_label,
                        onclick: move |_| on_copy_command.call(()),
                        class: copy_class,
                        Swap { swap_key: icon_key, {copy_icon_of(is_command_copied)} }
                    }
                }
                p { class: "bg-info/10 flex items-start gap-3 rounded-xl px-4 py-3 text-[13px] leading-5",
                    InfoIcon { class: "text-info-foreground mt-px size-4 shrink-0" }
                    span {
                        "The command adds the package, writes the provider into your app and asks before it changes a file."
                    }
                }
            }
            TabsPanel { value: "manual",
                ol { class: "flex flex-col gap-5",
                    for (index, step) in MANUAL_STEPS.iter().enumerate() {
                        {manual_step_of(index, step, &add_words, &add_command)}
                    }
                }
            }
        }
    }
}
