use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpIcon, CircleCheckIcon, EyeIcon, GitPullRequestIcon, ListChecksIcon, ListCollapseIcon,
    TriangleAlertIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{rise_presence_of, row_presence_of, spring_of};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chip::Chip;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;

use super::parts::list_keys::{ListKey, ListKeys};
use super::parts::marked::{Marked, includes_query};
use super::parts::option_list::{active_id_of, wrapped_index_of};
use super::parts::use_active_row::use_active_row_in_view;

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .relative()
        .flex()
        .items_center()
        .gap_1()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .svg_default(|look| look.size_3p5())
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .min_h_11()
        .cursor_default()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1p5()
        .transition(Moves::COLORS, 100, Curve::Default)
}

fn field_look() -> Look {
    Look::new()
        .h_8()
        .w_full()
        .min_w_0()
        .bg(transparent_black())
        .px_2()
        .text_base()
        .line_height(rems(1.5))
        .md(|look| look.text_size(px(13.0)))
}

fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_5()
        .items_center()
        .gap_1()
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
}

fn missing_hint_look() -> Look {
    Look::new()
        .text_color(theme().warning_foreground)
        .flex()
        .h_5()
        .items_center()
        .gap_1p5()
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
}

const START_VALUE: &str = "/";

const MAX_SENT: usize = 2;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[derive(Clone, Copy, PartialEq)]
enum CommandIcon {
    ListChecks,
    Eye,
    ListCollapse,
    CircleCheck,
    GitPullRequest,
}

#[derive(Clone, Copy, PartialEq)]
struct SlashCommand {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    argument: &'static str,
    is_argument_required: bool,
    icon: CommandIcon,
    result: &'static str,
}

#[derive(Clone, PartialEq)]
struct SlashMessage {
    command: Option<SlashCommand>,
    argument: String,
}

#[derive(Clone, PartialEq)]
struct SentEntry {
    id: u64,
    command: SlashCommand,
    argument: String,
}

#[derive(Clone, Copy, PartialEq)]
enum DemoPress {
    Key(ListKey),
    Send,
}

const COMMANDS: [SlashCommand; 5] = [
    SlashCommand {
        id: "plan",
        name: "plan",
        description: "Write a plan before changing anything",
        argument: "what to plan",
        is_argument_required: true,
        icon: CommandIcon::ListChecks,
        result: "Plan ready, 4 steps",
    },
    SlashCommand {
        id: "review",
        name: "review",
        description: "Read the changes and list what to fix",
        argument: "a file or a pull request",
        is_argument_required: false,
        icon: CommandIcon::Eye,
        result: "3 things to fix",
    },
    SlashCommand {
        id: "compact",
        name: "compact",
        description: "Summarize the conversation to free up room",
        argument: "what to keep",
        is_argument_required: false,
        icon: CommandIcon::ListCollapse,
        result: "Conversation compacted",
    },
    SlashCommand {
        id: "test",
        name: "test",
        description: "Run the tests for what changed",
        argument: "a path or a name",
        is_argument_required: false,
        icon: CommandIcon::CircleCheck,
        result: "24 tests passed",
    },
    SlashCommand {
        id: "pr",
        name: "pr",
        description: "Open a pull request from this branch",
        argument: "a title",
        is_argument_required: false,
        icon: CommandIcon::GitPullRequest,
        result: "Draft pull request opened",
    },
];

#[derive(Clone, PartialEq)]
struct ComposerActions {
    pick_highlighted: Callback<()>,
    send: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
struct SlashComposerHandle {
    actions: CopyValue<Option<ComposerActions>>,
}

impl SlashComposerHandle {
    fn pick_highlighted(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick_highlighted.call(());
    }

    fn send(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.send.call(());
    }
}

#[track_caller]
fn use_composer_handle(window: &mut Window, cx: &mut App) -> SlashComposerHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    SlashComposerHandle { actions }
}

fn icon_of(icon: CommandIcon) -> AnyElement {
    match icon {
        CommandIcon::ListChecks => ListChecksIcon::new().into_any_element(),
        CommandIcon::Eye => EyeIcon::new().into_any_element(),
        CommandIcon::ListCollapse => ListCollapseIcon::new().into_any_element(),
        CommandIcon::CircleCheck => CircleCheckIcon::new().into_any_element(),
        CommandIcon::GitPullRequest => GitPullRequestIcon::new().into_any_element(),
    }
}

fn query_of(command: Option<SlashCommand>, value: &str) -> Option<String> {
    if command.is_some() {
        return None;
    }
    let rest = value.strip_prefix('/')?;
    let has_space = value.chars().any(char::is_whitespace);
    if has_space {
        return None;
    }
    Some(rest.to_string())
}

fn argument_label_of(command: SlashCommand) -> String {
    let argument = command.argument;
    if command.is_argument_required {
        return format!("<{argument}>");
    }
    format!("[{argument}]")
}

fn is_word_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn typed_command_of(value: &str) -> Option<(SlashCommand, String)> {
    let after_slash = value.strip_prefix('/')?;
    let word_end = after_slash.find(|character: char| !is_word_character(character))?;
    if word_end == 0 {
        return None;
    }
    let name = &after_slash[..word_end];
    let mut after_word = after_slash[word_end..].chars();
    let space = after_word.next()?;
    if !space.is_whitespace() {
        return None;
    }
    let rest = after_word.as_str().to_string();
    let mut commands = COMMANDS.iter();
    let command = commands.find(|entry| entry.name == name)?;
    Some((*command, rest))
}

fn active_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().bg(theme().foreground.opacity(0.05));
    }
    Look::new()
}

fn command_matches_of(query: Option<&str>) -> Vec<SlashCommand> {
    let Some(query) = query else {
        return Vec::new();
    };
    let found = COMMANDS
        .iter()
        .filter(|entry| includes_query(entry.name, query));
    found.copied().collect()
}

fn matches_of(command: Option<SlashCommand>, value: &str) -> Vec<SlashCommand> {
    let query = query_of(command, value);
    command_matches_of(query.as_deref())
}

fn ids_of(commands: &[SlashCommand]) -> Vec<String> {
    let ids = commands.iter().map(|entry| entry.id.to_string());
    ids.collect()
}

fn active_of(matches: &[SlashCommand], highlighted: Option<&'static str>) -> Option<String> {
    let ids = ids_of(matches);
    active_id_of(&ids, highlighted)
}

fn active_descendant_of(is_open: bool, prefix: &str, active_id: Option<&str>) -> Option<String> {
    if !is_open {
        return None;
    }
    let id = active_id?;
    Some(format!("{prefix}-{id}"))
}

fn placeholder_tone_of(shows_argument_hint: bool) -> Look {
    if shows_argument_hint {
        return Look::new().placeholder(|look| look.text_color(transparent_black()));
    }
    Look::new().placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
}

fn placeholder_of(command: Option<SlashCommand>) -> &'static str {
    let Some(command) = command else {
        return "Ask something, or type / for commands";
    };
    command.argument
}

fn send_label_of(has_content: bool) -> &'static str {
    if has_content {
        return "Send";
    }
    "Send, write something first"
}

fn results_message_of(is_open: bool, count: usize, is_demonstrating: bool) -> String {
    let is_quiet = !is_open || is_demonstrating;
    if is_quiet {
        return String::new();
    }
    if count == 1 {
        return "1 command".to_string();
    }
    format!("{count} commands")
}

fn start_scale_of(is_reduced: bool) -> f64 {
    if is_reduced {
        return 1.0;
    }
    0.86
}

fn token_motion_of(glide: Transition, start_scale: f64) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            scale: Some(start_scale),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            scale: Some(start_scale),
            ..Target::NONE
        },
        transition: glide,
        delay: 0.0,
        exit_transition: glide,
        exit_delay: 0.0,
    }
}

fn list_key_of(pressed: Option<DemoPress>) -> Option<ListKey> {
    let Some(DemoPress::Key(key)) = pressed else {
        return None;
    };
    Some(key)
}

struct CommandRow {
    key: Key,
    command: SlashCommand,
    query: String,
    option_id: String,
    is_active: bool,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<SlashCommand>,
}

component!(CommandRow);

impl CommandRow {
    #[track_caller]
    pub fn new(command: SlashCommand) -> Self {
        Self {
            key: Key::here(),
            command,
            query: String::new(),
            option_id: String::new(),
            is_active: false,
            on_hover: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn option_id(mut self, option_id: impl Into<String>) -> Self {
        self.option_id = option_id.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(&'static str) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(SlashCommand) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for CommandRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            command,
            query,
            option_id,
            is_active,
            on_hover,
            on_pick,
            ..
        } = self;

        let looks = cn([row_look(), active_tone_of(is_active)]);
        let tile_looks = cn([tile_look(), Look::new().size_7().rounded(theme().radius_md)]);
        html::tag()
            .look(looks)
            .role(Role::ListBoxOption)
            .aria_selected(is_active)
            .on_mouse_move({
                let command = command.clone();
                move |_| on_hover.call(command.id)
            })
            .on_click({
                let command = command.clone();
                move |_| on_pick.call(command)
            })
            .child(div().look(tile_looks).child(icon_of(command.icon)))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        html::sentence()
                            .look(Look::new().truncate().font_family(MONO).text_size(px(13.0)))
                            .child(
                                html::inline()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("/")
                                    .child(
                                        Marked::new().text(command.name.to_string()).query(query),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(argument_label_of(command)),
                            ),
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
                            .child(command.description),
                    ),
            )
            .carried(page::shaken(&option_id))
    }
}

struct CommandList {
    key: Key,
    matches: Vec<SlashCommand>,
    query: String,
    list_id: String,
    active_id: Option<String>,
    option_prefix: String,
    pressed_key: Option<ListKey>,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<SlashCommand>,
}

component!(CommandList);

impl CommandList {
    #[track_caller]
    pub fn new(matches: Vec<SlashCommand>) -> Self {
        Self {
            key: Key::here(),
            matches,
            query: String::new(),
            list_id: String::new(),
            active_id: None,
            option_prefix: String::new(),
            pressed_key: None,
            on_hover: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = list_id.into();
        self
    }

    pub fn active_id(mut self, active_id: impl Into<String>) -> Self {
        self.active_id = Some(active_id.into());
        self
    }

    pub fn option_prefix(mut self, option_prefix: impl Into<String>) -> Self {
        self.option_prefix = option_prefix.into();
        self
    }

    pub fn pressed_key(mut self, pressed_key: ListKey) -> Self {
        self.pressed_key = Some(pressed_key);
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(&'static str) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(SlashCommand) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for CommandList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            matches,
            query,
            list_id,
            active_id,
            option_prefix,
            pressed_key,
            on_hover,
            on_pick,
            ..
        } = self;

        let is_empty = matches.is_empty();
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .max_h_72()
                            .flex_col()
                            .overflow_y_scroll()
                            .p_1(),
                    )
                    .role(Role::ListBox)
                    .aria_label("Commands")
                    .on_mouse_down(move |_: ClickEvent| prevent_default())
                    .when(
                        is_empty,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_2()
                                                .py_6()
                                                .text_center()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            format!(
                                                "No command starts with “{query}”. Keep typing, or press Escape."
                                            ),
                                        ),
                                )
                        },
                    )
                    .children(
                        matches
                            .into_iter()
                            .map(|command| {
                                CommandRow::new(command)
                                    .key(command.id)
                                    .query(query.clone())
                                    .option_id(format!("{option_prefix}-{}", command.id))
                                    .is_active(active_id.as_deref() == Some(command.id))
                                    .on_hover({
                                        let on_hover = on_hover.clone();
                                        move |event| on_hover.call(event)
                                    })
                                    .on_pick({
                                        let on_pick = on_pick.clone();
                                        move |event| on_pick.call(event)
                                    })
                            }),
                    )
                    .carried(page::shaken(&list_id)),
            )
            .child(
                ListKeys::new()
                    .look(Look::new().bg(theme().foreground.opacity(0.03)).px_3().py_2())
                    .when_some(pressed_key, |parent, pressed| parent.pressed(pressed))
                    .enter_label("inserts"),
            )
    }
}

struct CommandToken {
    key: Key,
    command: SlashCommand,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CommandToken);

impl CommandToken {
    #[track_caller]
    pub fn new(command: SlashCommand, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            command,
            presence,
            motion,
        }
    }
}

impl RenderOnce for CommandToken {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            command,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Chip::new()
                    .look(
                        Look::new()
                            .h_6()
                            .px_2()
                            .font_family(MONO)
                            .text_size(px(13.0)),
                    )
                    .color(theme().primary)
                    .child(format!("/{}", command.name)),
            )
            .carried(presence)
    }
}

struct MissingHint {
    key: Key,
    command: SlashCommand,
}

component!(MissingHint);

impl MissingHint {
    #[track_caller]
    pub fn new(command: SlashCommand) -> Self {
        Self {
            key: Key::here(),
            command,
        }
    }
}

impl RenderOnce for MissingHint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { command, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let mark = use_id(window, cx);
        let shake_name = format!("ndekoui-shake={mark}");
        use_effect(window, cx, move || {
            if *should_reduce_motion.peek() {
                return;
            }
            page::shake(&format!("[data-ndekoui-shake=\"{mark}\"]"));
        });
        html::tag()
            .look(missing_hint_look())
            .child(TriangleAlertIcon::new().look(Look::new().size_3p5()))
            .child(format!("/{} needs {}", command.name, command.argument))
            .carried(page::shaken(shake_name))
    }
}

struct SlashHint {
    key: Key,
    command: Option<SlashCommand>,
    is_missing: bool,
    nudges: u32,
}

roots!(SlashHint);

impl SlashHint {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            command: None,
            is_missing: false,
            nudges: 0,
        }
    }

    pub fn command(mut self, command: SlashCommand) -> Self {
        self.command = Some(command);
        self
    }

    pub fn is_missing(mut self, is_missing: bool) -> Self {
        self.is_missing = is_missing;
        self
    }

    pub fn nudges(mut self, nudges: u32) -> Self {
        self.nudges = nudges;
        self
    }
}

impl RenderRoots for SlashHint {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            command,
            is_missing,
            nudges,
            ..
        } = self;

        let Some(chosen) = command else {
            return Roots::new().child(
                div()
                    .look(hint_look())
                    .child(Kbd::new().child("/"))
                    .child(" opens the commands, ")
                    .child(Kbd::new().child("Enter"))
                    .child(" sends"),
            );
        };
        if is_missing {
            return Roots::new().children(
                [nudges]
                    .into_iter()
                    .map(|nudge| MissingHint::new(chosen).key(nudge.to_string())),
            );
        }
        Roots::new().child(
            div()
                .look(hint_look())
                .child(Kbd::new().child("Enter"))
                .child(" sends, ")
                .child(Kbd::new().child("Backspace"))
                .child(" takes the command back"),
        )
    }
}

struct SlashComposer {
    key: Key,
    value: Signal<String>,
    command: Signal<Option<SlashCommand>>,
    shows_unfocused: bool,
    on_send: EventHandler<SlashMessage>,
    handle: SlashComposerHandle,
    pressed_key: Option<ListKey>,
    is_send_pressed: bool,
}

component!(SlashComposer);

impl SlashComposer {
    #[track_caller]
    pub fn new(
        value: Signal<String>,
        command: Signal<Option<SlashCommand>>,
        handle: SlashComposerHandle,
    ) -> Self {
        Self {
            key: Key::here(),
            value,
            command,
            shows_unfocused: false,
            on_send: Callback::new(|_| {}),
            handle,
            pressed_key: None,
            is_send_pressed: false,
        }
    }

    pub fn shows_unfocused(mut self, shows_unfocused: bool) -> Self {
        self.shows_unfocused = shows_unfocused;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(SlashMessage) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn pressed_key(mut self, pressed_key: ListKey) -> Self {
        self.pressed_key = Some(pressed_key);
        self
    }

    pub fn is_send_pressed(mut self, is_send_pressed: bool) -> Self {
        self.is_send_pressed = is_send_pressed;
        self
    }
}

impl RenderOnce for SlashComposer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            command,
            shows_unfocused,
            on_send,
            handle,
            pressed_key,
            is_send_pressed,
            ..
        } = self;

        let value = value;
        let command = command;
        let is_focused = use_signal(window, cx, || false);
        let highlighted_id = use_signal(window, cx, || None::<&'static str>);
        let is_dismissed = use_signal(window, cx, || false);
        let nudges = use_signal(window, cx, || 0u32);
        let notice = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let rise_motion = rise_presence_of(reduce);
        let glide = spring_of(reduce);
        let start_scale = start_scale_of(reduce);
        let token_motion = token_motion_of(glide, start_scale);
        let list_id = use_id(window, cx);
        let option_prefix = use_id(window, cx);
        let current_value = value.cloned();
        let chosen = command.cloned();
        let query = query_of(chosen, &current_value);
        let is_searching = query.is_some();
        let is_showing = is_focused() || shows_unfocused;
        let is_kept = !is_dismissed();
        let is_searching_and_kept = is_searching && is_kept;
        let is_open = is_searching_and_kept && is_showing;
        let current_matches = {
            let command = command.clone();
            let value = value.clone();
            move || matches_of(command.cloned(), &value.read())
        };
        let current_active = {
            let current_matches = current_matches.clone();
            let highlighted_id = highlighted_id.clone();
            move || active_of(&current_matches(), highlighted_id.cloned())
        };
        let matches = current_matches();
        let active_id = current_active();
        let active_descendant = active_descendant_of(is_open, &option_prefix, active_id.as_deref());
        let has_argument = !current_value.trim().is_empty();
        let has_command = chosen.is_some();
        let has_content = has_command || has_argument;
        let is_value_empty = current_value.is_empty();
        let shows_argument_hint = has_command && is_value_empty;
        let is_required = chosen.is_some_and(|entry| entry.is_argument_required);
        let is_missing = is_required && !has_argument;
        let results_message = results_message_of(is_open, matches.len(), shows_unfocused);
        let notice_text = notice.cloned();
        let spoken_notice = spoken_unless(shows_unfocused, &notice_text).to_string();
        use_active_row_in_view(window, cx, &list_id, active_descendant.clone());

        let move_by = {
            let current_active = current_active.clone();
            let current_matches = current_matches.clone();
            let highlighted_id = highlighted_id.clone();
            move |step: isize| {
                let found = current_matches();
                let ids = ids_of(&found);
                let active = current_active();
                let current = ids.iter().position(|id| Some(id) == active.as_ref());
                let Some(next) = wrapped_index_of(current, step, ids.len()) else {
                    return;
                };
                let Some(entry) = found.get(next) else {
                    return;
                };
                highlighted_id.set(Some(entry.id));
            }
        };
        let pick = {
            let command = command.clone();
            let highlighted_id = highlighted_id.clone();
            let is_dismissed = is_dismissed.clone();
            let notice = notice.clone();
            let value = value.clone();
            move |picked: SlashCommand| {
                command.set(Some(picked));
                value.set(String::new());
                highlighted_id.set(None);
                is_dismissed.set(false);
                notice.set(format!(
                    "/{} chosen, {} comes next",
                    picked.name, picked.argument
                ));
            }
        };
        let pick_highlighted = {
            let pick = pick.clone();
            move || {
                let found = current_matches();
                let active = current_active();
                let mut entries = found.iter();
                let picked = entries.find(|entry| Some(entry.id) == active.as_deref());
                if let Some(picked) = picked.copied() {
                    pick(picked);
                }
            }
        };
        let send = {
            let chosen = chosen.clone();
            let command = command.clone();
            let has_content = has_content.clone();
            let is_missing = is_missing.clone();
            let notice = notice.clone();
            let nudges = nudges.clone();
            let value = value.clone();
            move || {
                if !has_content {
                    return;
                }
                if is_missing {
                    nudges.with_mut(|count| *count += 1);
                    if let Some(chosen) = chosen {
                        notice.set(format!("/{} needs {}", chosen.name, chosen.argument));
                    }
                    return;
                }
                let typed = value.cloned();
                let argument = typed.trim().to_string();
                on_send.call(SlashMessage {
                    command: chosen,
                    argument,
                });
                command.set(None);
                value.set(String::new());
                notice.set("Sent".to_string());
            }
        };
        let pick_callback = use_callback(window, cx, {
            let pick_highlighted = pick_highlighted.clone();
            move |()| pick_highlighted()
        });
        let send_callback = use_callback(window, cx, {
            let send = send.clone();
            move |()| send()
        });
        let kept = handle.actions;
        kept.set(Some(ComposerActions {
            pick_highlighted: pick_callback,
            send: send_callback,
        }));
        let take_command_back = {
            let chosen = chosen.clone();
            let command = command.clone();
            let is_dismissed = is_dismissed.clone();
            let value = value.clone();
            move || {
                let Some(chosen) = chosen else {
                    return;
                };
                command.set(None);
                value.set(format!("/{}", chosen.name));
                is_dismissed.set(false);
                notice.set(format!("/{} taken back", chosen.name));
            }
        };
        let change_value = {
            let has_command = has_command.clone();
            let is_dismissed = is_dismissed.clone();
            move |event: FormEvent| {
                let next = event.value();
                is_dismissed.set(false);
                if has_command {
                    value.set(next);
                    return;
                }
                let Some((typed_command, rest)) = typed_command_of(&next) else {
                    value.set(next);
                    return;
                };
                command.set(Some(typed_command));
                value.set(rest);
            }
        };
        let handle_keys = {
            let is_open = is_open.clone();
            let send = send.clone();
            move |event: KeyDownEvent| {
                if html::is_composing(&event) {
                    return;
                }
                let key = html::key_of(&event);
                if is_open {
                    let is_shift_held = event.keystroke.modifiers.shift;
                    let picks_with_tab = key == WebKey::Tab && !is_shift_held;
                    let picks_with_enter = key == WebKey::Enter;
                    if key == WebKey::ArrowDown {
                        prevent_default();
                        move_by(1);
                        return;
                    }
                    if key == WebKey::ArrowUp {
                        prevent_default();
                        move_by(-1);
                        return;
                    }
                    if picks_with_enter || picks_with_tab {
                        prevent_default();
                        pick_highlighted();
                        return;
                    }
                    if key == WebKey::Escape {
                        prevent_default();
                        is_dismissed.set(true);
                        return;
                    }
                }
                if key == WebKey::Enter {
                    prevent_default();
                    send();
                    return;
                }
                let is_backspace = key == WebKey::Backspace;
                let can_take_back = is_backspace && is_value_empty && has_command;
                if can_take_back {
                    prevent_default();
                    take_command_back();
                }
            }
        };
        let tokens: Vec<SlashCommand> = chosen.into_iter().collect();
        let token_list = use_presence_list(
            window,
            cx,
            &tokens,
            |entry: &SlashCommand| entry.id,
            PresenceMode::Sync,
        );
        let token_rows = token_list.rows();
        let list_presence = use_presence(window, cx, is_open, rise_motion);
        let field_looks = cn([field_look(), placeholder_tone_of(shows_argument_hint)]);
        let send_look = pressed_solid_of(is_send_pressed);
        let hint_argument = chosen.map(|entry| entry.argument).unwrap_or_default();
        let query_text = query.unwrap_or_default();

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(shell_look())
                            .child(
                                AnimatedSize::new()
                                    .look(Look::new().flex_shrink_0())
                                    .r#as(AnimatedSizeAs::Span)
                                    .axis(SizeAxis::Width)
                                    .children(token_rows.into_iter().map(|row| {
                                        CommandToken::new(row.item, row.presence, token_motion)
                                            .key(row.key)
                                    })),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative().min_w_0().flex_1())
                                    .child(
                                        html::input()
                                            .look(field_looks)
                                            .r#type("text")
                                            .role(Role::ComboBox)
                                            .value(current_value)
                                            .on_input(change_value)
                                            .on_key_down(handle_keys)
                                            .on_focus({
                                                let is_focused = is_focused.clone();
                                                move |_| is_focused.set(true)
                                            })
                                            .on_blur(move |_| is_focused.set(false))
                                            .aria_label("Message")
                                            .aria_expanded(is_open)
                                            .placeholder(placeholder_of(chosen)),
                                    )
                                    .when(shows_argument_hint, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .pointer_events_none()
                                                        .absolute()
                                                        .top_0()
                                                        .bottom_0()
                                                        .left_2()
                                                        .flex()
                                                        .items_center()
                                                        .transition(
                                                            Moves::OPACITY,
                                                            200,
                                                            Curve::Default,
                                                        )
                                                        .transition_delay(150)
                                                        .starting(|look| look.opacity(0.0)),
                                                )
                                                .data("aria-hidden", true)
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .bg(theme().primary.opacity(0.2))
                                                                .rounded(px(4.0))
                                                                .px_1()
                                                                .text_base()
                                                                .line_height(rems(1.5))
                                                                .md(|look| {
                                                                    look.text_size(px(13.0))
                                                                }),
                                                        )
                                                        .child(hint_argument),
                                                ),
                                        )
                                    }),
                            )
                            .child(
                                Button::new()
                                    .look(send_look)
                                    .r#type("button")
                                    .size(ButtonSize::Icon)
                                    .aria_label(send_label_of(has_content))
                                    .disabled(!has_content)
                                    .focusable_when_disabled(true)
                                    .on_click(move |_| send())
                                    .child(ArrowUpIcon::new()),
                            ),
                    )
                    .children(
                        SlashHint::new()
                            .when_some(chosen, |parent, command| parent.command(command))
                            .is_missing(is_missing)
                            .nudges(nudges())
                            .roots(window, cx),
                    ),
            )
            .when(list_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(list_presence.look())
                        .child(
                            CommandList::new(matches)
                                .query(query_text)
                                .list_id(list_id.clone())
                                .when_some(active_id, |parent, active_id| {
                                    parent.active_id(active_id)
                                })
                                .option_prefix(option_prefix)
                                .when_some(pressed_key, |parent, pressed_key| {
                                    parent.pressed_key(pressed_key)
                                })
                                .on_hover(move |id: &'static str| highlighted_id.set(Some(id)))
                                .on_pick(move |picked: SlashCommand| pick(picked)),
                        )
                        .carried(list_presence),
                )
            })
            .child(LiveRegion::new().message(results_message))
            .child(LiveRegion::new().message(spoken_notice))
    }
}

struct SentRow {
    key: Key,
    entry: SentEntry,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SentRow);

impl SentRow {
    #[track_caller]
    pub fn new(entry: SentEntry, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SentRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .px_1()
                            .py_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        DrawnCheck::new()
                            .tone(DrawnCheckTone::Success)
                            .entrance(DrawnCheckEntrance::Draw),
                    )
                    .child(
                        html::sentence()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .font_family(MONO)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(format!("/{}", entry.command.name)),
                            )
                            .child(" ")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(entry.argument.clone()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0(),
                            )
                            .child(entry.command.result),
                    ),
            )
            .carried(presence)
    }
}

struct SentList {
    key: Key,
    entries: Vec<SentEntry>,
}

component!(SentList);

impl SentList {
    #[track_caller]
    pub fn new(entries: Vec<SentEntry>) -> Self {
        Self {
            key: Key::here(),
            entries,
        }
    }
}

impl RenderOnce for SentList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { entries, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(
            window,
            cx,
            &entries,
            |entry: &SentEntry| entry.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(Look::new().flex().min_h(rems(4.5)).flex_col())
            .role(Role::List)
            .aria_label("Sent commands")
            .children(
                rows.into_iter()
                    .map(|row| SentRow::new(row.item, row.presence, motion).key(row.key)),
            )
    }
}

pub struct Prompt13 {
    key: Key,
}

component!(Prompt13);
ndekoui_gpui::default_new!(Prompt13);

#[allow(dead_code)]
impl Prompt13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = use_signal(window, cx, || START_VALUE.to_string());
        let command = use_signal(window, cx, || None::<SlashCommand>);
        let sent = use_signal(window, cx, Vec::<SentEntry>::new);
        let next_sent_id = use_hook(window, cx, || CopyValue::new(0u64));
        let composer = use_composer_handle(window, cx);
        let (pressed, press) = use_press::<DemoPress>(window, cx);
        let pressed_now = pressed.cloned();
        let pressed_key = list_key_of(pressed_now);
        let is_send_pressed = pressed_now == Some(DemoPress::Send);
        let note_sent = {
            let sent = sent.clone();
            move |message: SlashMessage| {
                let Some(sent_command) = message.command else {
                    return;
                };
                next_sent_id.with_mut(|id| *id += 1);
                let entry = SentEntry {
                    id: next_sent_id.cloned(),
                    command: sent_command,
                    argument: message.argument,
                };
                sent.with_mut(|current| {
                    current.push(entry);
                    let extra = current.len().saturating_sub(MAX_SENT);
                    current.drain(..extra);
                });
            }
        };
        let first_typing = TypingOptions {
            start_after: 1500.0,
            character_ms: 150.0,
        };
        let argument_typing = TypingOptions {
            start_after: 1200.0,
            character_ms: 65.0,
        };
        let second_typing = TypingOptions {
            start_after: 1800.0,
            character_ms: 150.0,
        };
        let mut steps = typing_steps(
            "te",
            {
                let value = value.clone();
                move |typed: String| value.set(format!("/{typed}"))
            },
            first_typing,
        );
        steps.extend([
            AutoplayStep::new(1000.0, {
                let press = press.clone();
                move || press.call(DemoPress::Key(ListKey::Enter))
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.pick_highlighted()
            }),
        ]);
        steps.extend(typing_steps(
            "checkout flow",
            {
                let value = value.clone();
                move |typed: String| value.set(typed)
            },
            argument_typing,
        ));
        steps.extend([
            AutoplayStep::new(900.0, {
                let press = press.clone();
                move || press.call(DemoPress::Send)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.send()
            }),
        ]);
        steps.extend(typing_steps(
            "/com",
            {
                let value = value.clone();
                move |typed: String| value.set(typed)
            },
            second_typing,
        ));
        steps.extend([
            AutoplayStep::new(1000.0, {
                let press = press.clone();
                move || press.call(DemoPress::Key(ListKey::Enter))
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.pick_highlighted()
            }),
            AutoplayStep::new(1400.0, move || press.call(DemoPress::Send)),
            AutoplayStep::new(PRESS_LEAD, {
                let composer = composer.clone();
                move || composer.send()
            }),
            AutoplayStep::new(2600.0, hold),
        ]);
        let options = AutoplayOptions::new().loop_after(1600.0).on_reset({
            let command = command.clone();
            let sent = sent.clone();
            let value = value.clone();
            move || {
                value.set(START_VALUE.to_string());
                command.set(None);
                sent.set(Vec::new());
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let entries = sent.cloned();

        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(28.0))
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(SentList::new(entries))
            .child(
                SlashComposer::new(value, command, composer)
                    .shows_unfocused(autoplay.is_autoplaying())
                    .on_send(note_sent)
                    .when_some(pressed_key, |parent, pressed_key| {
                        parent.pressed_key(pressed_key)
                    })
                    .is_send_pressed(is_send_pressed),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Illustrative commands on sample work"),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
