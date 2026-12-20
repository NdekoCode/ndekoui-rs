use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, InfoIcon};

use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{
    INIT_ARGS, MANAGERS, MANUAL_STEPS, Manager, ManagerOption, ManualStep, PACKAGE, adder_of,
    runner_of,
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
    let lead_word = WordRollWord::node(lead_key, lead, move || lead);
    let rest_word = WordRollWord::node("rest", rest, move || rest);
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

fn copy_icon_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5" /> }.into_any()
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

fn pressed_look_of(pressed: Signal<Option<&'static str>>, control: &'static str) -> Signal<String> {
    Signal::derive(move || {
        let is_pressed = pressed.get() == Some(control);
        pressed_quiet_of(is_pressed).to_string()
    })
}

fn manager_item_of(
    option: &'static ManagerOption,
    pressed: Signal<Option<&'static str>>,
) -> impl IntoView {
    let class = Signal::derive(move || {
        let is_pressed = is_manager_pressed(pressed.get(), option.value);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[MANAGER_ITEM, pressed_look])
    });
    view! {
        <ToggleGroupItem value=option.value.id() class=class>
            {option.label}
        </ToggleGroupItem>
    }
}

fn manual_step_of(
    index: usize,
    step: &'static ManualStep,
    add_words: Signal<Vec<WordRollWord>>,
    add_command: Signal<String>,
) -> impl IntoView {
    let number = index + 1;
    let is_package_step = step.id == "package";
    let add_tray_class = cn(&[CODE_TRAY, ADD_TRAY]);
    let package_view = is_package_step.then(move || {
        view! {
            <div class="relative">
                <div class=add_tray_class>
                    <WordRoll words=add_words />
                </div>
                <CopyButton
                    text=add_command
                    label="Copy the command"
                    class="absolute end-1.5 top-1.5"
                />
            </div>
        }
    });
    let code_view = step.code.map(|code| view! { <CodeLine code=code /> });
    view! {
        <li class="flex gap-3">
            <span class=STEP_NUMBER>{number}</span>
            <div class="flex min-w-0 flex-1 flex-col gap-2">
                <p class="pt-0.5 text-[13px] leading-5">{step.title}</p>
                {package_view}
                {code_view}
            </div>
        </li>
    }
}

/// A line of code in a tray, with its own copy button.
#[component]
pub fn CodeLine(code: &'static str) -> impl IntoView {
    let class = cn(&[CODE_TRAY, CODE_BLOCK]);
    view! {
        <div class="relative">
            <pre class=class>
                <code>{code}</code>
            </pre>
            <CopyButton text=code label="Copy the code" class="absolute end-1.5 top-1.5" />
        </div>
    }
}

/// The two ways to install: one command to copy, or the steps by hand, both written for the
/// package manager picked beside them.
#[component]
pub fn Install(
    #[prop(into)] manager: Signal<Manager>,
    #[prop(into)] tab: Signal<InstallTab>,
    #[prop(into)] is_command_copied: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_pick_manager: Callback<Manager>,
    on_pick_tab: Callback<InstallTab>,
    on_copy_command: Callback<()>,
) -> impl IntoView {
    let init_words = Signal::derive(move || {
        let runner = runner_of(manager.get());
        command_words_of(runner, INIT_ARGS)
    });
    let add_words = Signal::derive(move || {
        let adder = adder_of(manager.get());
        command_words_of(adder, PACKAGE)
    });
    let add_command = Signal::derive(move || add_command_of(manager.get()));
    let tab_value = Signal::derive(move || tab.get().id().to_string());
    let picked_managers = Signal::derive(move || {
        let picked = manager.get().id().to_string();
        vec![picked]
    });
    let cli_class = pressed_look_of(pressed, "tab-cli");
    let manual_class = pressed_look_of(pressed, "tab-manual");
    let copy_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("copy-command");
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&["text-muted-foreground size-7", pressed_look])
    });
    let icon_key = Signal::derive(move || is_command_copied.get().to_string());
    let command_tray_class = cn(&[CODE_TRAY, COMMAND_TRAY]);
    let pick_manager = move |values: Vec<String>| {
        let Some(picked) = manager_of(&values) else {
            return;
        };
        on_pick_manager.run(picked);
    };
    let pick_tab = move |value: String| {
        let Some(picked) = tab_of(&value) else {
            return;
        };
        on_pick_tab.run(picked);
    };
    let copy_command = move |_: MouseEvent| on_copy_command.run(());
    // Drawn inside the group, whose state the items read.
    let manager_items = move || {
        let items = MANAGERS
            .iter()
            .map(|option| manager_item_of(option, pressed));
        items.collect_view()
    };
    let manual_steps = move || {
        let steps = MANUAL_STEPS.iter().enumerate();
        let rows = steps.map(|(index, step)| manual_step_of(index, step, add_words, add_command));
        rows.collect_view()
    };
    view! {
        <Tabs value=tab_value on_value_change=pick_tab class="gap-4">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <TabsList variant=TabsListVariant::Segmented>
                    <TabsTab value="cli" class=cli_class>
                        "Command line"
                    </TabsTab>
                    <TabsTab value="manual" class=manual_class>
                        "By hand"
                    </TabsTab>
                </TabsList>
                <ToggleGroup
                    attr:aria-label="Package manager"
                    value=picked_managers
                    on_value_change=pick_manager
                    travel=true
                    indicator_class=THUMB
                    class="bg-foreground/[0.04] rounded-lg p-0.5"
                >
                    {manager_items}
                </ToggleGroup>
            </div>
            <TabsPanel value="cli" class="flex flex-col gap-3">
                <div class=command_tray_class.clone()>
                    <span aria-hidden="true" class="text-muted-foreground">
                        "$"
                    </span>
                    <code class="relative min-w-0 flex-1 overflow-x-auto py-1 whitespace-nowrap">
                        <WordRoll words=init_words />
                    </code>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=move || copy_label_of(is_command_copied.get())
                        on_click=copy_command
                        class=copy_class
                    >
                        <Swap swap_key=icon_key>
                            {move || copy_icon_of(is_command_copied.get())}
                        </Swap>
                    </Button>
                </div>
                <p class="bg-info/10 flex items-start gap-3 rounded-xl px-4 py-3 text-[13px] leading-5">
                    <InfoIcon class="text-info-foreground mt-px size-4 shrink-0" />
                    <span>
                        "The command adds the package, writes the provider into your app and asks before it changes a file."
                    </span>
                </p>
            </TabsPanel>
            <TabsPanel value="manual">
                <ol class="flex flex-col gap-5">{manual_steps()}</ol>
            </TabsPanel>
        </Tabs>
    }
}
