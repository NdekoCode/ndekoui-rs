use leptos::context::Provider;
use leptos::html::{Div, Input};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::command::{command_score, stepped_index};
use web_sys::{Element, HtmlElement, KeyboardEvent, ScrollIntoViewOptions, ScrollLogicalPosition};

use leptos::tachys::html::attribute::custom::custom_attribute;

use crate::id::use_id;

const ITEM_SELECTOR: &str = "[cmdk-item=\"\"]";
const GROUP_SELECTOR: &str = "[cmdk-group=\"\"]";
const GROUP_ITEMS_SELECTOR: &str = "[cmdk-group-items=\"\"]";
const GROUP_ITEMS_CHILD_SELECTOR: &str = "[cmdk-group-items=\"\"] > *";
const IN_USE_SELECTOR: &str = "[cmdk-root]:focus-within, [role=\"dialog\"]";
const GROUP_HEADING_SELECTOR: &str = "[cmdk-group-heading=\"\"]";
const INPUT_ATTRIBUTE: &str = "cmdk-input";
const ROOT_ATTRIBUTE: &str = "cmdk-root";
const LABEL_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0, 0, 0, 0);white-space:nowrap;border-width:0";
const AUTOCORRECT: &str = "autocorrect";
const OFF: &str = "off";
const ID_PREFIX: &str = "command-";
const TRUE: &str = "true";
const FALSE: &str = "false";
const LIST_HEIGHT: &str = "--cmdk-list-height";

#[derive(Clone)]
struct ItemEntry {
    id: String,
    value: RwSignal<String>,
    keywords: Vec<String>,
    group: Option<String>,
    disabled: Signal<bool>,
    force_mount: bool,
    on_select: Option<Callback<String>>,
}

#[derive(Clone, Copy)]
struct CommandState {
    search: RwSignal<String>,
    value: RwSignal<String>,
    items: RwSignal<Vec<ItemEntry>>,
    mounted: RwSignal<bool>,
    should_filter: bool,
    loops: bool,
    disable_pointer_selection: bool,
    on_value_change: Option<Callback<String>>,
    list_id: StoredValue<String>,
    input_id: StoredValue<String>,
    label_id: StoredValue<String>,
    sizer: NodeRef<Div>,
}

#[derive(Clone)]
struct GroupContext {
    id: String,
    force_mount: bool,
}

#[derive(Clone, Copy)]
enum Move {
    Item(isize),
    Group(isize),
    First,
    Last,
}

impl CommandState {
    fn filters(&self, search: &str) -> bool {
        let has_search = !search.is_empty();
        has_search && self.should_filter
    }

    fn score_of(entry: &ItemEntry, search: &str) -> f64 {
        let value = entry.value.get();
        if value.is_empty() {
            return 0.0;
        }
        command_score(&value, search, &entry.keywords)
    }

    fn shows(&self, entry: &ItemEntry, search: &str) -> bool {
        let filters = self.filters(search);
        if !filters {
            return true;
        }
        if entry.force_mount {
            return true;
        }
        let score = Self::score_of(entry, search);
        score > 0.0
    }

    fn shown_count(&self) -> usize {
        let is_mounted = self.mounted.get();
        if !is_mounted {
            return 0;
        }
        let search = self.search.get();
        let filters = self.filters(&search);
        self.items.with(|items| {
            if !filters {
                return items.len();
            }
            let matching = items.iter().filter(|entry| {
                let score = Self::score_of(entry, &search);
                score > 0.0
            });
            matching.count()
        })
    }

    fn shows_group(&self, group: &str, force_mount: bool) -> bool {
        let search = self.search.get();
        let filters = self.filters(&search);
        if !filters {
            return true;
        }
        if force_mount {
            return true;
        }
        self.items.with(|items| {
            items.iter().any(|entry| {
                let in_group = entry.group.as_deref() == Some(group);
                if !in_group {
                    return false;
                }
                let score = Self::score_of(entry, &search);
                score > 0.0
            })
        })
    }

    fn entry_of(&self, id: &str) -> Option<ItemEntry> {
        self.items.with_untracked(|items| {
            let found = items.iter().find(|entry| entry.id == id);
            found.cloned()
        })
    }

    fn selectable(&self) -> Vec<(Element, ItemEntry)> {
        let mut found = Vec::new();
        let Some(sizer) = self.sizer.get_untracked() else {
            return found;
        };
        let Ok(nodes) = sizer.query_selector_all(ITEM_SELECTOR) else {
            return found;
        };
        let search = self.search.get_untracked();
        for index in 0..nodes.length() {
            let node = nodes.item(index);
            let element = node.and_then(|node| node.dyn_into::<Element>().ok());
            let Some(element) = element else {
                continue;
            };
            let id = element.id();
            let Some(entry) = self.entry_of(&id) else {
                continue;
            };
            let is_disabled = entry.disabled.get_untracked();
            if is_disabled {
                continue;
            }
            let is_shown = untrack(|| self.shows(&entry, &search));
            if !is_shown {
                continue;
            }
            found.push((element, entry));
        }
        found
    }

    fn selected_id(&self) -> Option<String> {
        let value = self.value.get();
        if value.is_empty() {
            return None;
        }
        let search = self.search.get();
        self.items.with(|items| {
            let selected = items.iter().find(|entry| {
                let is_selected = entry.value.get() == value;
                is_selected && self.shows(entry, &search)
            });
            selected.map(|entry| entry.id.clone())
        })
    }

    fn holds_selected_item(&self) -> bool {
        let value = self.value.get_untracked();
        self.items.with_untracked(|items| {
            let mut items = items.iter();
            items.any(|entry| entry.value.get_untracked() == value)
        })
    }

    fn select(&self, value: String, scrolls: bool) {
        let unchanged = self.value.with_untracked(|current| *current == value);
        if unchanged {
            return;
        }
        self.keep_focus_in_input();
        self.value.set(value.clone());
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.run(value);
        }
        if scrolls {
            self.scroll_selected_into_view();
        }
    }

    fn keep_focus_in_input(&self) {
        let active = document().active_element();
        let Some(active) = active else {
            return;
        };
        let in_input = active.has_attribute(INPUT_ATTRIBUTE);
        let in_root = active.has_attribute(ROOT_ATTRIBUTE);
        let keeps = in_input || in_root;
        if !keeps {
            return;
        }
        let input_id = self.input_id.get_value();
        let input = element_by_id(&input_id);
        let list_id = self.list_id.get_value();
        let target = input.or_else(|| element_by_id(&list_id));
        let target = target.and_then(|element| element.dyn_into::<HtmlElement>().ok());
        if let Some(target) = target {
            let _ = target.focus();
        }
    }

    fn scroll_selected_into_view(&self) {
        let selected = untrack(|| self.selected_id());
        let Some(selected) = selected else {
            return;
        };
        let Some(element) = element_by_id(&selected) else {
            return;
        };
        let used_root = element.closest(IN_USE_SELECTOR).ok().flatten();
        if used_root.is_none() {
            return;
        }
        let parent = element.parent_element();
        let first = parent.and_then(|parent| parent.first_element_child());
        let is_first = first.is_some_and(|first| first == element);
        if is_first {
            let group = element.closest(GROUP_SELECTOR).ok().flatten();
            let heading =
                group.and_then(|group| group.query_selector(GROUP_HEADING_SELECTOR).ok().flatten());
            if let Some(heading) = heading {
                scroll_into_view(&heading);
            }
        }
        scroll_into_view(&element);
    }

    fn select_first(&self) {
        let selectable = self.selectable();
        let first = selectable.first();
        let value = first.map(|(_, entry)| entry.value.get_untracked());
        self.select(value.unwrap_or_default(), true);
    }

    fn select_at(&self, selectable: &[(Element, ItemEntry)], index: Option<usize>) {
        let Some(index) = index else {
            return;
        };
        let Some((_, entry)) = selectable.get(index) else {
            return;
        };
        let value = entry.value.get_untracked();
        self.select(value, true);
    }

    fn selected_index(&self, selectable: &[(Element, ItemEntry)]) -> Option<usize> {
        let selected = untrack(|| self.selected_id())?;
        selectable
            .iter()
            .position(|(_, entry)| entry.id == selected)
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

    fn move_to_group(&self, selectable: &[(Element, ItemEntry)], delta: isize) {
        let current = self.selected_index(selectable);
        let selected = current.and_then(|index| selectable.get(index));
        let mut group =
            selected.and_then(|(element, _)| element.closest(GROUP_SELECTOR).ok().flatten());
        while let Some(from) = group {
            let next = sibling_group(&from, delta);
            let Some(next) = next else {
                break;
            };
            let first = selectable
                .iter()
                .position(|(element, _)| next.contains(Some(element.as_ref())));
            if first.is_some() {
                self.select_at(selectable, first);
                return;
            }
            group = Some(next);
        }
        let count = selectable.len();
        let target = stepped_index(count, current, delta, self.loops);
        self.select_at(selectable, target);
    }

    fn run_selected(&self) {
        let selected = untrack(|| self.selected_id());
        let Some(selected) = selected else {
            return;
        };
        let Some(entry) = self.entry_of(&selected) else {
            return;
        };
        let value = entry.value.get_untracked();
        self.select(value.clone(), false);
        if let Some(on_select) = entry.on_select {
            on_select.run(value);
        }
    }

    fn sort(&self, search: &str) {
        let filters = self.filters(search);
        if !filters {
            return;
        }
        let Some(sizer) = self.sizer.get_untracked() else {
            return;
        };
        let mut ranked: Vec<(Element, f64)> = Vec::new();
        for (element, entry) in self.selectable() {
            let score = untrack(|| Self::score_of(&entry, search));
            ranked.push((element, score));
        }
        ranked.sort_by(|left, right| right.1.total_cmp(&left.1));
        for (element, _) in ranked {
            let container = element.closest(GROUP_ITEMS_SELECTOR).ok().flatten();
            let parent: Element = container.unwrap_or_else(|| sizer.clone().into());
            let is_child = element
                .parent_element()
                .is_some_and(|current| current == parent);
            let moved = if is_child {
                Some(element.clone())
            } else {
                element.closest(GROUP_ITEMS_CHILD_SELECTOR).ok().flatten()
            };
            let Some(moved) = moved else {
                continue;
            };
            let _ = parent.append_child(&moved);
        }
    }
}

fn element_by_id(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}

fn scroll_into_view(element: &Element) {
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

fn sibling_group(group: &Element, delta: isize) -> Option<Element> {
    let forward = delta > 0;
    let mut sibling = next_sibling(group, forward);
    while let Some(candidate) = sibling {
        let is_group = candidate.matches(GROUP_SELECTOR).unwrap_or(false);
        if is_group {
            return Some(candidate);
        }
        sibling = next_sibling(&candidate, forward);
    }
    None
}

fn next_sibling(element: &Element, forward: bool) -> Option<Element> {
    if forward {
        return element.next_element_sibling();
    }
    element.previous_element_sibling()
}

fn move_of(event: &KeyboardEvent, vim_bindings: bool) -> Option<Move> {
    let key = event.key();
    let with_ctrl = event.ctrl_key();
    let vim = vim_bindings && with_ctrl;
    let is_vim_down = vim && matches!(key.as_str(), "n" | "j");
    let is_vim_up = vim && matches!(key.as_str(), "p" | "k");
    let is_down = key == "ArrowDown";
    let is_up = key == "ArrowUp";
    let goes_down = is_down || is_vim_down;
    let goes_up = is_up || is_vim_up;
    if goes_down {
        return Some(vertical_move(event, 1));
    }
    if goes_up {
        return Some(vertical_move(event, -1));
    }
    match key.as_str() {
        "Home" => Some(Move::First),
        "End" => Some(Move::Last),
        _ => None,
    }
}

fn vertical_move(event: &KeyboardEvent, delta: isize) -> Move {
    if event.meta_key() {
        if delta > 0 {
            return Move::Last;
        }
        return Move::First;
    }
    if event.alt_key() {
        return Move::Group(delta);
    }
    Move::Item(delta)
}

fn use_state() -> CommandState {
    expect_context::<CommandState>()
}

#[component]
pub fn CommandRoot(
    #[prop(into, optional)] label: String,
    #[prop(optional, default = true)] should_filter: bool,
    #[prop(optional)] loops: bool,
    #[prop(optional)] disable_pointer_selection: bool,
    #[prop(optional, default = true)] vim_bindings: bool,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let state = CommandState {
        search: RwSignal::new(String::new()),
        value: RwSignal::new(String::new()),
        items: RwSignal::new(Vec::new()),
        mounted: RwSignal::new(false),
        should_filter,
        loops,
        disable_pointer_selection,
        on_value_change,
        list_id: StoredValue::new(command_id()),
        input_id: StoredValue::new(command_id()),
        label_id: StoredValue::new(command_id()),
        sizer: NodeRef::new(),
    };
    follow_items(state);
    let on_keydown = move |event: KeyboardEvent| {
        let is_composing = event.is_composing();
        let is_ime = event.key_code() == 229;
        let ignored = event.default_prevented() || is_composing || is_ime;
        if ignored {
            return;
        }
        let is_enter = event.key() == "Enter";
        if is_enter {
            event.prevent_default();
            state.run_selected();
            return;
        }
        let step = move_of(&event, vim_bindings);
        let Some(step) = step else {
            return;
        };
        event.prevent_default();
        state.move_selection(step);
    };
    let input_id = state.input_id.get_value();
    let label_id = state.label_id.get_value();
    let has_label = !label.is_empty();
    let label_text = has_label.then_some(label);
    view! {
        <div tabindex="-1" class=move || class.get() cmdk-root="" on:keydown=on_keydown>
            <label cmdk-label="" for=input_id id=label_id style=LABEL_STYLE>
                {label_text}
            </label>
            <Provider value=state>{children()}</Provider>
        </div>
    }
}

fn follow_items(state: CommandState) {
    Effect::new(move |previous: Option<String>| {
        let search = state.search.get();
        state.items.with(|items| {
            for entry in items {
                entry.value.track();
            }
        });
        let was_mounted = state.mounted.get_untracked();
        if !was_mounted {
            state.mounted.set(true);
        }
        state.sort(&search);
        let search_changed = previous.as_ref() != Some(&search);
        let has_no_value = state.value.with_untracked(String::is_empty);
        let has_lost_item = !state.holds_selected_item();
        let selects_first = search_changed || has_no_value || has_lost_item;
        if selects_first {
            state.select_first();
        }
        search
    });
}

#[component]
pub fn CommandInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
) -> impl IntoView {
    let state = use_state();
    let node = NodeRef::<Input>::new();
    Effect::new(move |_| {
        let Some(held) = value.get() else {
            return;
        };
        let is_same = state.search.with_untracked(|search| *search == held);
        if is_same {
            return;
        }
        state.search.set(held);
    });
    let shown = move || {
        let held = value.get();
        held.unwrap_or_else(|| state.search.get())
    };
    let on_input = move |event: web_sys::Event| {
        let input = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok());
        let Some(input) = input else {
            return;
        };
        let typed = input.value();
        let held = value.get_untracked();
        let is_held = held.is_some();
        if !is_held {
            state.search.set(typed.clone());
        }
        if let Some(callback) = on_value_change {
            callback.run(typed);
        }
    };
    let selected_id = move || state.selected_id();
    let list_id = state.list_id.get_value();
    let label_id = state.label_id.get_value();
    let input_id = state.input_id.get_value();
    view! {
        <input
            node_ref=node
            class=move || class.get()
            placeholder=move || placeholder.get()
            cmdk-input=""
            autocomplete="off"
            {..custom_attribute(AUTOCORRECT, OFF)}
            spellcheck="false"
            aria-autocomplete="list"
            role="combobox"
            aria-expanded="true"
            aria-controls=list_id
            aria-labelledby=label_id
            aria-activedescendant=selected_id
            id=input_id
            type="text"
            value=shown
            prop:value=shown
            on:input=on_input
        />
    }
}

#[component]
pub fn CommandList(
    #[prop(into, optional, default = "Suggestions".into())] label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let state = use_state();
    let list = NodeRef::<Div>::new();
    follow_height(list, state.sizer);
    let selected_id = move || state.selected_id();
    let list_id = state.list_id.get_value();
    view! {
        <div
            node_ref=list
            class=move || class.get()
            cmdk-list=""
            role="listbox"
            tabindex="-1"
            aria-activedescendant=selected_id
            aria-label=label
            id=list_id
        >
            <div node_ref=state.sizer cmdk-list-sizer="">
                {children()}
            </div>
        </div>
    }
}

fn follow_height(list: NodeRef<Div>, sizer: NodeRef<Div>) {
    use leptos::wasm_bindgen::closure::Closure;
    use web_sys::ResizeObserver;
    let observer = StoredValue::new_local(None::<(ResizeObserver, Closure<dyn Fn()>)>);
    Effect::new(move |_| {
        let Some(list) = list.get() else {
            return;
        };
        let Some(sizer) = sizer.get() else {
            return;
        };
        let measured = sizer.clone();
        let callback = Closure::<dyn Fn()>::new(move || {
            let list = list.clone();
            let measured = measured.clone();
            request_animation_frame(move || {
                let height = f64::from(measured.offset_height());
                let value = format!("{height:.1}px");
                let style = HtmlElement::style(&list);
                let _ = style.set_property(LIST_HEIGHT, &value);
            });
        });
        let function = callback.as_ref().unchecked_ref();
        let Ok(resize) = ResizeObserver::new(function) else {
            return;
        };
        resize.observe(&sizer);
        observer.set_value(Some((resize, callback)));
    });
    on_cleanup(move || {
        let held = observer.try_update_value(Option::take).flatten();
        if let Some((resize, _)) = held {
            resize.disconnect();
        }
    });
}

#[component]
pub fn CommandEmpty(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let state = use_state();
    let is_empty = move || state.shown_count() == 0;
    view! {
        <Show when=is_empty>
            <div class=move || class.get() cmdk-empty="" role="presentation">
                {children()}
            </div>
        </Show>
    }
}

#[component]
pub fn CommandGroup(
    #[prop(into, optional)] heading: Option<String>,
    #[prop(into, optional)] value: Option<String>,
    #[prop(optional)] force_mount: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let state = use_state();
    let id = command_id();
    let heading_id = command_id();
    let group = GroupContext {
        id: id.clone(),
        force_mount,
    };
    let shown_id = id.clone();
    let is_hidden = move || {
        let shows = state.shows_group(&shown_id, force_mount);
        !shows
    };
    let group_value = value.or_else(|| heading.clone());
    let data_value = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        data_value.set(group_value.clone());
    });
    let labelled_by = heading.is_some().then(|| heading_id.clone());
    let heading_view = heading.map(|heading| {
        view! {
            <div cmdk-group-heading="" aria-hidden="true" id=heading_id>
                {heading}
            </div>
        }
    });
    view! {
        <div
            class=move || class.get()
            cmdk-group=""
            role="presentation"
            hidden=is_hidden
            data-value=move || data_value.get()
        >
            {heading_view}
            <div cmdk-group-items="" role="group" aria-labelledby=labelled_by>
                <Provider value=group>{children()}</Provider>
            </div>
        </div>
    }
}

#[component]
pub fn CommandSeparator(
    #[prop(optional)] always_render: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let state = use_state();
    let is_hidden = move || {
        let has_search = state.search.with(|search| !search.is_empty());
        has_search && !always_render
    };
    view! { <div class=move || class.get() cmdk-separator="" role="presentation" hidden=is_hidden></div> }
}

#[component]
pub fn CommandItem(
    #[prop(into, optional)] value: Option<String>,
    #[prop(into, optional)] keywords: Vec<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] force_mount: bool,
    #[prop(into, optional)] on_select: Option<Callback<String>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let state = use_state();
    let group = use_context::<GroupContext>();
    let id = command_id();
    let node = NodeRef::<Div>::new();
    let given = value.map(|value| value.trim().to_string());
    let item_value = RwSignal::new(given.clone().unwrap_or_default());
    let shows_whatever = group.as_ref().is_some_and(|group| group.force_mount);
    let entry = ItemEntry {
        id: id.clone(),
        value: item_value,
        keywords: keywords
            .iter()
            .map(|keyword| keyword.trim().to_string())
            .collect(),
        group: group.map(|group| group.id),
        disabled,
        force_mount: force_mount || shows_whatever,
        on_select,
    };
    let shown_entry = entry.clone();
    state.items.update(|items| items.push(entry));
    let removed_id = id.clone();
    on_cleanup(move || {
        let _ = state
            .items
            .try_update(|items| items.retain(|entry| entry.id != removed_id));
    });
    let is_mounted = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        if given.is_none() {
            let text = element.text_content().unwrap_or_default();
            item_value.set(text.trim().to_string());
        }
        is_mounted.set(true);
    });
    let is_hidden = move || {
        let search = state.search.get();
        let shows = state.shows(&shown_entry, &search);
        !shows
    };
    let is_selected = move || {
        let value = state.value.get();
        let has_value = !value.is_empty();
        has_value && value == item_value.get()
    };
    let selected_text = move || bool_text(is_selected());
    let disabled_text = move || bool_text(disabled.get());
    let data_value = move || is_mounted.get().then(|| item_value.get());
    let choose = move |scrolls: bool| {
        let value = item_value.get_untracked();
        state.select(value, scrolls);
    };
    let on_pointermove = move |_| {
        let ignores = disabled.get_untracked() || state.disable_pointer_selection;
        if ignores {
            return;
        }
        choose(false);
    };
    let on_click = move |_| {
        if disabled.get_untracked() {
            return;
        }
        choose(false);
        if let Some(on_select) = on_select {
            on_select.run(item_value.get_untracked());
        }
    };
    view! {
        <div
            node_ref=node
            class=move || class.get()
            id=id
            cmdk-item=""
            role="option"
            aria-disabled=disabled_text
            aria-selected=selected_text
            data-disabled=disabled_text
            data-selected=selected_text
            data-value=data_value
            hidden=is_hidden
            on:pointermove=on_pointermove
            on:click=on_click
        >
            {children()}
        </div>
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    fn search_seen(probe: OwnerProbe) -> Option<RwSignal<String>> {
        let seen = probe.read::<CommandState>();
        seen.map(|state| state.search)
    }

    fn group_seen(probe: OwnerProbe) -> Option<String> {
        let seen = probe.read::<GroupContext>();
        seen.map(|group| group.id)
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {

                <CommandRoot>{first.keep()}</CommandRoot>
                <CommandRoot>{second.keep()}</CommandRoot>
                {after.keep()}

        };
        let first_seen = search_seen(first);
        let second_seen = search_seen(second);
        assert!(first_seen.is_some());
        assert!(second_seen.is_some());
        assert_ne!(first_seen, second_seen);
        assert_eq!(search_seen(after), None);
    }

    #[test]
    fn sibling_groups_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <CommandRoot>
                <CommandGroup>{first.keep()}</CommandGroup>
                <CommandGroup>{second.keep()}</CommandGroup>
                {after.keep()}
            </CommandRoot>
        };
        let first_seen = group_seen(first);
        let second_seen = group_seen(second);
        assert!(first_seen.is_some());
        assert!(second_seen.is_some());
        assert_ne!(first_seen, second_seen);
        assert_eq!(group_seen(after), None);
    }
}
