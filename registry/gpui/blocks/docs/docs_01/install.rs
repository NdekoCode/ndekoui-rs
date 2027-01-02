use gpui::{Empty, Role};
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, InfoIcon};
use ndekoui_gpui::prelude::*;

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

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn code_tray_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .rounded(theme().radius_lg)
}

fn code_block_look() -> Look {
    Look::new()
        .relative()
        .overflow_x_scroll()
        .py_2p5()
        .pl_3()
        .pr_10()
        .font_family(MONO)
        .text_size(px(12.5))
        .line_height(relative(1.625))
}

fn command_tray_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_center()
        .gap_2()
        .py_1p5()
        .pl_3()
        .pr_1p5()
        .font_family(MONO)
        .text_size(px(13.0))
}

fn add_tray_look() -> Look {
    Look::new()
        .relative()
        .overflow_x_scroll()
        .py_2p5()
        .pl_3()
        .pr_10()
        .font_family(MONO)
        .text_size(px(12.5))
        .whitespace_nowrap()
}

fn manager_item_look() -> Look {
    Look::new()
        .h_6()
        .rounded(theme().radius_md)
        .px_2p5()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.0))
}

fn step_number_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn command_words_of(lead: &'static str, rest: &'static str) -> Vec<WordRollWord> {
    let lead_key = format!("lead-{lead}");
    let lead_node = lead;
    let lead_word = WordRollWord::node(lead_key, lead, lead_node);
    let rest_node = rest;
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

fn copy_icon_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return CheckIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element();
    }
    CopyIcon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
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

fn is_manager_pressed(pressed: Option<&'static str>, manager: Manager) -> bool {
    let control = pressed.and_then(|control| control.strip_prefix("pm-"));
    control == Some(manager.id())
}

fn manager_look_of(pressed: Option<&'static str>, manager: Manager) -> Look {
    let is_pressed = is_manager_pressed(pressed, manager);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([manager_item_look(), pressed_look])
}

fn pressed_look_of(pressed: Option<&'static str>, control: &str) -> Look {
    let is_pressed = pressed == Some(control);
    pressed_quiet_of(is_pressed)
}

fn code_line_of(code: Option<&'static str>) -> AnyElement {
    let Some(code) = code else {
        return Empty.into_any_element();
    };
    CodeLine::new().code(code).into_any_element()
}

fn manual_step_of(
    index: usize,
    step: &'static ManualStep,
    add_words: &[WordRollWord],
    add_command: &str,
) -> AnyElement {
    let number = index + 1;
    let is_package_step = step.id == "package";
    let own_add_tray_look = cn([code_tray_look(), add_tray_look()]);
    let words = add_words.to_vec();
    let command = add_command.to_string();
    div()
        .id(step.id)
        .look(Look::new().flex().gap_3())
        .child(div().look(step_number_look()).child(number.to_string()))
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
                .child(
                    div()
                        .look(
                            Look::new()
                                .pt_0p5()
                                .text_size(px(13.0))
                                .line_height(rems(1.25)),
                        )
                        .child(step.title),
                )
                .when(is_package_step, |parent| {
                    parent.child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                div()
                                    .look(own_add_tray_look)
                                    .child(WordRoll::new().words(words)),
                            )
                            .child(
                                CopyButton::new()
                                    .look(Look::new().absolute().right_1p5().top_1p5())
                                    .text(command)
                                    .label("Copy the command"),
                            ),
                    )
                })
                .child(code_line_of(step.code)),
        )
        .into_any_element()
}

pub struct CodeLine {
    key: Key,
    code: &'static str,
}

component!(CodeLine);
ndekoui_gpui::default_new!(CodeLine);

#[allow(dead_code)]
impl CodeLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            code: "",
        }
    }

    pub fn code(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }
}

impl RenderOnce for CodeLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { code, .. } = self;

        let look = cn([code_tray_look(), code_block_look()]);
        div()
            .look(Look::new().relative())
            .child(
                div().look(cn([Look::new().font_family(MONO), look])).child(
                    div()
                        .look(Look::new().font_family(MONO).whitespace_nowrap())
                        .child(code),
                ),
            )
            .child(
                CopyButton::new()
                    .look(Look::new().absolute().right_1p5().top_1p5())
                    .text(code)
                    .label("Copy the code"),
            )
    }
}

pub struct Install {
    key: Key,
    manager: Manager,
    tab: InstallTab,
    is_command_copied: bool,
    pressed: Option<&'static str>,
    on_pick_manager: EventHandler<Manager>,
    on_pick_tab: EventHandler<InstallTab>,
    on_copy_command: EventHandler<()>,
}

component!(Install);

#[allow(dead_code)]
impl Install {
    #[track_caller]
    pub fn new(manager: Manager, tab: InstallTab) -> Self {
        Self {
            key: Key::here(),
            manager,
            tab,
            is_command_copied: false,
            pressed: None,
            on_pick_manager: Callback::new(|_| {}),
            on_pick_tab: Callback::new(|_| {}),
            on_copy_command: Callback::new(|_| {}),
        }
    }

    pub fn is_command_copied(mut self, is_command_copied: bool) -> Self {
        self.is_command_copied = is_command_copied;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick_manager(mut self, on_pick_manager: impl Fn(Manager) + 'static) -> Self {
        self.on_pick_manager = Callback::new(on_pick_manager);
        self
    }

    pub fn on_pick_tab(mut self, on_pick_tab: impl Fn(InstallTab) + 'static) -> Self {
        self.on_pick_tab = Callback::new(on_pick_tab);
        self
    }

    pub fn on_copy_command(mut self, on_copy_command: impl Fn(()) + 'static) -> Self {
        self.on_copy_command = Callback::new(on_copy_command);
        self
    }
}

impl RenderOnce for Install {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            manager,
            tab,
            is_command_copied,
            pressed,
            on_pick_manager,
            on_pick_tab,
            on_copy_command,
            ..
        } = self;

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
        let copy_look = cn([
            Look::new().text_color(theme().muted_foreground).size_7(),
            copy_look,
        ]);
        let copy_label = copy_label_of(is_command_copied);
        let icon_key = is_command_copied.to_string();
        let own_command_tray_look = cn([code_tray_look(), command_tray_look()]);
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
        Tabs::new()
            .look(Look::new().gap_4())
            .value(tab.id())
            .on_value_change(pick_tab)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        TabsList::new()
                            .variant(TabsListVariant::Segmented)
                            .child(
                                TabsTab::new()
                                    .look(cli_look)
                                    .value("cli")
                                    .child("Command line"),
                            )
                            .child(
                                TabsTab::new()
                                    .look(manual_look)
                                    .value("manual")
                                    .child("By hand"),
                            ),
                    )
                    .child(
                        ToggleGroup::new()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .rounded(theme().radius_lg)
                                    .p_0p5(),
                            )
                            .aria_label("Package manager")
                            .value(picked_managers)
                            .on_value_change(pick_manager)
                            .travel(true)
                            .indicator_look(thumb_look())
                            .children(
                                MANAGERS
                                    .iter()
                                    .map(|option| {
                                        ToggleGroupItem::new()
                                            .key(option.label)
                                            .look(manager_look_of(pressed, option.value))
                                            .value(option.value.id())
                                            .child(option.label)
                                    }),
                            ),
                    ),
            )
            .child(
                TabsPanel::new()
                    .look(Look::new().flex().flex_col().gap_3())
                    .value("cli")
                    .child(
                        div()
                            .look(own_command_tray_look)
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .data("aria-hidden", true)
                                    .child("$"),
                            )
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new().font_family(MONO),
                                            Look::new()
                                                .relative()
                                                .min_w_0()
                                                .flex_1()
                                                .overflow_x_scroll()
                                                .py_1()
                                                .whitespace_nowrap(),
                                        ]),
                                    )
                                    .child(WordRoll::new().words(init_words)),
                            )
                            .child(
                                Button::new()
                                    .look(copy_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(copy_label)
                                    .on_click(move |_| on_copy_command.call(()))
                                    .child(
                                        Swap::new()
                                            .swap_key(icon_key)
                                            .content(move || copy_icon_of(is_command_copied)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().info.opacity(0.1))
                                    .flex()
                                    .items_start()
                                    .gap_3()
                                    .rounded(theme().radius_xl)
                                    .px_4()
                                    .py_3()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                InfoIcon::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().info_foreground)
                                            .mt_px()
                                            .size_4()
                                            .flex_shrink_0(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new())
                                    .child(
                                        "The command adds the package, writes the provider into your app and asks before it changes a file.",
                                    ),
                            ),
                    ),
            )
            .child(
                TabsPanel::new()
                    .value("manual")
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .role(Role::List)
                            .children(
                                MANUAL_STEPS
                                    .iter()
                                    .enumerate()
                                    .map(|(index, step)| manual_step_of(
                                        index,
                                        step,
                                        &add_words,
                                        &add_command,
                                    )),
                            ),
                    ),
            )
    }
}
