use leptos::ev;
use leptos::html::P;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::HtmlElement;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::icons::{
    ArrowUpIcon, CircleCheckIcon, EyeIcon, GitPullRequestIcon, ListChecksIcon, ListCollapseIcon,
    TriangleAlertIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::list_keys::{ListKey, ListKeys};
use super::parts::marked::{Marked, includes_query};
use super::parts::option_list::{active_id_of, wrapped_index_of};
use super::parts::use_active_row::use_active_row_in_view;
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

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[input:focus]:ring-ring/25 relative flex items-center gap-1 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[input:focus]:ring-[3px]";

const TILE: &str = "keycap-3d text-muted-foreground flex shrink-0 items-center justify-center [&_svg:not([class*=\"size-\"])]:size-3.5";

const ROW: &str = "flex min-h-11 cursor-default items-center gap-2.5 rounded-lg px-2 py-1.5 transition-colors duration-100";

const FIELD: &str = "h-8 w-full min-w-0 bg-transparent px-2 text-base outline-none md:text-[13px]";

const HINT: &str = "text-muted-foreground flex h-5 items-center gap-1 px-1 text-xs";

const MISSING_HINT: &str = "text-warning-foreground flex h-5 items-center gap-1.5 px-1 text-xs";

/// The shake of a hint that asks for the missing argument, as motion's `x`
/// keyframes over 0.24 seconds.
const SHAKE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)"},{"transform":"translateX(-4px)"},{"transform":"translateX(4px)"},{"transform":"translateX(-2px)"},{"transform":"translateX(0px)"}]"#;

const SHAKE_OPTIONS: &str = r#"{"duration":240,"easing":"ease-in-out"}"#;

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

#[derive(Clone, Copy)]
struct ComposerActions {
    pick_highlighted: Callback<()>,
    send: Callback<()>,
}

/// Picks and sends from outside, for a demonstration.
#[derive(Clone, Copy)]
struct SlashComposerHandle {
    actions: StoredValue<Option<ComposerActions>>,
}

impl Default for SlashComposerHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl SlashComposerHandle {
    fn pick_highlighted(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.pick_highlighted.run(());
    }

    fn send(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.send.run(());
    }
}

fn icon_of(icon: CommandIcon) -> AnyView {
    match icon {
        CommandIcon::ListChecks => view! { <ListChecksIcon /> }.into_any(),
        CommandIcon::Eye => view! { <EyeIcon /> }.into_any(),
        CommandIcon::ListCollapse => view! { <ListCollapseIcon /> }.into_any(),
        CommandIcon::CircleCheck => view! { <CircleCheckIcon /> }.into_any(),
        CommandIcon::GitPullRequest => view! { <GitPullRequestIcon /> }.into_any(),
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

fn shake(element: &HtmlElement) {
    let Ok(keyframes) = JSON::parse(SHAKE_KEYFRAMES) else {
        return;
    };
    let Ok(options) = JSON::parse(SHAKE_OPTIONS) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(found) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(animate) = found.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &keyframes, &options);
}

fn is_active_id(active: &Option<String>, id: &str) -> bool {
    active.as_deref() == Some(id)
}

fn ids_of(commands: &[SlashCommand]) -> Vec<String> {
    let ids = commands.iter().map(|entry| entry.id.to_string());
    ids.collect()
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
    #[prop(into)] query: Signal<String>,
    option_id: String,
    #[prop(into)] is_active: Signal<bool>,
    on_hover: Callback<&'static str>,
    on_pick: Callback<SlashCommand>,
) -> impl IntoView {
    let classes = move || cn(&[ROW, active_tone_of(is_active.get())]);
    let tile_classes = cn(&[TILE, "size-7 rounded-md"]);
    let selected = move || is_active.get().to_string();
    view! {
        <div
            id=option_id
            role="option"
            aria-selected=selected
            on:mousemove=move |_| on_hover.run(command.id)
            on:click=move |_| on_pick.run(command)
            class=classes
        >
            <span class=tile_classes>{icon_of(command.icon)}</span>
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate font-mono text-[13px]">
                    <span class="font-medium">"/" <Marked text=command.name query=query /></span>
                    <span class="text-muted-foreground ms-1.5 text-xs">
                        {argument_label_of(command)}
                    </span>
                </span>
                <span class="text-muted-foreground truncate text-xs">{command.description}</span>
            </span>
        </div>
    }
}

/// The commands that match, with the keys of the list under them.
#[component]
fn CommandList(
    #[prop(into)] matches: Signal<Vec<SlashCommand>>,
    #[prop(into)] query: Signal<String>,
    list_id: String,
    #[prop(into)] active_id: Signal<Option<String>>,
    option_prefix: String,
    #[prop(into)] pressed_key: Signal<Option<ListKey>>,
    on_hover: Callback<&'static str>,
    on_pick: Callback<SlashCommand>,
) -> impl IntoView {
    let is_empty = move || matches.with(Vec::is_empty);
    let prefix = StoredValue::new(option_prefix);
    let row = move |command: SlashCommand| {
        let option_id = format!("{}-{}", prefix.get_value(), command.id);
        let is_active =
            Signal::derive(move || active_id.with(|active| is_active_id(active, command.id)));
        view! {
            <CommandRow
                command=command
                query=query
                option_id=option_id
                is_active=is_active
                on_hover=on_hover
                on_pick=on_pick
            />
        }
    };
    view! {
        <div class="surface-raised flex flex-col overflow-hidden rounded-xl">
            <div
                id=list_id
                role="listbox"
                aria-label="Commands"
                on:mousedown=|event: ev::MouseEvent| event.prevent_default()
                class="relative flex max-h-72 flex-col overflow-y-auto p-1"
            >
                <Show when=is_empty>
                    <p class="text-muted-foreground px-2 py-6 text-center text-xs">
                        "No command starts with “" {move || query.get()} "”. Keep typing, or press Escape."
                    </p>
                </Show>
                <For each=move || matches.get() key=|command| command.id children=row />
            </div>
            <ListKeys pressed=pressed_key enter_label="inserts" class="bg-foreground/[0.03] px-3 py-2" />
        </div>
    }
}

/// The chosen command, as a token before the argument.
#[component]
fn CommandToken(
    command: SlashCommand,
    presence: PresenceRow,
    #[prop(into)] motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
            <Chip color="var(--primary)" class="h-6 px-2 font-mono text-[13px]">
                "/"
                {command.name}
            </Chip>
        </span>
    }
}

/// The hint that asks for the missing argument, shaken each time Send is
/// pressed without it.
#[component]
fn MissingHint(command: SlashCommand) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let line = NodeRef::<P>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = line.get() else {
            return;
        };
        if should_reduce_motion.get_untracked() {
            return;
        }
        shake(&element);
    });
    view! {
        <p node_ref=line class=MISSING_HINT>
            <TriangleAlertIcon class="size-3.5" />
            "/"
            {command.name}
            " needs "
            {command.argument}
        </p>
    }
}

/// The keys of the composer, or what the chosen command still needs.
#[component]
fn SlashHint(
    #[prop(into)] command: Signal<Option<SlashCommand>>,
    #[prop(into)] is_missing: Signal<bool>,
    #[prop(into)] nudges: Signal<u32>,
) -> impl IntoView {
    move || {
        let Some(chosen) = command.get() else {
            return view! {
                <p class=HINT>
                    <Kbd>"/"</Kbd>
                    " opens the commands, "
                    <Kbd>"Enter"</Kbd>
                    " sends"
                </p>
            }
            .into_any();
        };
        if is_missing.get() {
            return view! {
                <For
                    each=move || [nudges.get()]
                    key=|nudge| *nudge
                    children=move |_| view! { <MissingHint command=chosen /> }
                />
            }
            .into_any();
        }
        view! {
            <p class=HINT>
                <Kbd>"Enter"</Kbd>
                " sends, "
                <Kbd>"Backspace"</Kbd>
                " takes the command back"
            </p>
        }
        .into_any()
    }
}

/// A composer where `/` lists the commands; the one picked becomes a
/// token, and what follows it is its argument.
#[component]
fn SlashComposer(
    value: RwSignal<String>,
    command: RwSignal<Option<SlashCommand>>,
    /// Shows the list without focus, for a demonstration.
    #[prop(into)]
    shows_unfocused: Signal<bool>,
    on_send: Callback<SlashMessage>,
    handle: SlashComposerHandle,
    /// The key a demonstration is holding down in the list.
    #[prop(into)]
    pressed_key: Signal<Option<ListKey>>,
    /// Shows Send held down, for a demonstration that presses it.
    #[prop(into)]
    is_send_pressed: Signal<bool>,
) -> impl IntoView {
    let is_focused = RwSignal::new(false);
    let highlighted_id = RwSignal::new(None::<&'static str>);
    let is_dismissed = RwSignal::new(false);
    let nudges = RwSignal::new(0u32);
    let notice = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise_motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let token_motion = Signal::derive(move || {
        let reduce = should_reduce_motion.get();
        let glide = spring_of(reduce);
        let start_scale = start_scale_of(reduce);
        token_motion_of(glide, start_scale)
    });
    let list_id = use_id();
    let option_prefix = use_id();
    let query = Memo::new(move |_| value.with(|text| query_of(command.get(), text)));
    let is_open = Memo::new(move |_| {
        let is_searching = query.with(Option::is_some);
        let is_showing = is_focused.get() || shows_unfocused.get();
        let is_kept = !is_dismissed.get();
        let is_searching_and_kept = is_searching && is_kept;
        is_searching_and_kept && is_showing
    });
    let matches = Memo::new(move |_| query.with(|query| command_matches_of(query.as_deref())));
    let match_ids = move || matches.with(|found| ids_of(found));
    let active_id = Memo::new(move |_| active_id_of(&match_ids(), highlighted_id.get()));
    let descendant_prefix = option_prefix.clone();
    let active_descendant = Signal::derive(move || {
        if !is_open.get() {
            return None;
        }
        let id = active_id.get()?;
        Some(format!("{descendant_prefix}-{id}"))
    });
    let has_argument = Memo::new(move |_| value.with(|text| !text.trim().is_empty()));
    let has_content = Memo::new(move |_| command.with(Option::is_some) || has_argument.get());
    let shows_argument_hint = Memo::new(move |_| {
        let has_command = command.with(Option::is_some);
        let is_empty = value.with(String::is_empty);
        has_command && is_empty
    });
    let is_missing = Memo::new(move |_| {
        let is_required =
            command.with(|chosen| chosen.is_some_and(|chosen| chosen.is_argument_required));
        is_required && !has_argument.get()
    });
    let results_message = Signal::derive(move || {
        let count = matches.with(Vec::len);
        results_message_of(is_open.get(), count, shows_unfocused.get())
    });
    let spoken_notice = Signal::derive(move || {
        let text = notice.get();
        spoken_unless(shows_unfocused.get(), &text).to_string()
    });
    use_active_row_in_view(list_id.clone(), active_descendant);

    let move_by = move |step: isize| {
        let ids = match_ids();
        let active = active_id.get_untracked();
        let current = ids.iter().position(|id| Some(id) == active.as_ref());
        let Some(next) = wrapped_index_of(current, step, ids.len()) else {
            return;
        };
        let found = matches.with_untracked(|found| found.get(next).map(|entry| entry.id));
        if let Some(id) = found {
            highlighted_id.set(Some(id));
        }
    };
    let pick = move |chosen: SlashCommand| {
        command.set(Some(chosen));
        value.set(String::new());
        highlighted_id.set(None);
        is_dismissed.set(false);
        notice.set(format!(
            "/{} chosen, {} comes next",
            chosen.name, chosen.argument
        ));
    };
    let pick_highlighted = move || {
        let active = active_id.get_untracked();
        let found = matches.with_untracked(|found| {
            let mut entries = found.iter();
            entries
                .find(|entry| Some(entry.id) == active.as_deref())
                .copied()
        });
        if let Some(chosen) = found {
            pick(chosen);
        }
    };
    let send = move || {
        if !has_content.get_untracked() {
            return;
        }
        let chosen = command.get_untracked();
        if is_missing.get_untracked() {
            nudges.update(|count| *count += 1);
            if let Some(chosen) = chosen {
                notice.set(format!("/{} needs {}", chosen.name, chosen.argument));
            }
            return;
        }
        let argument = value.with_untracked(|text| text.trim().to_string());
        on_send.run(SlashMessage {
            command: chosen,
            argument,
        });
        command.set(None);
        value.set(String::new());
        notice.set("Sent".to_string());
    };
    let actions = ComposerActions {
        pick_highlighted: Callback::new(move |()| pick_highlighted()),
        send: Callback::new(move |()| send()),
    };
    handle.actions.set_value(Some(actions));
    let take_command_back = move || {
        let Some(chosen) = command.get_untracked() else {
            return;
        };
        command.set(None);
        value.set(format!("/{}", chosen.name));
        is_dismissed.set(false);
        notice.set(format!("/{} taken back", chosen.name));
    };
    let change_value = move |event: ev::Event| {
        let next = event_target_value(&event);
        is_dismissed.set(false);
        let has_command = command.with_untracked(Option::is_some);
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
    let handle_keys = move |event: ev::KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let key = event.key();
        if is_open.get_untracked() {
            let picks_with_tab = key == "Tab" && !event.shift_key();
            let picks_with_enter = key == "Enter";
            if key == "ArrowDown" {
                event.prevent_default();
                move_by(1);
                return;
            }
            if key == "ArrowUp" {
                event.prevent_default();
                move_by(-1);
                return;
            }
            if picks_with_enter || picks_with_tab {
                event.prevent_default();
                pick_highlighted();
                return;
            }
            if key == "Escape" {
                event.prevent_default();
                is_dismissed.set(true);
                return;
            }
        }
        if key == "Enter" {
            event.prevent_default();
            send();
            return;
        }
        let is_backspace = key == "Backspace";
        let is_value_empty = value.with_untracked(String::is_empty);
        let has_command = command.with_untracked(Option::is_some);
        let can_take_back = is_backspace && is_value_empty && has_command;
        if can_take_back {
            event.prevent_default();
            take_command_back();
        }
    };
    let tokens = Signal::derive(move || command.get().into_iter().collect::<Vec<SlashCommand>>());
    let token_list = use_presence_list(tokens, |entry: &SlashCommand| entry.id, PresenceMode::Sync);
    let list_presence = use_presence(is_open, rise_motion);
    let starting_value = value.get_untracked();
    let field_classes = move || cn(&[FIELD, placeholder_tone_of(shows_argument_hint.get())]);
    let expanded = move || is_open.get().to_string();
    let placeholder = move || placeholder_of(command.get());
    let send_label = move || send_label_of(has_content.get());
    let cannot_send = Signal::derive(move || !has_content.get());
    let send_class = Signal::derive(move || pressed_solid_of(is_send_pressed.get()).to_string());
    let hint_argument = move || command.with(|chosen| chosen.map(|chosen| chosen.argument));
    let query_text = Signal::derive(move || query.get().unwrap_or_default());
    let controls = list_id.clone();
    let hover = Callback::new(move |id: &'static str| highlighted_id.set(Some(id)));
    let pick_callback = Callback::new(pick);
    let list_view = move || {
        view! {
            <CommandList
                matches=matches
                query=query_text
                list_id=list_id.clone()
                active_id=active_id
                option_prefix=option_prefix.clone()
                pressed_key=pressed_key
                on_hover=hover
                on_pick=pick_callback
            />
        }
    };

    view! {
        <div class="relative flex w-full flex-col gap-2">
            <div class="flex flex-col gap-1.5">
                <div class=SHELL>
                    <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width class="shrink-0">
                        <For each=move || token_list.rows() key=|row| row.key let:row>
                            <CommandToken command=row.item presence=row.presence motion=token_motion />
                        </For>
                    </AnimatedSize>
                    <div class="relative min-w-0 flex-1">
                        <input
                            type="text"
                            role="combobox"
                            value=starting_value
                            prop:value=move || value.get()
                            on:input=change_value
                            on:keydown=handle_keys
                            on:focus=move |_| is_focused.set(true)
                            on:blur=move |_| is_focused.set(false)
                            aria-label="Message"
                            aria-expanded=expanded
                            aria-controls=controls
                            aria-autocomplete="list"
                            aria-activedescendant=move || active_descendant.get()
                            autocomplete="off"
                            spellcheck="false"
                            placeholder=placeholder
                            class=field_classes
                        />
                        <Show when=move || shows_argument_hint.get()>
                            <span
                                aria-hidden="true"
                                class="pointer-events-none absolute inset-y-0 start-2 flex items-center transition-opacity delay-150 duration-200 starting:opacity-0"
                            >
                                <span class="bg-primary/20 rounded-[4px] px-1 text-base md:text-[13px]">
                                    {hint_argument}
                                </span>
                            </span>
                        </Show>
                    </div>
                    <Button
                        r#type="button"
                        size=ButtonSize::Icon
                        attr:aria-label=send_label
                        disabled=cannot_send
                        focusable_when_disabled=true
                        on_click=Callback::new(move |_| send())
                        class=send_class
                    >
                        <ArrowUpIcon />
                    </Button>
                </div>
                <SlashHint command=command is_missing=is_missing nudges=nudges />
            </div>
            <Show when=move || list_presence.is_mounted()>
                <div style=move || list_presence.style() node_ref=list_presence.node()>
                    {list_view.clone()}
                </div>
            </Show>
            <LiveRegion message=results_message />
            <LiveRegion message=spoken_notice />
        </div>
    }
}

/// One command sent, with its result.
#[component]
fn SentRow(
    entry: SentEntry,
    presence: PresenceRow,
    #[prop(into)] motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-center gap-2.5 px-1 py-1.5 text-xs">
                <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
                <p class="min-w-0 flex-1 truncate">
                    <span class="font-mono font-medium">"/" {entry.command.name}</span>
                    " "
                    <span class="text-muted-foreground">{entry.argument}</span>
                </p>
                <span class="text-muted-foreground shrink-0">{entry.command.result}</span>
            </div>
        </li>
    }
}

/// The commands sent so far, the last two kept.
#[component]
fn SentList(#[prop(into)] entries: Signal<Vec<SentEntry>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let list = use_presence_list(entries, |entry: &SentEntry| entry.id, PresenceMode::Sync);
    view! {
        <ul aria-label="Sent commands" class="flex min-h-[4.5rem] flex-col">
            <For each=move || list.rows() key=|row| row.key let:row>
                <SentRow entry=row.item presence=row.presence motion=motion />
            </For>
        </ul>
    }
}

/// A composer where `/` lists the commands, each picked from the keyboard
/// and shown as a token before its argument.
#[component]
pub fn Prompt13() -> impl IntoView {
    let value = RwSignal::new(START_VALUE.to_string());
    let command = RwSignal::new(None::<SlashCommand>);
    let sent = RwSignal::new(Vec::<SentEntry>::new());
    let next_sent_id = StoredValue::new(0u64);
    let composer = SlashComposerHandle::default();
    let (pressed, press) = use_press::<DemoPress>();
    let pressed_key = Signal::derive(move || list_key_of(pressed.get()));
    let is_send_pressed = Signal::derive(move || pressed.get() == Some(DemoPress::Send));
    let reset_demo = move || {
        value.set(START_VALUE.to_string());
        command.set(None);
        sent.set(Vec::new());
    };
    let note_sent = Callback::new(move |message: SlashMessage| {
        let Some(sent_command) = message.command else {
            return;
        };
        next_sent_id.update_value(|id| *id += 1);
        let entry = SentEntry {
            id: next_sent_id.get_value(),
            command: sent_command,
            argument: message.argument,
        };
        sent.update(|current| {
            current.push(entry);
            let extra = current.len().saturating_sub(MAX_SENT);
            current.drain(..extra);
        });
    });
    let type_first = Callback::new(move |typed: String| value.set(format!("/{typed}")));
    let type_value = Callback::new(move |typed: String| value.set(typed));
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
    let mut steps = typing_steps("te", type_first, first_typing);
    steps.extend([
        AutoplayStep::new(1000.0, move || press.run(DemoPress::Key(ListKey::Enter))),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
    ]);
    steps.extend(typing_steps("checkout flow", type_value, argument_typing));
    steps.extend([
        AutoplayStep::new(900.0, move || press.run(DemoPress::Send)),
        AutoplayStep::new(PRESS_LEAD, move || composer.send()),
    ]);
    steps.extend(typing_steps("/com", type_value, second_typing));
    steps.extend([
        AutoplayStep::new(1000.0, move || press.run(DemoPress::Key(ListKey::Enter))),
        AutoplayStep::new(PRESS_LEAD, move || composer.pick_highlighted()),
        AutoplayStep::new(1400.0, move || press.run(DemoPress::Send)),
        AutoplayStep::new(PRESS_LEAD, move || composer.send()),
        AutoplayStep::new(2600.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<leptos::html::Div>(steps, options);
    use_kept_height(demo.node_ref);

    view! {
        <div node_ref=demo.node_ref class="flex min-h-[28rem] w-full max-w-[32rem] flex-col gap-2">
            <SentList entries=sent />
            <SlashComposer
                value=value
                command=command
                shows_unfocused=demo.is_autoplaying
                on_send=note_sent
                handle=composer
                pressed_key=pressed_key
                is_send_pressed=is_send_pressed
            />
            <p class="text-muted-foreground px-1 text-xs">"Illustrative commands on sample work"</p>
        </div>
    }
}
