use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowUpIcon, CircleCheckIcon, EyeIcon, GitPullRequestIcon, ListChecksIcon, ListCollapseIcon,
    TriangleAlertIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::list_keys::{ListKey, ListKeys};
use self::parts::marked::{Marked, includes_query};
use self::parts::option_list::{active_id_of, wrapped_index_of};
use self::parts::use_active_row::use_active_row_in_view;
use crate::components::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::motion_presets::{rise_presence_of, row_presence_of, spring_of};
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::button::{Button, ButtonSize};
use crate::components::chip::Chip;
use crate::components::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::kbd::Kbd;
use crate::components::live_region::LiveRegion;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[input:focus]:ring-ring/25 relative flex items-center gap-1 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[input:focus]:ring-[3px]";

const TILE: &str = "keycap-3d text-muted-foreground flex shrink-0 items-center justify-center [&_svg:not([class*=\"size-\"])]:size-3.5";

const ROW: &str = "flex min-h-11 cursor-default items-center gap-2.5 rounded-lg px-2 py-1.5 transition-colors duration-100";

const FIELD: &str = "h-8 w-full min-w-0 bg-transparent px-2 text-base outline-none md:text-[13px]";

const HINT: &str = "text-muted-foreground flex h-5 items-center gap-1 px-1 text-xs";

const MISSING_HINT: &str = "text-warning-foreground flex h-5 items-center gap-1.5 px-1 text-xs";

/// The shake of a hint that asks for the missing argument, as motion's `x`
/// keyframes over 0.24 seconds.
const SHAKE: &str = r#"
const selector = await dioxus.recv();
const hint = document.querySelector(selector);
if (!hint || !hint.animate) {
  return;
}
const keyframes = [0, -4, 4, -2, 0].map((x) => ({ transform: `translateX(${x}px)` }));
hint.animate(keyframes, { duration: 240, easing: "ease-in-out" });
"#;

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
    /// The word after the slash: `test` for `/test`.
    name: &'static str,
    description: &'static str,
    /// What follows the command, shown in a muted tone.
    argument: &'static str,
    /// The command cannot run without it.
    is_argument_required: bool,
    icon: CommandIcon,
    /// What the demonstration shows once it is sent.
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

#[derive(Clone, Copy, PartialEq)]
struct ComposerActions {
    pick_highlighted: Callback<()>,
    send: Callback<()>,
}

/// Picks and sends from outside, for a demonstration.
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

fn use_composer_handle() -> SlashComposerHandle {
    let actions = use_hook(|| CopyValue::new(None));
    SlashComposerHandle { actions }
}

fn icon_of(icon: CommandIcon) -> Element {
    match icon {
        CommandIcon::ListChecks => rsx! {
            ListChecksIcon {}
        },
        CommandIcon::Eye => rsx! {
            EyeIcon {}
        },
        CommandIcon::ListCollapse => rsx! {
            ListCollapseIcon {}
        },
        CommandIcon::CircleCheck => rsx! {
            CircleCheckIcon {}
        },
        CommandIcon::GitPullRequest => rsx! {
            GitPullRequestIcon {}
        },
    }
}

/// What is searched for after the slash, while no command is chosen and
/// no space is typed.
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

/// A command typed in full with a space after it, and what follows the
/// space.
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

fn active_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/5";
    }
    ""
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

fn placeholder_tone_of(shows_argument_hint: bool) -> &'static str {
    if shows_argument_hint {
        return "placeholder:text-transparent";
    }
    "placeholder:text-muted-foreground/75"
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

/// One command of the list, with the typed part of its name marked.
#[component]
fn CommandRow(
    command: SlashCommand,
    query: String,
    option_id: String,
    is_active: bool,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<SlashCommand>,
) -> Element {
    let classes = cn(&[ROW, active_tone_of(is_active)]);
    let tile_classes = cn(&[TILE, "size-7 rounded-md"]);
    rsx! {
        div {
            id: option_id,
            role: "option",
            aria_selected: "{is_active}",
            onmousemove: move |_| on_hover.call(command.id),
            onclick: move |_| on_pick.call(command),
            class: classes,
            span { class: tile_classes, {icon_of(command.icon)} }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate font-mono text-[13px]",
                    span { class: "font-medium",
                        "/"
                        Marked { text: command.name.to_string(), query }
                    }
                    span { class: "text-muted-foreground ms-1.5 text-xs", {argument_label_of(command)} }
                }
                span { class: "text-muted-foreground truncate text-xs", "{command.description}" }
            }
        }
    }
}

/// The commands that match, with the keys of the list under them.
#[component]
fn CommandList(
    matches: Vec<SlashCommand>,
    query: String,
    list_id: String,
    active_id: Option<String>,
    option_prefix: String,
    pressed_key: Option<ListKey>,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<SlashCommand>,
) -> Element {
    let is_empty = matches.is_empty();
    rsx! {
        div { class: "surface-raised flex flex-col overflow-hidden rounded-xl",
            div {
                id: list_id,
                role: "listbox",
                aria_label: "Commands",
                onmousedown: move |event: MouseEvent| event.prevent_default(),
                class: "relative flex max-h-72 flex-col overflow-y-auto p-1",
                if is_empty {
                    p { class: "text-muted-foreground px-2 py-6 text-center text-xs",
                        "No command starts with “{query}”. Keep typing, or press Escape."
                    }
                }
                for command in matches {
                    CommandRow {
                        key: "{command.id}",
                        command,
                        query: query.clone(),
                        option_id: format!("{option_prefix}-{}", command.id),
                        is_active: active_id.as_deref() == Some(command.id),
                        on_hover,
                        on_pick,
                    }
                }
            }
            ListKeys {
                pressed: pressed_key,
                enter_label: "inserts",
                class: "bg-foreground/[0.03] px-3 py-2",
            }
        }
    }
}

/// The chosen command, as a token before the argument.
#[component]
fn CommandToken(command: SlashCommand, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-flex",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            Chip {
                color: "var(--primary)",
                class: "h-6 px-2 font-mono text-[13px]",
                "/"
                "{command.name}"
            }
        }
    }
}

/// The hint that asks for the missing argument, shaken each time Send is
/// pressed without it.
#[component]
fn MissingHint(command: SlashCommand) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let shown_mark = is_mounted().then(|| mark.clone());
    // Effects run after mount, and never on the server.
    use_effect(move || {
        if !is_mounted() {
            return;
        }
        if *should_reduce_motion.peek() {
            return;
        }
        let selector = format!("[data-ndekoui-shake=\"{mark}\"]");
        let script = document::eval(SHAKE);
        let _ = script.send(selector);
    });
    rsx! {
        p {
            class: MISSING_HINT,
            "data-ndekoui-shake": shown_mark,
            onmounted: move |_| is_mounted.set(true),
            TriangleAlertIcon { class: "size-3.5" }
            "/{command.name} needs {command.argument}"
        }
    }
}

/// The keys of the composer, or what the chosen command still needs.
#[component]
fn SlashHint(command: Option<SlashCommand>, is_missing: bool, nudges: u32) -> Element {
    let Some(chosen) = command else {
        return rsx! {
            p { class: HINT,
                Kbd { "/" }
                " opens the commands, "
                Kbd { "Enter" }
                " sends"
            }
        };
    };
    if is_missing {
        return rsx! {
            for nudge in [nudges] {
                MissingHint { key: "{nudge}", command: chosen }
            }
        };
    }
    rsx! {
        p { class: HINT,
            Kbd { "Enter" }
            " sends, "
            Kbd { "Backspace" }
            " takes the command back"
        }
    }
}

/// A composer where `/` lists the commands; the one picked becomes a
/// token, and what follows it is its argument.
#[component]
fn SlashComposer(
    value: Signal<String>,
    command: Signal<Option<SlashCommand>>,
    /// Shows the list without focus, for a demonstration.
    shows_unfocused: bool,
    on_send: EventHandler<SlashMessage>,
    handle: SlashComposerHandle,
    /// The key a demonstration is holding down in the list.
    pressed_key: Option<ListKey>,
    /// Shows Send held down, for a demonstration that presses it.
    is_send_pressed: bool,
) -> Element {
    let mut value = value;
    let mut command = command;
    let mut is_focused = use_signal(|| false);
    let mut highlighted_id = use_signal(|| None::<&'static str>);
    let mut is_dismissed = use_signal(|| false);
    let mut nudges = use_signal(|| 0u32);
    let mut notice = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let rise_motion = rise_presence_of(reduce);
    let glide = spring_of(reduce);
    let start_scale = start_scale_of(reduce);
    let token_motion = token_motion_of(glide, start_scale);
    let list_id = use_id();
    let option_prefix = use_id();
    let current_value = value.cloned();
    let chosen = command.cloned();
    let query = query_of(chosen, &current_value);
    let is_searching = query.is_some();
    let is_showing = is_focused() || shows_unfocused;
    let is_kept = !is_dismissed();
    let is_searching_and_kept = is_searching && is_kept;
    let is_open = is_searching_and_kept && is_showing;
    let current_matches = move || matches_of(command.cloned(), &value.read());
    let current_active = move || active_of(&current_matches(), highlighted_id.cloned());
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
    use_active_row_in_view(&list_id, active_descendant.clone());

    let mut move_by = move |step: isize| {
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
    };
    let mut pick = move |picked: SlashCommand| {
        command.set(Some(picked));
        value.set(String::new());
        highlighted_id.set(None);
        is_dismissed.set(false);
        notice.set(format!(
            "/{} chosen, {} comes next",
            picked.name, picked.argument
        ));
    };
    let mut pick_highlighted = move || {
        let found = current_matches();
        let active = current_active();
        let mut entries = found.iter();
        let picked = entries.find(|entry| Some(entry.id) == active.as_deref());
        if let Some(picked) = picked.copied() {
            pick(picked);
        }
    };
    let mut send = move || {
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
    };
    let pick_callback = use_callback(move |()| pick_highlighted());
    let send_callback = use_callback(move |()| send());
    let mut kept = handle.actions;
    kept.set(Some(ComposerActions {
        pick_highlighted: pick_callback,
        send: send_callback,
    }));
    let mut take_command_back = move || {
        let Some(chosen) = chosen else {
            return;
        };
        command.set(None);
        value.set(format!("/{}", chosen.name));
        is_dismissed.set(false);
        notice.set(format!("/{} taken back", chosen.name));
    };
    let change_value = move |event: FormEvent| {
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
    };
    let handle_keys = move |event: KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let key = event.key();
        if is_open {
            let is_shift_held = event.modifiers().shift();
            let picks_with_tab = key == Key::Tab && !is_shift_held;
            let picks_with_enter = key == Key::Enter;
            if key == Key::ArrowDown {
                event.prevent_default();
                move_by(1);
                return;
            }
            if key == Key::ArrowUp {
                event.prevent_default();
                move_by(-1);
                return;
            }
            if picks_with_enter || picks_with_tab {
                event.prevent_default();
                pick_highlighted();
                return;
            }
            if key == Key::Escape {
                event.prevent_default();
                is_dismissed.set(true);
                return;
            }
        }
        if key == Key::Enter {
            event.prevent_default();
            send();
            return;
        }
        let is_backspace = key == Key::Backspace;
        let can_take_back = is_backspace && is_value_empty && has_command;
        if can_take_back {
            event.prevent_default();
            take_command_back();
        }
    };
    let tokens: Vec<SlashCommand> = chosen.into_iter().collect();
    let token_list =
        use_presence_list(&tokens, |entry: &SlashCommand| entry.id, PresenceMode::Sync);
    let token_rows = token_list.rows();
    let list_presence = use_presence(is_open, rise_motion);
    let field_classes = cn(&[FIELD, placeholder_tone_of(shows_argument_hint)]);
    let send_class = pressed_solid_of(is_send_pressed);
    let hint_argument = chosen.map(|entry| entry.argument).unwrap_or_default();
    let query_text = query.unwrap_or_default();

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            div { class: "flex flex-col gap-1.5",
                div { class: SHELL,
                    AnimatedSize {
                        r#as: AnimatedSizeAs::Span,
                        axis: SizeAxis::Width,
                        class: "shrink-0",
                        for row in token_rows {
                            CommandToken {
                                key: "{row.key}",
                                command: row.item,
                                presence: row.presence,
                                motion: token_motion,
                            }
                        }
                    }
                    div { class: "relative min-w-0 flex-1",
                        input {
                            r#type: "text",
                            role: "combobox",
                            value: current_value,
                            oninput: change_value,
                            onkeydown: handle_keys,
                            onfocus: move |_| is_focused.set(true),
                            onblur: move |_| is_focused.set(false),
                            aria_label: "Message",
                            aria_expanded: "{is_open}",
                            aria_controls: list_id.clone(),
                            aria_autocomplete: "list",
                            aria_activedescendant: active_descendant,
                            autocomplete: "off",
                            spellcheck: "false",
                            placeholder: placeholder_of(chosen),
                            class: field_classes,
                        }
                        if shows_argument_hint {
                            span {
                                aria_hidden: "true",
                                class: "pointer-events-none absolute inset-y-0 start-2 flex items-center transition-opacity delay-150 duration-200 starting:opacity-0",
                                span { class: "bg-primary/20 rounded-[4px] px-1 text-base md:text-[13px]",
                                    "{hint_argument}"
                                }
                            }
                        }
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Icon,
                        aria_label: send_label_of(has_content),
                        disabled: !has_content,
                        focusable_when_disabled: true,
                        onclick: move |_| send(),
                        class: send_class,
                        ArrowUpIcon {}
                    }
                }
                SlashHint { command: chosen, is_missing, nudges: nudges() }
            }
            if list_presence.is_mounted() {
                div {
                    style: list_presence.style(),
                    "data-ndekoui-presence": list_presence.mark(),
                    onmounted: move |mounted| list_presence.on_mounted(mounted),
                    CommandList {
                        matches,
                        query: query_text,
                        list_id: list_id.clone(),
                        active_id,
                        option_prefix,
                        pressed_key,
                        on_hover: move |id: &'static str| highlighted_id.set(Some(id)),
                        on_pick: move |picked: SlashCommand| pick(picked),
                    }
                }
            }
            LiveRegion { message: results_message }
            LiveRegion { message: spoken_notice }
        }
    }
}

/// One command sent, with its result.
#[component]
fn SentRow(entry: SentEntry, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            div { class: "flex items-center gap-2.5 px-1 py-1.5 text-xs",
                DrawnCheck {
                    tone: DrawnCheckTone::Success,
                    entrance: DrawnCheckEntrance::Draw,
                }
                p { class: "min-w-0 flex-1 truncate",
                    span { class: "font-mono font-medium", "/{entry.command.name}" }
                    " "
                    span { class: "text-muted-foreground", "{entry.argument}" }
                }
                span { class: "text-muted-foreground shrink-0", "{entry.command.result}" }
            }
        }
    }
}

/// The commands sent so far, the last two kept.
#[component]
fn SentList(entries: Vec<SentEntry>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&entries, |entry: &SentEntry| entry.id, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        ul {
            aria_label: "Sent commands",
            class: "flex min-h-[4.5rem] flex-col",
            for row in rows {
                SentRow {
                    key: "{row.key}",
                    entry: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// A composer where `/` lists the commands, each picked from the keyboard
/// and shown as a token before its argument.
#[component]
pub fn Prompt13() -> Element {
    let mut value = use_signal(|| START_VALUE.to_string());
    let mut command = use_signal(|| None::<SlashCommand>);
    let mut sent = use_signal(Vec::<SentEntry>::new);
    let mut next_sent_id = use_hook(|| CopyValue::new(0u64));
    let composer = use_composer_handle();
    let (pressed, press) = use_press::<DemoPress>();
    let pressed_now = pressed.cloned();
    let pressed_key = list_key_of(pressed_now);
    let is_send_pressed = pressed_now == Some(DemoPress::Send);
    let note_sent = move |message: SlashMessage| {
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
        move |typed: String| value.set(format!("/{typed}")),
        first_typing,
    );
    steps.extend([
        AutoplayStep::new(1000.0, move || press.call(DemoPress::Key(ListKey::Enter))),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
    ]);
    steps.extend(typing_steps(
        "checkout flow",
        move |typed: String| value.set(typed),
        argument_typing,
    ));
    steps.extend([
        AutoplayStep::new(900.0, move || press.call(DemoPress::Send)),
        AutoplayStep::new(PRESS_LEAD, move || composer.send()),
    ]);
    steps.extend(typing_steps(
        "/com",
        move |typed: String| value.set(typed),
        second_typing,
    ));
    steps.extend([
        AutoplayStep::new(1000.0, move || press.call(DemoPress::Key(ListKey::Enter))),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
        AutoplayStep::new(1400.0, move || press.call(DemoPress::Send)),
        AutoplayStep::new(PRESS_LEAD, move || composer.send()),
        AutoplayStep::new(2600.0, hold),
    ]);
    let options = AutoplayOptions::new().loop_after(1600.0).on_reset(move || {
        value.set(START_VALUE.to_string());
        command.set(None);
        sent.set(Vec::new());
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let entries = sent.cloned();

    rsx! {
        div {
            class: "flex min-h-[28rem] w-full max-w-[32rem] flex-col gap-2",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            SentList { entries }
            SlashComposer {
                value,
                command,
                shows_unfocused: autoplay.is_autoplaying(),
                on_send: note_sent,
                handle: composer,
                pressed_key,
                is_send_pressed,
            }
            p { class: "text-muted-foreground px-1 text-xs", "Illustrative commands on sample work" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
