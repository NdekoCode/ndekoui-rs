use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ChevronDownIcon, RotateCcwIcon, TriangleAlertIcon};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::run_session::resting_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::spinner::Spinner;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TerminalStatus {
    Waiting,
    Running,
    Done,
    Skipped,
}

impl TerminalStatus {
    const fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Running => "running",
            Self::Done => "done",
            Self::Skipped => "skipped",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct TerminalCommand {
    id: &'static str,
    command: &'static str,
    status: TerminalStatus,
    lines: Vec<&'static str>,
    exit_code: Option<i32>,
    reason: Option<&'static str>,
}

const FOLD_AFTER_LINES: usize = 8;

const FOLDED_LINES: usize = 6;

fn is_finished_status(status: TerminalStatus) -> bool {
    let is_done = status == TerminalStatus::Done;
    let is_skipped = status == TerminalStatus::Skipped;
    is_done || is_skipped
}

fn is_foldable(command: &TerminalCommand) -> bool {
    let is_finished = is_finished_status(command.status);
    let is_long = command.lines.len() > FOLD_AFTER_LINES;
    is_finished && is_long
}

fn hidden_count_label_of(count: usize) -> String {
    if count == 1 {
        return "Show 1 more line".to_string();
    }
    format!("Show {count} more lines")
}

fn line_tone_of(line: &str) -> Look {
    let trimmed = line.trim_start();
    if trimmed.starts_with("FAIL") {
        return Look::new().text_color(theme().destructive_ink);
    }
    if trimmed.starts_with("npm ERR!") {
        return Look::new().text_color(theme().destructive_ink);
    }
    if trimmed.starts_with('>') {
        return Look::new().text_color(theme().muted_foreground);
    }
    if trimmed.starts_with("PASS") {
        return Look::new().text_color(theme().success_foreground);
    }
    Look::new().text_color(theme().foreground.opacity(0.85))
}

fn copy_text_of(command: &TerminalCommand) -> String {
    let output = command.lines.join("\n");
    format!("$ {}\n{output}", command.command)
}

fn exit_code_text_of(exit_code: Option<i32>) -> String {
    let Some(code) = exit_code else {
        return String::new();
    };
    code.to_string()
}

fn status_key_of(command: &TerminalCommand) -> String {
    let code = exit_code_text_of(command.exit_code);
    format!("{}-{code}", command.status.key())
}

fn command_status_of(command: &TerminalCommand) -> AnyElement {
    if command.status == TerminalStatus::Running {
        let label = format!("{} is running", command.command);
        return div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .font_family(FONT)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                Spinner::new()
                    .look(Look::new().svg_look(|look| look.size_3p5()))
                    .label(label),
            )
            .child("Running")
            .into_any_element();
    }
    if command.status == TerminalStatus::Waiting {
        return Badge::new()
            .variant(BadgeVariant::Warning)
            .child("Needs approval")
            .into_any_element();
    }
    if command.status == TerminalStatus::Skipped {
        return Badge::new()
            .variant(BadgeVariant::Secondary)
            .child("Skipped")
            .into_any_element();
    }
    let code = command.exit_code.unwrap_or(0);
    if code == 0 {
        return Badge::new()
            .look(Look::new().font_family(MONO))
            .variant(BadgeVariant::Secondary)
            .child("exit 0")
            .into_any_element();
    }
    Badge::new()
        .look(Look::new().font_family(MONO))
        .variant(BadgeVariant::Destructive)
        .child(format!("exit {code}"))
        .into_any_element()
}

fn decide_from_keys(
    event: &KeyDownEvent,
    id: &'static str,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
) {
    let key = html::key_of(&event);
    if key == WebKey::Enter {
        prevent_default();
        on_approve.call(id);
        return;
    }
    if key == WebKey::Escape {
        prevent_default();
        on_skip.call(id);
    }
}

fn keep_enter_on_button(event: &KeyDownEvent) {
    if html::key_of(&event) == WebKey::Enter {
        stop_propagation();
    }
}

struct ApprovalBar {
    key: Key,
    command: TerminalCommand,
    is_approve_pressed: bool,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
}

component!(ApprovalBar);

impl ApprovalBar {
    #[track_caller]
    pub fn new(command: TerminalCommand) -> Self {
        Self {
            key: Key::here(),
            command,
            is_approve_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_skip: Callback::new(|_| {}),
        }
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(&'static str) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_skip(mut self, on_skip: impl Fn(&'static str) + 'static) -> Self {
        self.on_skip = Callback::new(on_skip);
        self
    }
}

impl RenderOnce for ApprovalBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            command,
            is_approve_pressed,
            on_approve,
            on_skip,
            ..
        } = self;

        let id = command.id;
        let label = format!(
            "{} needs your approval. Enter runs it, Escape skips it.",
            command.command
        );
        let reason = command.reason.unwrap_or_default();
        div().look(Look::new().container()).child(
            html::tag()
                .look(
                    Look::new()
                        .bg(theme().warning.opacity(0.1))
                        .mt_2()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .rounded(theme().radius_lg)
                        .p_2p5()
                        .font_family(FONT)
                        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
                        .at_container(px(512.0), |look| look.flex_row().items_center()),
                )
                .role(Role::Group)
                .tabindex(0)
                .aria_label(label)
                .on_key_down({
                    let id = id;
                    let on_approve = on_approve.clone();
                    let on_skip = on_skip.clone();
                    move |event: KeyDownEvent| {
                        decide_from_keys(&event, id, on_approve.clone(), on_skip.clone())
                    }
                })
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .items_start()
                                .gap_2()
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .child(
                            TriangleAlertIcon::new()
                                .look(Look::new().mt_0p5().size_3p5().flex_shrink_0()),
                        )
                        .child(reason),
                )
                .child(
                    html::tag()
                        .look(Look::new().flex().flex_shrink_0().items_center().gap_2())
                        .on_key_down(move |event: KeyDownEvent| keep_enter_on_button(&event))
                        .child(
                            Button::new()
                                .look(pressed_solid_of(is_approve_pressed))
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let id = id;
                                    move |_: ClickEvent| on_approve.call(id)
                                })
                                .child("Run")
                                .child(Kbd::new().look(Look::new().ml_0p5()).child("Enter")),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_: ClickEvent| on_skip.call(id))
                                .child("Skip")
                                .child(Kbd::new().look(Look::new().ml_0p5()).child("Esc")),
                        ),
                ),
        )
    }
}

fn line_look() -> Look {
    Look::new()
        .block()
        .using(|look, vars| look.min_h(vars.lh(1.0)))
        .whitespace_normal()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn line_look_of(line: &str) -> Look {
    cn([line_look(), line_tone_of(line)])
}

struct OutputLines {
    key: Key,
    lines: Vec<&'static str>,
}

roots!(OutputLines);

impl OutputLines {
    #[track_caller]
    pub fn new(lines: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            lines,
        }
    }
}

impl RenderRoots for OutputLines {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { lines, .. } = self;

        Roots::new().children(lines.into_iter().enumerate().map(|(index, line)| {
            div()
                .id(format!("{index}-{line}"))
                .look(line_look_of(line))
                .child(line)
        }))
    }
}

fn fold_toggle_label_of(is_expanded: bool, hidden_count: usize) -> String {
    if is_expanded {
        return "Show fewer lines".to_string();
    }
    hidden_count_label_of(hidden_count)
}

fn first_lines_of(lines: &[&'static str]) -> Vec<&'static str> {
    let end = lines.len().min(FOLDED_LINES);
    lines[..end].to_vec()
}

fn later_lines_of(lines: &[&'static str]) -> Vec<&'static str> {
    let start = lines.len().min(FOLDED_LINES);
    lines[start..].to_vec()
}

struct CommandBlock {
    key: Key,
    command: TerminalCommand,
    is_approve_pressed: bool,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
    on_rerun: EventHandler<&'static str>,
}

component!(CommandBlock);

impl CommandBlock {
    #[track_caller]
    pub fn new(command: TerminalCommand) -> Self {
        Self {
            key: Key::here(),
            command,
            is_approve_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_skip: Callback::new(|_| {}),
            on_rerun: Callback::new(|_| {}),
        }
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(&'static str) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_skip(mut self, on_skip: impl Fn(&'static str) + 'static) -> Self {
        self.on_skip = Callback::new(on_skip);
        self
    }

    pub fn on_rerun(mut self, on_rerun: impl Fn(&'static str) + 'static) -> Self {
        self.on_rerun = Callback::new(on_rerun);
        self
    }
}

impl RenderOnce for CommandBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            command,
            is_approve_pressed,
            on_approve,
            on_skip,
            on_rerun,
            ..
        } = self;

        let id = command.id;
        let is_expanded = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let foldable = is_foldable(&command);
        let is_folded = foldable && !is_expanded();
        let hidden_count = command.lines.len().saturating_sub(FOLDED_LINES);
        let is_waiting = command.status == TerminalStatus::Waiting;
        let is_finished = is_finished_status(command.status);
        let is_empty = command.lines.is_empty();
        let is_empty_finished = is_finished && is_empty;
        let first_lines = first_lines_of(&command.lines);
        let later_lines = later_lines_of(&command.lines);
        let has_later_lines = !later_lines.is_empty();
        let shows_later_lines = has_later_lines && !is_folded;
        let kept_later_lines = use_hook(window, cx, || CopyValue::new(Vec::<&'static str>::new()));
        if has_later_lines {
            kept_later_lines.set(later_lines);
        }
        let drawn_later_lines = kept_later_lines.cloned();
        let toggle_label = fold_toggle_label_of(is_expanded(), hidden_count);
        let later_presence = use_presence(window, cx, shows_later_lines, motion);
        let approval_presence = use_presence(window, cx, is_waiting, motion);
        let status_key = status_key_of(&command);
        let copy_text = copy_text_of(&command);
        let copy_label = format!("Copy {} and its output", command.command);
        let rerun_label = format!("Run {} again", command.command);
        let toggle_fold = {
            let is_expanded = is_expanded.clone();
            move |_: ClickEvent| {
                let next = !is_expanded();
                is_expanded.set(next);
            }
        };
        let rerun = move |_: ClickEvent| {
            is_expanded.set(false);
            on_rerun.call(id);
        };
        div()
            .look(Look::new().flex().flex_col().px_3().py_2p5())
            .child(
                div()
                    .look(Look::new().flex().min_h_6().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .select_none(),
                            )
                            .data("aria-hidden", true)
                            .child("$"),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new().min_w_0().flex_1().truncate(),
                            ]))
                            .child(command.command),
                    )
                    .child(Swap::new().swap_key(status_key).content({
                        let command = command.clone();
                        move || command_status_of(&command)
                    }))
                    .child(CopyButton::new().text(copy_text).label(copy_label))
                    .when(is_finished, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground).size_6())
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label(rerun_label)
                                .on_click(rerun)
                                .child(RotateCcwIcon::new().look(Look::new().size_3p5())),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .children(OutputLines::new(first_lines).roots(window, cx))
                    .when(later_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().flex().flex_col().overflow_hidden(),
                                    later_presence.look(),
                                ]))
                                .children(OutputLines::new(drawn_later_lines).roots(window, cx))
                                .carried(later_presence),
                        )
                    })
                    .when(is_empty_finished, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .font_family(FONT),
                                )
                                .child("No output"),
                        )
                    })
                    .when(foldable, |parent| {
                        parent.child(
                            html::button()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mt_1()
                                        .w_fit()
                                        .cursor_pointer()
                                        .rounded(theme().radius_md)
                                        .font_family(FONT)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .hover(|look| look.text_color(theme().foreground))
                                        .focus_visible(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        }),
                                )
                                .aria_expanded(is_expanded())
                                .on_click(toggle_fold)
                                .child(
                                    Swap::new()
                                        .swap_key(toggle_label.clone())
                                        .content(move || toggle_label.clone()),
                                ),
                        )
                    })
                    .when(approval_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().m_neg_1().overflow_hidden().p_1(),
                                    approval_presence.look(),
                                ]))
                                .child(
                                    ApprovalBar::new(command.clone())
                                        .is_approve_pressed(is_approve_pressed)
                                        .on_approve(move |event| on_approve.call(event))
                                        .on_skip(move |event| on_skip.call(event)),
                                )
                                .carried(approval_presence),
                        )
                    }),
            )
    }
}

struct AgentTerminal {
    key: Key,
    commands: Vec<TerminalCommand>,
    agent_name: &'static str,
    series: SeriesSlot,
    cwd: &'static str,
    on_approve: EventHandler<&'static str>,
    on_skip: EventHandler<&'static str>,
    on_rerun: EventHandler<&'static str>,
    is_approve_pressed: bool,
}

component!(AgentTerminal);

impl AgentTerminal {
    #[track_caller]
    pub fn new(commands: Vec<TerminalCommand>, series: SeriesSlot) -> Self {
        Self {
            key: Key::here(),
            commands,
            agent_name: "",
            series,
            cwd: "",
            on_approve: Callback::new(|_| {}),
            on_skip: Callback::new(|_| {}),
            on_rerun: Callback::new(|_| {}),
            is_approve_pressed: false,
        }
    }

    pub fn agent_name(mut self, agent_name: &'static str) -> Self {
        self.agent_name = agent_name;
        self
    }

    pub fn cwd(mut self, cwd: &'static str) -> Self {
        self.cwd = cwd;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(&'static str) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_skip(mut self, on_skip: impl Fn(&'static str) + 'static) -> Self {
        self.on_skip = Callback::new(on_skip);
        self
    }

    pub fn on_rerun(mut self, on_rerun: impl Fn(&'static str) + 'static) -> Self {
        self.on_rerun = Callback::new(on_rerun);
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }
}

impl RenderOnce for AgentTerminal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            commands,
            agent_name,
            series,
            cwd,
            on_approve,
            on_skip,
            on_rerun,
            is_approve_pressed,
            ..
        } = self;

        let follow_options = FollowBottomOptions {
            tracks_pinned: true,
        };
        let follow = use_follow_bottom(window, cx, follow_options);
        let has_commands = !commands.is_empty();
        let chip_color = series_color_of(series);
        let label = format!("{agent_name} terminal");
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label(label)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_1())
                    .child(Chip::new().color(chip_color).child(agent_name))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(cwd),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .max_h_80()
                                    .overflow_y_scroll()
                                    .rounded(theme().radius_lg)
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.25))
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    })
                                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                            )
                            .role(Role::Log)
                            .aria_label("Commands and their output")
                            .tabindex(0)
                            .scroller(follow.container())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().py_1())
                                    .children(commands.into_iter().map(|command| {
                                        CommandBlock::new(command.clone())
                                            .key(command.id)
                                            .is_approve_pressed(is_approve_pressed)
                                            .on_approve({
                                                let on_approve = on_approve.clone();
                                                move |event| on_approve.call(event)
                                            })
                                            .on_skip({
                                                let on_skip = on_skip.clone();
                                                move |event| on_skip.call(event)
                                            })
                                            .on_rerun({
                                                let on_rerun = on_rerun.clone();
                                                move |event| on_rerun.call(event)
                                            })
                                    }))
                                    .when(!has_commands, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .px_3()
                                                        .py_2p5()
                                                        .font_family(FONT),
                                                )
                                                .child("Commands show here as the agent runs them"),
                                        )
                                    }),
                            )
                            .child(follow.probe()),
                    )
                    .when(!follow.is_pinned(), |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().absolute().right_2().bottom_2())
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_: ClickEvent| follow.jump_to_bottom())
                                .child(ChevronDownIcon::new())
                                .child("Latest output"),
                        )
                    }),
            )
    }
}

struct CommandSpec {
    command: &'static str,
    lines: &'static [&'static str],
    exit_code: i32,
    reason: Option<&'static str>,
}

const NPM_TEST: CommandSpec = CommandSpec {
    command: "npm test",
    exit_code: 1,
    lines: &[
        "> brightmoor-review@1.4.0 test",
        "> jest --ci",
        "",
        "FAIL src/pricing.test.ts",
        "  pricing > applies the Q3 list price to bulk lines",
        "    Expected: 17.9",
        "    Received: 18.4",
        "",
        "      42 |   const line = bulkLine('BM-2210', 400);",
        "    > 43 |   expect(priceOf(line, 'Q3')).toBe(17.9);",
        "      44 | });",
        "",
        "PASS src/invoices.test.ts",
        "PASS src/currency.test.ts",
        "PASS src/email.test.ts",
        "PASS src/vendors.test.ts",
        "PASS src/totals.test.ts",
        "",
        "Test Suites: 1 failed, 5 passed, 6 total",
        "Tests:       1 failed, 47 passed, 48 total",
        "Snapshots:   0 total",
        "Time:        3.12 s",
        "Ran all test suites.",
        "npm ERR! Test failed. See above for more details.",
    ],
    reason: None,
};

const GIT_DIFF: CommandSpec = CommandSpec {
    command: "git diff --stat",
    exit_code: 0,
    lines: &[
        " src/pricing.ts         | 14 +++++++-------",
        " src/pricing.test.ts    |  6 ++++--",
        " data/brightmoor-q3.csv | 42 ++++++++++++++++++++",
        " 3 files changed, 53 insertions(+), 9 deletions(-)",
    ],
    reason: None,
};

const CLEAR_CACHE: CommandSpec = CommandSpec {
    command: "rm -rf ./tmp/cache",
    exit_code: 0,
    lines: &[],
    reason: Some("Deletes 214 cached files. They are not in git, so this cannot be undone."),
};

const PRICING_TEST: CommandSpec = CommandSpec {
    command: "npm test -- pricing",
    exit_code: 0,
    lines: &[
        "> brightmoor-review@1.4.0 test",
        "> jest --ci pricing",
        "",
        "PASS src/pricing.test.ts",
        "",
        "Test Suites: 1 passed, 1 total",
        "Tests:       8 passed, 8 total",
        "Snapshots:   0 total",
        "Time:        0.94 s",
        "Ran all test suites matching /pricing/i.",
    ],
    reason: None,
};

fn spec_of(id: &str) -> Option<&'static CommandSpec> {
    match id {
        "test" => Some(&NPM_TEST),
        "diff" => Some(&GIT_DIFF),
        "cache" => Some(&CLEAR_CACHE),
        "retest" => Some(&PRICING_TEST),
        _ => None,
    }
}

fn line_count_of(id: &str) -> usize {
    let Some(spec) = spec_of(id) else {
        return 0;
    };
    spec.lines.len()
}

const CODER_NAME: &str = "Coder";

const CODER_SERIES: SeriesSlot = SeriesSlot::Five;

const LINES_PER_BATCH: usize = 3;

const BATCH_MS: u64 = 300;

const SETTLE_MS: u64 = 250;

const BATCH_STEP: f64 = BATCH_MS as f64;

const SETTLE_STEP: f64 = SETTLE_MS as f64;

const APPROVE_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Script,
    Hand,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct ShellState {
    commands: Vec<TerminalCommand>,
    scripted_id: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
enum ShellAction {
    Start(&'static str),
    Print {
        id: &'static str,
        count: usize,
        by: Source,
    },
    Exit {
        id: &'static str,
        by: Source,
    },
    Approve(&'static str),
    Skip(&'static str),
    Rerun(&'static str),
}

type ShellStep = SessionStep<ShellState, ShellAction>;

fn first_status_of(spec: &CommandSpec) -> TerminalStatus {
    if spec.reason.is_some() {
        return TerminalStatus::Waiting;
    }
    TerminalStatus::Running
}

fn command_in<'a>(state: &'a ShellState, id: &str) -> Option<&'a TerminalCommand> {
    state.commands.iter().find(|command| command.id == id)
}

fn with_command(state: &ShellState, next: TerminalCommand) -> ShellState {
    let mut commands = state.commands.clone();
    for command in &mut commands {
        if command.id == next.id {
            *command = next.clone();
        }
    }
    ShellState {
        commands,
        scripted_id: state.scripted_id,
    }
}

fn is_printed_by(state: &ShellState, id: &str, by: Source) -> bool {
    let is_scripted = state.scripted_id == Some(id);
    if by == Source::Script {
        return is_scripted;
    }
    !is_scripted
}

fn started(state: &ShellState, id: &'static str) -> ShellState {
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let is_known = command_in(state, id).is_some();
    if is_known {
        return state.clone();
    }
    let command = TerminalCommand {
        id,
        command: spec.command,
        status: first_status_of(spec),
        lines: Vec::new(),
        exit_code: None,
        reason: spec.reason,
    };
    let mut commands = state.commands.clone();
    commands.push(command);
    ShellState {
        commands,
        scripted_id: Some(id),
    }
}

fn printable_in<'a>(state: &'a ShellState, id: &str, by: Source) -> Option<&'a TerminalCommand> {
    let command = command_in(state, id)?;
    let is_running = command.status == TerminalStatus::Running;
    let is_theirs = is_printed_by(state, id, by);
    let is_printable = is_running && is_theirs;
    if !is_printable {
        return None;
    }
    Some(command)
}

fn printed(state: &ShellState, id: &str, count: usize, by: Source) -> ShellState {
    let Some(command) = printable_in(state, id, by) else {
        return state.clone();
    };
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let end = count.min(spec.lines.len());
    let lines = spec.lines[..end].to_vec();
    let next = TerminalCommand {
        lines,
        ..command.clone()
    };
    with_command(state, next)
}

fn scripted_after_exit(state: &ShellState, by: Source) -> Option<&'static str> {
    if by == Source::Script {
        return None;
    }
    state.scripted_id
}

fn exited(state: &ShellState, id: &str, by: Source) -> ShellState {
    let Some(command) = printable_in(state, id, by) else {
        return state.clone();
    };
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let done = TerminalCommand {
        status: TerminalStatus::Done,
        lines: spec.lines.to_vec(),
        exit_code: Some(spec.exit_code),
        ..command.clone()
    };
    let next = with_command(state, done);
    ShellState {
        scripted_id: scripted_after_exit(state, by),
        ..next
    }
}

fn is_waiting_command(command: Option<&TerminalCommand>) -> bool {
    let Some(command) = command else {
        return false;
    };
    command.status == TerminalStatus::Waiting
}

fn approved(state: &ShellState, id: &str) -> ShellState {
    let command = command_in(state, id);
    if !is_waiting_command(command) {
        return state.clone();
    }
    let Some(command) = command else {
        return state.clone();
    };
    let next = TerminalCommand {
        status: TerminalStatus::Running,
        ..command.clone()
    };
    with_command(state, next)
}

fn scripted_after_skip(state: &ShellState, id: &str) -> Option<&'static str> {
    if state.scripted_id == Some(id) {
        return None;
    }
    state.scripted_id
}

fn skipped(state: &ShellState, id: &str) -> ShellState {
    let command = command_in(state, id);
    if !is_waiting_command(command) {
        return state.clone();
    }
    let Some(command) = command else {
        return state.clone();
    };
    let next = TerminalCommand {
        status: TerminalStatus::Skipped,
        ..command.clone()
    };
    let next_state = with_command(state, next);
    ShellState {
        scripted_id: scripted_after_skip(state, id),
        ..next_state
    }
}

fn rerun(state: &ShellState, id: &str) -> ShellState {
    let Some(command) = command_in(state, id) else {
        return state.clone();
    };
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    if !is_finished_status(command.status) {
        return state.clone();
    }
    let again = TerminalCommand {
        status: first_status_of(spec),
        lines: Vec::new(),
        exit_code: None,
        ..command.clone()
    };
    with_command(state, again)
}

fn reducer(state: &ShellState, action: &ShellAction) -> ShellState {
    match *action {
        ShellAction::Start(id) => started(state, id),
        ShellAction::Print { id, count, by } => printed(state, id, count, by),
        ShellAction::Exit { id, by } => exited(state, id, by),
        ShellAction::Approve(id) => approved(state, id),
        ShellAction::Skip(id) => skipped(state, id),
        ShellAction::Rerun(id) => rerun(state, id),
    }
}

fn batch_ends_of(line_count: usize) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut end = LINES_PER_BATCH;
    while end < line_count {
        ends.push(end);
        end += LINES_PER_BATCH;
    }
    if line_count > 0 {
        ends.push(line_count);
    }
    ends
}

fn print_step(id: &'static str, count: usize) -> ShellStep {
    let action = ShellAction::Print {
        id,
        count,
        by: Source::Script,
    };
    SessionStep::new(BATCH_STEP, action)
}

fn scripted_run(id: &'static str, start_after: f64) -> Vec<ShellStep> {
    let mut steps = vec![SessionStep::new(start_after, ShellAction::Start(id))];
    let ends = batch_ends_of(line_count_of(id));
    for count in ends {
        steps.push(print_step(id, count));
    }
    let exit = ShellAction::Exit {
        id,
        by: Source::Script,
    };
    steps.push(SessionStep::new(SETTLE_STEP, exit));
    steps
}

fn is_cache_decided(state: &ShellState) -> bool {
    let command = command_in(state, "cache");
    let is_asked = command.is_some();
    let is_waiting = is_waiting_command(command);
    is_asked && !is_waiting
}

fn script() -> Vec<ShellStep> {
    let approve = SessionStep::new(APPROVE_AFTER_MS, ShellAction::Approve("cache"))
        .by(StepBy::Person)
        .press("run")
        .answered_when(is_cache_decided);
    let cache_exit = ShellAction::Exit {
        id: "cache",
        by: Source::Script,
    };
    let mut steps = scripted_run("test", 700.0);
    steps.extend(scripted_run("diff", 300.0));
    steps.push(SessionStep::new(500.0, ShellAction::Start("cache")));
    steps.push(approve);
    steps.push(SessionStep::new(700.0, cache_exit));
    steps.extend(scripted_run("retest", 400.0));
    steps
}

fn session_config() -> SessionConfig<ShellState, ShellAction> {
    let steps = script();
    let initial = ShellState::default();
    let resting = resting_of(initial.clone(), &steps, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, initial, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(commands: &[TerminalCommand]) -> String {
    let Some(last) = commands.last() else {
        return String::new();
    };
    if last.status == TerminalStatus::Waiting {
        return format!("{} needs your approval", last.command);
    }
    if last.status == TerminalStatus::Skipped {
        return format!("Skipped {}", last.command);
    }
    if last.status == TerminalStatus::Running {
        return format!("Running {}", last.command);
    }
    let code = last.exit_code.unwrap_or(0);
    format!("{} exited with code {code}", last.command)
}

fn is_settled_of(commands: &[TerminalCommand]) -> bool {
    commands
        .iter()
        .all(|command| is_finished_status(command.status))
}

fn needs_approval(id: &str) -> bool {
    let Some(spec) = spec_of(id) else {
        return false;
    };
    spec.reason.is_some()
}

pub struct Run04 {
    key: Key,
}

component!(Run04);
ndekoui_gpui::default_new!(Run04);

#[allow(dead_code)]
impl Run04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let announcement = announcement_of(&state.commands);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_settled = is_settled_of(&state.commands);
        let is_over = session.is_finished() && is_settled;
        let can_replay = is_over && !is_autoplaying;
        let is_approve_pressed = session.pressed() == Some("run");
        let scripted_id = state.scripted_id;
        let stream = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |id: &'static str| {
                let Some(spec) = spec_of(id) else {
                    return;
                };
                let ends = batch_ends_of(spec.lines.len());
                for (index, count) in ends.iter().copied().enumerate() {
                    let batch_number = index + 1;
                    let print_delay = BATCH_MS * batch_number as u64;
                    let print = ShellAction::Print {
                        id,
                        count,
                        by: Source::Hand,
                    };
                    timeouts.schedule(
                        {
                            let session = session.clone();
                            move || session.act(print)
                        },
                        print_delay,
                    );
                }
                let print_time = BATCH_MS * ends.len() as u64;
                let exit_delay = print_time + SETTLE_MS;
                let exit = ShellAction::Exit {
                    id,
                    by: Source::Hand,
                };
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(exit)
                    },
                    exit_delay,
                );
            }
        };
        let approve = {
            let session = session.clone();
            let stream = stream.clone();
            move |id: &'static str| {
                let is_scripted = scripted_id == Some(id);
                session.act(ShellAction::Approve(id));
                if !is_scripted {
                    stream(id);
                }
            }
        };
        let rerun_command = {
            let session = session.clone();
            move |id: &'static str| {
                session.act(ShellAction::Rerun(id));
                if !needs_approval(id) {
                    stream(id);
                }
            }
        };
        let replay = {
            let session = session.clone();
            move |()| {
                timeouts.clear_all();
                session.restart();
            }
        };
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(26.5))
                    .w_full()
                    .max_w(rems(40.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    AgentTerminal::new(state.commands.clone(), CODER_SERIES)
                        .agent_name(CODER_NAME)
                        .cwd("~/work/brightmoor-review")
                        .on_approve(approve)
                        .on_skip({
                            let session = session.clone();
                            move |id: &'static str| session.act(ShellAction::Skip(id))
                        })
                        .on_rerun(rerun_command)
                        .is_approve_pressed(is_approve_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay(replay)),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}
