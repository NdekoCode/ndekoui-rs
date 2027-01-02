use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpRightIcon, ChevronDownIcon, CircleDashedIcon, FolderIcon, HistoryIcon, LayersIcon,
    SearchIcon, UserIcon, XIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::motion::{SwapKind, row_variants_of};
use super::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FilterKey {
    Status,
    Assignee,
    Project,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FilterOption {
    value: &'static str,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Filters {
    status: Option<&'static str>,
    assignee: Option<&'static str>,
    project: Option<&'static str>,
}

impl Filters {
    fn value_of(&self, key: FilterKey) -> Option<&'static str> {
        match key {
            FilterKey::Status => self.status,
            FilterKey::Assignee => self.assignee,
            FilterKey::Project => self.project,
        }
    }

    fn set(&mut self, key: FilterKey, value: Option<&'static str>) {
        let slot = match key {
            FilterKey::Status => &mut self.status,
            FilterKey::Assignee => &mut self.assignee,
            FilterKey::Project => &mut self.project,
        };
        *slot = value;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RecentSearch {
    id: String,
    text: String,
    scope: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    CircleDashed,
    User,
    Folder,
    Layers,
}

struct Filter {
    key: FilterKey,
    label: &'static str,
    glyph: Glyph,
    options: &'static [FilterOption],
}

#[derive(PartialEq, Clone)]
struct Suggestion {
    id: &'static str,
    label: &'static str,
    line: &'static str,
    color: &'static str,
    glyph: Glyph,
}

const ANY: &str = "any";

const STATUS_OPTIONS: [FilterOption; 4] = [
    FilterOption {
        value: "todo",
        label: "Todo",
    },
    FilterOption {
        value: "in-progress",
        label: "In progress",
    },
    FilterOption {
        value: "in-review",
        label: "In review",
    },
    FilterOption {
        value: "done",
        label: "Done",
    },
];

const ASSIGNEE_OPTIONS: [FilterOption; 4] = [
    FilterOption {
        value: "amara",
        label: "Amara",
    },
    FilterOption {
        value: "lucas",
        label: "Lucas",
    },
    FilterOption {
        value: "priya",
        label: "Priya",
    },
    FilterOption {
        value: "mateo",
        label: "Mateo",
    },
];

const PROJECT_OPTIONS: [FilterOption; 3] = [
    FilterOption {
        value: "onboarding",
        label: "Onboarding",
    },
    FilterOption {
        value: "billing",
        label: "Billing",
    },
    FilterOption {
        value: "reports",
        label: "Reports",
    },
];

const FILTERS: [Filter; 3] = [
    Filter {
        key: FilterKey::Status,
        label: "Status",
        glyph: Glyph::CircleDashed,
        options: &STATUS_OPTIONS,
    },
    Filter {
        key: FilterKey::Assignee,
        label: "Assignee",
        glyph: Glyph::User,
        options: &ASSIGNEE_OPTIONS,
    },
    Filter {
        key: FilterKey::Project,
        label: "Project",
        glyph: Glyph::Folder,
        options: &PROJECT_OPTIONS,
    },
];

const FIRST_FILTERS: Filters = Filters {
    status: None,
    assignee: None,
    project: Some("billing"),
};

const FIRST_RECENT: [(&str, &str, &str); 4] = [
    ("recent-1", "invoice rounding", "Billing · Mateo"),
    ("recent-2", "onboarding checklist", "In progress"),
    ("recent-3", "timesheet export", "Reports"),
    ("recent-4", "contrast audit", "Done · Amara"),
];

const SUGGESTIONS: [Suggestion; 3] = [
    Suggestion {
        id: "onboarding",
        label: "Onboarding",
        line: "Project · 14 open tasks",
        color: "var(--primary)",
        glyph: Glyph::Folder,
    },
    Suggestion {
        id: "billing",
        label: "Billing",
        line: "Project · 6 open tasks",
        color: "var(--success)",
        glyph: Glyph::Folder,
    },
    Suggestion {
        id: "my-week",
        label: "Due this week",
        line: "Saved view · yours",
        color: "var(--warning)",
        glyph: Glyph::Layers,
    },
];

fn search_glyph_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_2p5()
        .size_4()
        .translate_y(relative(-0.5))
}

fn recent_button_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn keep_button_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn suggestion_link_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const EMPTY_LINE: &str = "No recent searches. What you search for with Enter shows up here";

fn first_recent() -> Vec<RecentSearch> {
    let searches = FIRST_RECENT.iter().map(|(id, text, scope)| RecentSearch {
        id: id.to_string(),
        text: text.to_string(),
        scope: scope.to_string(),
    });
    searches.collect()
}

fn label_of_option(options: &[FilterOption], value: Option<&str>) -> Option<&'static str> {
    let value = value?;
    let mut candidates = options.iter();
    let option = candidates.find(|candidate| candidate.value == value);
    option.map(|option| option.label)
}

fn pill_label_of(label: &str, picked_label: Option<&str>) -> String {
    let Some(picked_label) = picked_label else {
        return label.to_string();
    };
    format!("{label}: {picked_label}")
}

fn scope_of(filters: &Filters) -> String {
    let mut labels = Vec::new();
    for filter in FILTERS.iter() {
        let value = filters.value_of(filter.key);
        let picked = label_of_option(filter.options, value);
        if let Some(picked) = picked {
            labels.push(picked);
        }
    }
    if labels.is_empty() {
        return "Everywhere".to_string();
    }
    labels.join(" · ")
}

fn recent_count_label_of(count: usize) -> String {
    if count == 0 {
        return "Nothing kept on this device".to_string();
    }
    if count == 1 {
        return "1 search kept on this device".to_string();
    }
    format!("{count} searches kept on this device")
}

fn trigger_tone_of(is_set: bool) -> Look {
    if is_set {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new()
}

fn matching_of(searches: &[RecentSearch], lowered: &str) -> Vec<RecentSearch> {
    let matching = searches
        .iter()
        .filter(|search| search.text.contains(lowered));
    matching.cloned().collect()
}

fn keep_first(searches: &mut Vec<RecentSearch>, kept: RecentSearch) {
    searches.retain(|search| search.text != kept.text);
    searches.insert(0, kept);
}

fn filter_glyph_of(glyph: Glyph) -> AnyElement {
    match glyph {
        Glyph::CircleDashed => CircleDashedIcon::new().into_any_element(),
        Glyph::User => UserIcon::new().into_any_element(),
        Glyph::Folder => FolderIcon::new().into_any_element(),
        Glyph::Layers => LayersIcon::new().into_any_element(),
    }
}

fn suggestion_glyph_of(glyph: Glyph) -> AnyElement {
    match glyph {
        Glyph::CircleDashed => CircleDashedIcon::new()
            .look(Look::new().size_3())
            .stroke_width(2.25)
            .into_any_element(),
        Glyph::User => UserIcon::new()
            .look(Look::new().size_3())
            .stroke_width(2.25)
            .into_any_element(),
        Glyph::Folder => FolderIcon::new()
            .look(Look::new().size_3())
            .stroke_width(2.25)
            .into_any_element(),
        Glyph::Layers => LayersIcon::new()
            .look(Look::new().size_3())
            .stroke_width(2.25)
            .into_any_element(),
    }
}

fn option_value_of(options: &[FilterOption], next_value: &str) -> Option<&'static str> {
    let mut candidates = options.iter();
    let option = candidates.find(|candidate| candidate.value == next_value);
    option.map(|option| option.value)
}

struct FilterPill {
    key: Key,
    label: &'static str,
    glyph: Glyph,
    options: &'static [FilterOption],
    value: Option<&'static str>,
    on_change: EventHandler<Option<&'static str>>,
}

component!(FilterPill);

impl FilterPill {
    #[track_caller]
    pub fn new(glyph: Glyph, options: &'static [FilterOption]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            glyph,
            options,
            value: None,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = Some(value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Option<&'static str>) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for FilterPill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            glyph,
            options,
            value,
            on_change,
            ..
        } = self;

        let picked_label = label_of_option(options, value);
        let is_set = picked_label.is_some();
        let pill_label = pill_label_of(label, picked_label);
        let menu_value = value.unwrap_or(ANY);
        let variants = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        let trigger_look = cn([variants, trigger_tone_of(is_set)]);
        let change_value = {
            let options = options;
            move |next_value: String| {
                let picked = option_value_of(options, &next_value);
                on_change.call(picked);
            }
        };
        let any_label = format!("Any {}", label.to_lowercase());
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .child(filter_glyph_of(glyph))
                    .child(
                        AnimatedSize::new()
                            .axis(SizeAxis::Width)
                            .r#as(AnimatedSizeAs::Span)
                            .child(
                                Swap::new()
                                    .swap_key(pill_label.clone())
                                    .kind(SwapKind::Label)
                                    .content(move || pill_label.clone()),
                            ),
                    )
                    .child(
                        ChevronDownIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
                    ),
            )
            .child(
                DropdownMenuContent::new().look(Look::new().w_48()).child(
                    DropdownMenuRadioGroup::new()
                        .value(menu_value)
                        .on_value_change(change_value)
                        .child(DropdownMenuRadioItem::new().value(ANY).child(any_label))
                        .children(options.iter().map(|option| {
                            DropdownMenuRadioItem::new()
                                .key(option.value)
                                .value(option.value)
                                .child(option.label)
                        })),
                ),
            )
    }
}

struct RecentRow {
    key: Key,
    search: RecentSearch,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_run: EventHandler<String>,
    on_remove: EventHandler<String>,
}

component!(RecentRow);

impl RecentRow {
    #[track_caller]
    pub fn new(search: RecentSearch, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            search,
            presence,
            motion,
            on_run: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_run(mut self, on_run: impl Fn(String) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for RecentRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            search,
            presence,
            motion,
            on_run,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let remove_label = format!("Remove “{}” from recent searches", search.text);
        let text = search.text.clone();
        let id = search.id.clone();
        div()
            .look(presence.look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .items_center()
                            .gap_1()
                            .rounded(theme().radius_md)
                            .pr_1()
                            .hover(|look| look.bg(theme().foreground.opacity(0.03))),
                    )
                    .child(
                        html::button()
                            .look(recent_button_look())
                            .on_click(move |_| on_run.call(text.clone()))
                            .child(
                                HistoryIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().truncate().text_size(px(13.0)))
                                    .child(search.text.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(search.scope.clone()),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(id.clone()))
                            .child(XIcon::new()),
                    ),
            )
            .carried(presence)
    }
}

struct SuggestionRow {
    key: Key,
    suggestion: &'static Suggestion,
}

component!(SuggestionRow);

impl SuggestionRow {
    #[track_caller]
    pub fn new(suggestion: &'static Suggestion) -> Self {
        Self {
            key: Key::here(),
            suggestion,
        }
    }
}

impl RenderOnce for SuggestionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { suggestion, .. } = self;

        let gem_style = Look::new().var("gem", css_color(suggestion.color));
        div().child(
            html::anchor()
                .look(suggestion_link_look())
                .href("#")
                .child(
                    div()
                        .look(cn([
                            gem_style,
                            Look::new()
                                .using(|look, vars| {
                                    look.gem_plate(vars.color_or("gem", vars.current()))
                                })
                                .flex()
                                .size_5()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded(px(5.0)),
                        ]))
                        .child(suggestion_glyph_of(suggestion.glyph)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .items_baseline()
                                .gap_2(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(suggestion.label),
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
                                .child(suggestion.line),
                        ),
                )
                .child(
                    ArrowUpRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                ),
        )
    }
}

struct RecentSection {
    key: Key,
    recent: Signal<Vec<RecentSearch>>,
    motion: PresenceMotion,
    on_run: EventHandler<String>,
}

component!(RecentSection);

impl RecentSection {
    #[track_caller]
    pub fn new(recent: Signal<Vec<RecentSearch>>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            recent,
            motion,
            on_run: Callback::new(|_| {}),
        }
    }

    pub fn on_run(mut self, on_run: impl Fn(String) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
        self
    }
}

impl RenderOnce for RecentSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            recent,
            motion,
            on_run,
            ..
        } = self;

        let recent = recent;
        let searches = recent();
        let has_recent = !searches.is_empty();
        let rows = use_presence_list(
            window,
            cx,
            &searches,
            |search: &RecentSearch| search.id.clone(),
            PresenceMode::Sync,
        );
        let recent_rows = rows.rows();
        let empty = use_presence(window, cx, !has_recent, motion);
        let remove_search = {
            let recent = recent.clone();
            move |search_id: String| {
                let mut list = recent.write();
                list.retain(|search| search.id != search_id);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .role(Role::Region)
            .aria_label("Recent searches")
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Recent"),
                    )
                    .when(has_recent, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground).ml_auto())
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| recent.set(Vec::new()))
                                .child("Clear all"),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_col())
                    .role(Role::List)
                    .children(recent_rows.into_iter().map(|row| {
                        RecentRow::new(row.item, row.presence, motion)
                            .key(row.key.clone())
                            .on_run({
                                let on_run = on_run.clone();
                                move |event| on_run.call(event)
                            })
                            .on_remove(remove_search)
                    })),
            )
            .when(empty.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            empty.look(),
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        ]))
                        .child(EMPTY_LINE)
                        .carried(empty),
                )
            })
    }
}

struct RecentSearchesContent {
    key: Key,
}

roots!(RecentSearchesContent);

impl RecentSearchesContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for RecentSearchesContent {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let query = use_signal(window, cx, String::new);
        let filters = use_signal(window, cx, || FIRST_FILTERS);
        let recent = use_signal(window, cx, first_recent);
        let next_id = use_signal(window, cx, || FIRST_RECENT.len() + 1);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let typed_query = query();
        let typed = typed_query.trim().to_string();
        let has_query = !typed.is_empty();
        let current_filters = filters();
        let scope = scope_of(&current_filters);
        let lowered = typed.to_lowercase();
        let matching_recent = matching_of(&recent.read(), &lowered);
        let has_matching_recent = !matching_recent.is_empty();
        let shows_matching_recent = has_query && has_matching_recent;
        let search_line = format!("Search for “{typed}”");
        let count_label = recent_count_label_of(recent.read().len());
        let kept_text = lowered.clone();
        let kept_scope = scope.clone();
        let keep_search = {
            let has_query = has_query.clone();
            let query = query.clone();
            let recent = recent.clone();
            move || {
                if !has_query {
                    return;
                }
                let id = format!("recent-{}", next_id.peek());
                let kept = RecentSearch {
                    id,
                    text: kept_text.clone(),
                    scope: kept_scope.clone(),
                };
                keep_first(&mut recent.write(), kept);
                *next_id.write() += 1;
                query.set(String::new());
            }
        };
        let keep_on_enter = keep_search.clone();
        let handle_key_down = move |event: KeyDownEvent| {
            if html::key_of(&event) == WebKey::Enter {
                prevent_default();
                keep_on_enter();
            }
        };
        let change_query = {
            let query = query.clone();
            move |next_query: String| query.set(next_query)
        };
        let run_search = {
            let query = query.clone();
            move |text: String| query.set(text)
        };
        Roots::new()
            .child(
                ModalHeader::new()
                    .child(ModalTitle::new().child("Search"))
                    .child(
                        ModalDescription::new()
                            .child("Tasks, people and projects of the Lattice workspace"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(SearchIcon::new().look(search_glyph_look()))
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .value(query.to_string())
                                    .placeholder("Search tasks, people and projects")
                                    .aria_label("Search the workspace")
                                    .on_value_change(change_query)
                                    .on_key_down(handle_key_down),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                            .children(FILTERS.iter().map(|filter| {
                                FilterPill::new(filter.glyph, filter.options)
                                    .key(filter.label)
                                    .label(filter.label)
                                    .when_some(
                                        current_filters.value_of(filter.key),
                                        |parent, value| parent.value(value),
                                    )
                                    .on_change({
                                        let filters = filters.clone();
                                        move |next_value: Option<&'static str>| {
                                            filters.write().set(filter.key, next_value);
                                        }
                                    })
                            })),
                    ),
            )
            .when(has_query, |parent| {
                parent.child(
                    div()
                        .look(Look::new().mx_neg_2().flex().flex_col().gap_0p5())
                        .role(Role::Region)
                        .aria_label("Search")
                        .child(
                            html::button()
                                .look(keep_button_look())
                                .on_click(move |_| keep_search())
                                .child(
                                    SearchIcon::new().look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .size_4()
                                            .flex_shrink_0(),
                                    ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().truncate().text_size(px(13.0)))
                                        .child(search_line),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(scope),
                                ),
                        )
                        .when(shows_matching_recent, |parent| {
                            parent.child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .children(matching_recent.into_iter().map(|search| {
                                        div().id(search.id.clone()).child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .h_9()
                                                        .items_center()
                                                        .gap_2p5()
                                                        .px_2()
                                                        .text_size(px(13.0)),
                                                )
                                                .child(
                                                    HistoryIcon::new()
                                                        .look(Look::new().size_4().flex_shrink_0()),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().foreground)
                                                                .truncate(),
                                                        )
                                                        .child(search.text.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex_shrink_0()
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(search.scope.clone()),
                                                ),
                                        )
                                    })),
                            )
                        }),
                )
            })
            .when(!has_query, |parent| {
                parent.child(RecentSection::new(recent, row_variants).on_run(run_search))
            })
            .when(!has_query, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .role(Role::Region)
                        .aria_label("Suggested")
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .h_7()
                                        .items_center()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Suggested"),
                        )
                        .child(
                            div()
                                .look(Look::new().mx_neg_2().flex().flex_col())
                                .role(Role::List)
                                .children(SUGGESTIONS.iter().map(|suggestion| {
                                    SuggestionRow::new(suggestion).key(suggestion.id)
                                })),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(Kbd::new().child("Enter"))
                            .child("to search and keep it in Recent"),
                    )
                    .child(div().look(Look::new().ml_auto()).child(count_label)),
            )
    }
}

fn recent_searches(_: ()) -> AnyElement {
    RecentSearchesContent::new().into_any_element()
}

pub struct Modal12 {
    key: Key,
}

component!(Modal12);
ndekoui_gpui::default_new!(Modal12);

#[allow(dead_code)]
impl Modal12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(recent_searches)
            .trigger_label("Open search")
            .size(ModalSize::Md)
    }
}
