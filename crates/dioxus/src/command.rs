use dioxus::document::{self, Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::command::{command_score, stepped_index};
use serde::{Deserialize, Serialize};

use crate::id::use_id;

const SCRIPT: &str = include_str!("command.js");
const LABEL_SLOT: &str = "__LABEL__";
const LABEL_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0, 0, 0, 0);white-space:nowrap;border-width:0";
const ID_PREFIX: &str = "command-";
const TRUE: &str = "true";
const FALSE: &str = "false";
const COMPOSING_KEY: &str = "Process";

#[derive(Clone, PartialEq)]
struct ItemEntry {
    id: String,
    value: String,
    keywords: Vec<String>,
    group: Option<String>,
    disabled: bool,
    force_mount: bool,
    on_select: CopyValue<Option<EventHandler<String>>>,
}

#[derive(Serialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum PageMessage {
    Text {
        id: String,
    },
    Sort {
        ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    Selected {
        id: Option<String>,
        scrolls: bool,
        input_id: String,
        list_id: String,
    },
    Stop,
}

#[derive(Deserialize)]
#[serde(tag = "m", rename_all = "camelCase")]
enum ScriptMessage {
    Text { id: String, text: String },
}

#[derive(Clone, Copy)]
enum Move {
    Item(isize),
    Group(isize),
    First,
    Last,
}

#[derive(Clone, Copy)]
struct CommandState {
    search: Signal<String>,
    value: Signal<String>,
    items: Signal<Vec<ItemEntry>>,
    groups: Signal<Vec<String>>,
    order: Signal<Vec<String>>,
    should_filter: bool,
    loops: bool,
    disable_pointer_selection: bool,
    on_value_change: Option<EventHandler<String>>,
    list_id: CopyValue<String>,
    input_id: CopyValue<String>,
    label_id: CopyValue<String>,
    script: CopyValue<Option<Eval>>,
    sorted_for: CopyValue<Option<String>>,
}

#[derive(Clone, PartialEq)]
struct GroupContext {
    id: String,
    force_mount: bool,
}

fn score_of(entry: &ItemEntry, search: &str) -> f64 {
    if entry.value.is_empty() {
        return 0.0;
    }
    command_score(&entry.value, search, &entry.keywords)
}

impl CommandState {
    fn filters(&self, search: &str) -> bool {
        let has_search = !search.is_empty();
        has_search && self.should_filter
    }

    fn shows(&self, entry: &ItemEntry, search: &str) -> bool {
        let filters = self.filters(search);
        if !filters {
            return true;
        }
        if entry.force_mount {
            return true;
        }
        let score = score_of(entry, search);
        score > 0.0
    }

    fn shown_count(&self) -> usize {
        let search = self.search.read();
        let filters = self.filters(&search);
        let items = self.items.read();
        if !filters {
            return items.len();
        }
        let matching = items.iter().filter(|entry| score_of(entry, &search) > 0.0);
        matching.count()
    }

    fn shows_group(&self, group: &str, force_mount: bool) -> bool {
        let search = self.search.read();
        let filters = self.filters(&search);
        if !filters {
            return true;
        }
        if force_mount {
            return true;
        }
        let items = self.items.read();
        items.iter().any(|entry| {
            let in_group = entry.group.as_deref() == Some(group);
            in_group && score_of(entry, &search) > 0.0
        })
    }

    fn entry_of(&self, id: &str) -> Option<ItemEntry> {
        let items = self.items.peek();
        let found = items.iter().find(|entry| entry.id == id);
        found.cloned()
    }

    fn selectable(&self) -> Vec<ItemEntry> {
        let search = self.search.peek().clone();
        let order = self.order.peek().clone();
        let mut found = Vec::new();
        for id in order {
            let Some(entry) = self.entry_of(&id) else {
                continue;
            };
            if entry.disabled {
                continue;
            }
            let is_shown = self.shows(&entry, &search);
            if !is_shown {
                continue;
            }
            found.push(entry);
        }
        found
    }

    fn selected_id(&self) -> Option<String> {
        let value = self.value.read();
        if value.is_empty() {
            return None;
        }
        let search = self.search.read();
        let items = self.items.read();
        let selected = items.iter().find(|entry| {
            let is_selected = entry.value == *value;
            is_selected && self.shows(entry, &search)
        });
        selected.map(|entry| entry.id.clone())
    }

    fn send(&self, message: &PageMessage) {
        let script = self.script.peek();
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }

    fn select(&self, value: String, scrolls: bool) {
        let unchanged = *self.value.peek() == value;
        if unchanged {
            return;
        }
        let mut selected = self.value;
        selected.set(value.clone());
        let id = self.selected_id_untracked();
        let message = PageMessage::Selected {
            id,
            scrolls,
            input_id: self.input_id.cloned(),
            list_id: self.list_id.cloned(),
        };
        self.send(&message);
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.call(value);
        }
    }

    fn selected_id_untracked(&self) -> Option<String> {
        let value = self.value.peek().clone();
        let selectable = self.selectable();
        let selected = selectable.iter().find(|entry| entry.value == value);
        selected.map(|entry| entry.id.clone())
    }

    fn holds_selected_item(&self) -> bool {
        let value = self.value.peek();
        let items = self.items.peek();
        let mut items = items.iter();
        items.any(|entry| entry.value == *value)
    }

    fn select_first(&self) {
        let selectable = self.selectable();
        let first = selectable.first();
        let value = first.map(|entry| entry.value.clone());
        self.select(value.unwrap_or_default(), true);
    }

    fn select_at(&self, selectable: &[ItemEntry], index: Option<usize>) {
        let Some(index) = index else {
            return;
        };
        let Some(entry) = selectable.get(index) else {
            return;
        };
        self.select(entry.value.clone(), true);
    }

    fn selected_index(&self, selectable: &[ItemEntry]) -> Option<usize> {
        let selected = self.selected_id_untracked()?;
        selectable.iter().position(|entry| entry.id == selected)
    }

    fn move_selection(&self, step: Move) {
        let selectable = self.selectable();
        let count = selectable.len();
        let last = count.checked_sub(1);
        match step {
            Move::First => self.select_at(&selectable, Some(0)),
            Move::Last => self.select_at(&selectable, last),
            Move::Item(delta) => {
                let current = self.selected_index(&selectable);
                let target = stepped_index(count, current, delta, self.loops);
                self.select_at(&selectable, target);
            }
            Move::Group(delta) => self.move_to_group(&selectable, delta),
        }
    }

    fn move_to_group(&self, selectable: &[ItemEntry], delta: isize) {
        let current = self.selected_index(selectable);
        let selected = current.and_then(|index| selectable.get(index));
        let group = selected.and_then(|entry| entry.group.clone());
        let groups = self.groups.peek().clone();
        let position = group.and_then(|group| groups.iter().position(|id| *id == group));
        let mut position = position.and_then(|position| isize::try_from(position).ok());
        while let Some(from) = position {
            let next = from + delta;
            let Ok(next_index) = usize::try_from(next) else {
                break;
            };
            let Some(next_group) = groups.get(next_index) else {
                break;
            };
            let first = selectable
                .iter()
                .position(|entry| entry.group.as_ref() == Some(next_group));
            if first.is_some() {
                self.select_at(selectable, first);
                return;
            }
            position = Some(next);
        }
        let count = selectable.len();
        let target = stepped_index(count, current, delta, self.loops);
        self.select_at(selectable, target);
    }

    fn run_selected(&self) {
        let selected = self.selected_id_untracked();
        let Some(selected) = selected else {
            return;
        };
        let Some(entry) = self.entry_of(&selected) else {
            return;
        };
        self.select(entry.value.clone(), false);
        let on_select = *entry.on_select.peek();
        if let Some(on_select) = on_select {
            on_select.call(entry.value);
        }
    }

    fn sort(&self, search: &str) {
        let filters = self.filters(search);
        if !filters {
            return;
        }
        let mut ranked: Vec<(ItemEntry, f64)> = Vec::new();
        for entry in self.selectable() {
            let score = score_of(&entry, search);
            ranked.push((entry, score));
        }
        ranked.sort_by(|left, right| right.1.total_cmp(&left.1));
        let ids: Vec<String> = ranked.iter().map(|(entry, _)| entry.id.clone()).collect();
        let order = self.order.peek().clone();
        let sorted = sorted_order(&order, &ranked);
        let mut kept = self.order;
        kept.set(sorted);
        self.send(&PageMessage::Sort { ids });
    }
}

fn sorted_order(order: &[String], ranked: &[(ItemEntry, f64)]) -> Vec<String> {
    let mut containers: Vec<(Option<String>, Vec<String>)> = Vec::new();
    for id in order {
        let group = ranked
            .iter()
            .find(|(entry, _)| entry.id == *id)
            .map(|(entry, _)| entry.group.clone());
        let group = group.flatten();
        let found = containers.iter_mut().find(|(key, _)| *key == group);
        match found {
            Some((_, ids)) => ids.push(id.clone()),
            None => containers.push((group, vec![id.clone()])),
        }
    }
    for (entry, _) in ranked {
        let container = containers.iter_mut().find(|(key, _)| *key == entry.group);
        let Some((_, ids)) = container else {
            continue;
        };
        ids.retain(|id| *id != entry.id);
        ids.push(entry.id.clone());
    }
    containers.into_iter().flat_map(|(_, ids)| ids).collect()
}

fn move_of(key: &str, modifiers: Modifiers, vim_bindings: bool) -> Option<Move> {
    let with_ctrl = modifiers.ctrl();
    let vim = vim_bindings && with_ctrl;
    let is_vim_down = vim && matches!(key, "n" | "j");
    let is_vim_up = vim && matches!(key, "p" | "k");
    let goes_down = key == "ArrowDown" || is_vim_down;
    let goes_up = key == "ArrowUp" || is_vim_up;
    if goes_down {
        return Some(vertical_move(modifiers, 1));
    }
    if goes_up {
        return Some(vertical_move(modifiers, -1));
    }
    match key {
        "Home" => Some(Move::First),
        "End" => Some(Move::Last),
        _ => None,
    }
}

fn vertical_move(modifiers: Modifiers, delta: isize) -> Move {
    if modifiers.meta() {
        if delta > 0 {
            return Move::Last;
        }
        return Move::First;
    }
    if modifiers.alt() {
        return Move::Group(delta);
    }
    Move::Item(delta)
}

fn command_id() -> String {
    let id = use_id();
    format!("{ID_PREFIX}{id}")
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}

async fn listen(mut script: Eval, mut items: Signal<Vec<ItemEntry>>) {
    loop {
        let received = script.recv::<ScriptMessage>().await;
        match received {
            Ok(ScriptMessage::Text { id, text }) => {
                let mut items = items.write();
                let found = items.iter_mut().find(|entry| entry.id == id);
                if let Some(entry) = found {
                    entry.value = text;
                }
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

#[component]
pub fn CommandRoot(
    #[props(into, default)] label: String,
    #[props(default = true)] should_filter: bool,
    #[props(default)] loops: bool,
    #[props(default)] disable_pointer_selection: bool,
    #[props(default = true)] vim_bindings: bool,
    on_value_change: Option<EventHandler<String>>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let list_id = command_id();
    let input_id = command_id();
    let label_id = command_id();
    let search = use_signal(String::new);
    let value = use_signal(String::new);
    let items = use_signal(Vec::new);
    let groups = use_signal(Vec::new);
    let order = use_signal(Vec::new);
    let script = use_hook(|| CopyValue::new(None));
    let sorted_for = use_hook(|| CopyValue::new(None));
    let state = use_context_provider(|| CommandState {
        search,
        value,
        items,
        groups,
        order,
        should_filter,
        loops,
        disable_pointer_selection,
        on_value_change,
        list_id: CopyValue::new(list_id),
        input_id: CopyValue::new(input_id.clone()),
        label_id: CopyValue::new(label_id.clone()),
        script,
        sorted_for,
    });
    use_effect(move || open_script(state));
    use_effect(move || follow_items(state));
    use_drop(move || {
        let held = state.script.try_peek();
        let Ok(held) = held else {
            return;
        };
        let Some(script) = *held else {
            return;
        };
        let _ = script.send(PageMessage::Stop);
    });
    let onkeydown = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_composing = event.is_composing() || key == COMPOSING_KEY;
        if is_composing {
            return;
        }
        if key == "Enter" {
            event.prevent_default();
            state.run_selected();
            return;
        }
        let step = move_of(&key, event.modifiers(), vim_bindings);
        let Some(step) = step else {
            return;
        };
        event.prevent_default();
        state.move_selection(step);
    };
    rsx! {
        div {
            tabindex: "-1",
            class,
            "cmdk-root": "",
            onkeydown,
            ..attributes,
            label {
                "cmdk-label": "",
                r#for: input_id,
                id: label_id,
                style: LABEL_STYLE,
                {label}
            }
            {children}
        }
    }
}

fn open_script(state: CommandState) {
    let is_open = state.script.peek().is_some();
    if is_open {
        return;
    }
    let label_id = state.label_id.cloned();
    let source = SCRIPT.replace(LABEL_SLOT, &label_id);
    let opened = document::eval(&source);
    let mut stored = state.script;
    stored.set(Some(opened));
    spawn(listen(opened, state.items));
    let ids: Vec<String> = state
        .items
        .peek()
        .iter()
        .map(|entry| entry.id.clone())
        .collect();
    for id in ids {
        let given = state
            .entry_of(&id)
            .is_some_and(|entry| !entry.value.is_empty());
        if given {
            continue;
        }
        state.send(&PageMessage::Text { id });
    }
}

fn follow_items(state: CommandState) {
    let search = state.search.read().clone();
    state.items.read();
    state.sort(&search);
    let previous = state.sorted_for.peek().clone();
    let search_changed = previous.as_ref() != Some(&search);
    let mut sorted_for = state.sorted_for;
    sorted_for.set(Some(search));
    let has_no_value = state.value.peek().is_empty();
    let has_lost_item = !state.holds_selected_item();
    let selects_first = search_changed || has_no_value || has_lost_item;
    if selects_first {
        state.select_first();
    }
}

#[component]
pub fn CommandInput(
    #[props(into)] class: Option<String>,
    #[props(into)] value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let state = use_context::<CommandState>();
    let follow_value = use_reactive((&value,), move |(held,)| {
        let Some(held) = held else {
            return;
        };
        let is_same = *state.search.peek() == held;
        if is_same {
            return;
        }
        let mut search = state.search;
        search.set(held);
    });
    use_effect(follow_value);
    let search = state.search.read().clone();
    let is_held = value.is_some();
    let shown = value.unwrap_or(search);
    let selected_id = state.selected_id();
    let oninput = move |event: FormEvent| {
        let typed = event.value();
        if !is_held {
            let mut search = state.search;
            search.set(typed.clone());
        }
        if let Some(handler) = on_value_change {
            handler.call(typed);
        }
    };
    rsx! {
        input {
            class,
            "cmdk-input": "",
            autocomplete: "off",
            autocorrect: "off",
            spellcheck: "false",
            "aria-autocomplete": "list",
            role: "combobox",
            "aria-expanded": "true",
            "aria-controls": state.list_id.cloned(),
            "aria-labelledby": state.label_id.cloned(),
            "aria-activedescendant": selected_id,
            id: state.input_id.cloned(),
            r#type: "text",
            value: shown,
            oninput,
            ..attributes,
        }
    }
}

#[component]
pub fn CommandList(
    #[props(into, default = "Suggestions".to_string())] label: String,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_context::<CommandState>();
    let selected_id = state.selected_id();
    rsx! {
        div {
            class,
            "cmdk-list": "",
            role: "listbox",
            tabindex: "-1",
            "aria-activedescendant": selected_id,
            "aria-label": label,
            id: state.list_id.cloned(),
            ..attributes,
            div { "cmdk-list-sizer": "", {children} }
        }
    }
}

#[component]
pub fn CommandEmpty(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_context::<CommandState>();
    let is_empty = state.shown_count() == 0;
    if !is_empty {
        return rsx! {};
    }
    rsx! {
        div { class, "cmdk-empty": "", role: "presentation", ..attributes, {children} }
    }
}

#[component]
pub fn CommandGroup(
    #[props(into)] heading: Option<String>,
    #[props(into)] value: Option<String>,
    #[props(default)] force_mount: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_context::<CommandState>();
    let id = command_id();
    let heading_id = command_id();
    let registered = id.clone();
    use_hook(move || {
        let mut groups = state.groups;
        groups.write().push(registered);
    });
    let removed = id.clone();
    use_drop(move || {
        let mut groups = state.groups;
        let held = groups.try_write();
        if let Ok(mut held) = held {
            held.retain(|group| *group != removed);
        }
    });
    let group = GroupContext {
        id: id.clone(),
        force_mount,
    };
    use_context_provider(|| group);
    let mut is_mounted = use_signal(|| false);
    let is_hidden = !state.shows_group(&id, force_mount);
    let group_value = value.or_else(|| heading.clone());
    let data_value = is_mounted().then_some(group_value).flatten();
    let labelled_by = heading.is_some().then(|| heading_id.clone());
    rsx! {
        div {
            class,
            "cmdk-group": "",
            role: "presentation",
            hidden: is_hidden,
            "data-value": data_value,
            onmounted: move |_| is_mounted.set(true),
            ..attributes,
            if let Some(heading) = heading {
                div { "cmdk-group-heading": "", "aria-hidden": "true", id: heading_id, {heading} }
            }
            div { "cmdk-group-items": "", role: "group", "aria-labelledby": labelled_by, {children} }
        }
    }
}

#[component]
pub fn CommandSeparator(
    #[props(default)] always_render: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let state = use_context::<CommandState>();
    let has_search = !state.search.read().is_empty();
    let is_hidden = has_search && !always_render;
    rsx! {
        div { class, "cmdk-separator": "", role: "presentation", hidden: is_hidden, ..attributes }
    }
}

#[component]
pub fn CommandItem(
    #[props(into)] value: Option<String>,
    #[props(default)] keywords: Vec<String>,
    #[props(default)] disabled: bool,
    #[props(default)] force_mount: bool,
    on_select: Option<EventHandler<String>>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_context::<CommandState>();
    let group = try_use_context::<GroupContext>();
    let id = command_id();
    let given = value.map(|value| value.trim().to_string());
    let shows_whatever = group.as_ref().is_some_and(|group| group.force_mount);
    let mut held_on_select = use_hook(|| CopyValue::new(None));
    held_on_select.set(on_select);
    let trimmed: Vec<String> = keywords
        .iter()
        .map(|keyword| keyword.trim().to_string())
        .collect();
    let registered = ItemEntry {
        id: id.clone(),
        value: given.clone().unwrap_or_default(),
        keywords: trimmed,
        group: group.map(|group| group.id),
        disabled,
        force_mount: force_mount || shows_whatever,
        on_select: held_on_select,
    };
    let first = registered.clone();
    use_hook(move || {
        let mut items = state.items;
        let mut order = state.order;
        order.write().push(first.id.clone());
        items.write().push(first);
    });
    keep_entry(state, &registered);
    let removed = id.clone();
    use_drop(move || {
        let mut items = state.items;
        if let Ok(mut held) = items.try_write() {
            held.retain(|entry| entry.id != removed);
        }
        let mut order = state.order;
        if let Ok(mut held) = order.try_write() {
            held.retain(|entry| *entry != removed);
        }
    });
    let mut is_mounted = use_signal(|| false);
    let tracked = state.items.read();
    let found = tracked.iter().find(|entry| entry.id == id).cloned();
    drop(tracked);
    let entry = found.unwrap_or(registered);
    let search = state.search.read().clone();
    let is_hidden = !state.shows(&entry, &search);
    let selected = state.value.read().clone();
    let is_selected = !selected.is_empty() && selected == entry.value;
    let selected_text = bool_text(is_selected);
    let disabled_text = bool_text(disabled);
    let data_value = is_mounted().then(|| entry.value.clone());
    let item_value = entry.value.clone();
    let clicked_value = entry.value.clone();
    let mounted_id = id.clone();
    let reads_text = given.is_none();
    rsx! {
        div {
            class,
            id,
            "cmdk-item": "",
            role: "option",
            "aria-disabled": disabled_text,
            "aria-selected": selected_text,
            "data-disabled": disabled_text,
            "data-selected": selected_text,
            "data-value": data_value,
            hidden: is_hidden,
            onmounted: move |_| {
                is_mounted.set(true);
                if reads_text {
                    state.send(&PageMessage::Text { id: mounted_id.clone() });
                }
            },
            onpointermove: move |_| {
                let ignores = disabled || state.disable_pointer_selection;
                if ignores {
                    return;
                }
                state.select(item_value.clone(), false);
            },
            onclick: move |_| {
                if disabled {
                    return;
                }
                state.select(clicked_value.clone(), false);
                if let Some(on_select) = on_select {
                    on_select.call(clicked_value.clone());
                }
            },
            ..attributes,
            {children}
        }
    }
}

fn keep_entry(state: CommandState, entry: &ItemEntry) {
    let current = state.entry_of(&entry.id);
    let Some(current) = current else {
        return;
    };
    let mut updated = entry.clone();
    let reads_text = entry.value.is_empty();
    if reads_text {
        updated.value = current.value.clone();
    }
    if updated == current {
        return;
    }
    let mut items = state.items;
    let mut held = items.write();
    let found = held.iter_mut().find(|item| item.id == entry.id);
    if let Some(found) = found {
        *found = updated;
    }
}
