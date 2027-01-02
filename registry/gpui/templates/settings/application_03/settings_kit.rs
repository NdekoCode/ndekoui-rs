use gpui::{Empty, Role};
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, Icon, LoaderCircleIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceList, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, TravelGroup, use_entering_presence_list, use_presence, use_presence_list,
    use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsPanel as TabsPanelPrimitive, TabsTab as TabsTabPrimitive,
};
use ndekoui_gpui::{Orientation, html};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

pub fn settings_surface_base_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn settings_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn row_label_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn tabs_look() -> Look {
    Look::new().flex().flex_col().gap_6().md(|look| {
        look.grid()
            .grid_columns(&[Track::Rem(11.0), Track::UpTo(42.0)])
            .items_start()
            .gap_10()
    })
}

fn tab_list_look() -> Look {
    Look::new()
        .relative()
        .mx_neg_4()
        .flex()
        .gap_1()
        .overflow_x_scroll()
        .px_4()
        .md(|look| {
            look.sticky()
                .top_10()
                .mx_0()
                .flex_col()
                .overflow_visible()
                .px_0()
        })
}

fn tab_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .relative()
        .z(10)
        .flex()
        .h_8()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("active", |look| look.text_color(theme().foreground))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn tab_indicator_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .using(|look, vars| {
            look.h(vars.px("active-tab-height"))
                .w(vars.px("active-tab-width"))
                .translate(vars.px("active-tab-left"), vars.px("active-tab-top"))
        })
        .rounded(theme().radius_md)
        .transition(Moves::MOVE | Moves::SIZE, 250, Curve::InOutStrong)
}

fn panel_look() -> Look {
    Look::new()
        .rounded(theme().radius_xl)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn segmented_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .w_fit()
        .items_center()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .p_0p5()
        .when_data("disabled", |look| look.opacity(0.5))
}

fn segment_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("checked", |look| look.text_color(theme().foreground))
        .when_data("disabled", |look| look.cursor_not_allowed())
}

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .absolute()
        .inset_0()
        .rounded(theme().radius_md)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.09)))
}

fn bar_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_full()
        .max_w(rems(28.0))
        .items_center()
        .gap_2()
        .rounded_full()
        .py_1p5()
        .pr_1p5()
        .pl_4()
}

fn error_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .overflow_hidden()
        .text_xs()
        .line_height(rems(1.0))
        .sm(|look| look.max_w_64().text_right())
}

const PANEL_KEY: &str = "panel";

const SAVE_DELAY_MS: u64 = 800;

const SAVED_HOLD_MS: u64 = 1100;

const STANDARD_EASE: CubicBezier = CubicBezier::new(0.2, 0.0, 0.0, 1.0);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, STANDARD_EASE);

const THUMB_TRAVEL: Transition = Transition::tween(0.2, STANDARD_EASE);

const INSTANT: Transition = Transition::Instant;

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const BAR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(12.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(8.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const PANEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(4.0),
    ..Target::NONE
};

const PANEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: PANEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: PANEL_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const DOT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.4),
    ..Target::NONE
};

const DOT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: DOT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: DOT_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const ERROR_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const ERROR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ERROR_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: ERROR_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn bar_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BAR_VARIANTS
}

fn panel_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PANEL_VARIANTS
}

fn error_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ERROR_VARIANTS
}

fn dot_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    DOT_VARIANTS
}

fn thumb_travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    THUMB_TRAVEL
}

pub fn described_by_of(has_error: bool, error_id: &str) -> Option<String> {
    if has_error {
        return Some(error_id.to_string());
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStatus {
    Idle,
    Saving,
    Saved,
}

pub trait SettingsValues: Clone + 'static {
    fn changed_keys(&self, draft: &Self) -> Vec<&'static str>;
}

fn status_after_edit_of(current: SaveStatus) -> SaveStatus {
    if current == SaveStatus::Saved {
        return SaveStatus::Idle;
    }
    current
}

pub struct SettingsDraft<V: SettingsValues> {
    saved: Signal<V>,
    draft: Signal<V>,
    pending: Signal<Option<V>>,
    status: Signal<SaveStatus>,
}

impl<V: SettingsValues> Clone for SettingsDraft<V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<V: SettingsValues> Copy for SettingsDraft<V> {}

impl<V: SettingsValues> SettingsDraft<V> {
    pub fn with_draft<R>(self, read: impl FnOnce(&V) -> R) -> R {
        let draft = self.draft.read();
        read(&draft)
    }

    pub fn with_saved<R>(self, read: impl FnOnce(&V) -> R) -> R {
        let saved = self.saved.read();
        read(&saved)
    }

    pub fn changed_keys(self) -> Vec<&'static str> {
        let saved = self.saved.read();
        let draft = self.draft.read();
        saved.changed_keys(&draft)
    }

    pub fn status(self) -> SaveStatus {
        self.status.cloned()
    }

    pub fn is_bar_shown(self) -> bool {
        let changed_keys = self.changed_keys();
        let has_changes = !changed_keys.is_empty();
        let is_settled = self.status() == SaveStatus::Idle;
        has_changes || !is_settled
    }

    pub fn change(self, edit: impl FnOnce(&mut V)) {
        let draft = self.draft;
        draft.with_mut(edit);
        let current = *self.status.peek();
        let next = status_after_edit_of(current);
        if next != current {
            let status = self.status;
            status.set(next);
        }
    }

    pub fn discard(self) {
        let saved = self.saved.peek().clone();
        let draft = self.draft;
        draft.set(saved);
    }

    pub fn save(self) {
        let is_saving = *self.status.peek() == SaveStatus::Saving;
        if is_saving {
            return;
        }
        let snapshot = self.draft.peek().clone();
        let pending = self.pending;
        let status = self.status;
        pending.set(Some(snapshot));
        status.set(SaveStatus::Saving);
    }
}

fn finish_saving<V: SettingsValues>(
    saved: Signal<V>,
    pending: Signal<Option<V>>,
    status: Signal<SaveStatus>,
    on_saved: EventHandler<V>,
) {
    let snapshot = pending.peek().clone();
    if let Some(values) = snapshot {
        saved.set(values.clone());
        on_saved.call(values);
    }
    status.set(SaveStatus::Saved);
}

#[track_caller]
pub fn use_settings_draft<V: SettingsValues>(
    window: &mut Window,
    cx: &mut App,
    initial_values: V,
    on_saved: EventHandler<V>,
) -> SettingsDraft<V> {
    let first_values = initial_values.clone();
    let saved = use_signal(window, cx, move || first_values);
    let draft = use_signal(window, cx, move || initial_values);
    let pending = use_signal(window, cx, || None::<V>);
    let status = use_signal(window, cx, || SaveStatus::Idle);
    use_cleanup_effect(window, cx, {
        let pending = pending.clone();
        let saved = saved.clone();
        let status = status.clone();
        move || {
            let is_saving = status() == SaveStatus::Saving;
            if !is_saving {
                return;
            }
            let finish = {
                let on_saved = on_saved.clone();
                let pending = pending.clone();
                let saved = saved.clone();
                let status = status.clone();
                move || finish_saving(saved, pending, status, on_saved.clone())
            };
            let timer = start_timeout(finish, SAVE_DELAY_MS);
            on_cleanup(move || timer.clear());
        }
    });
    use_cleanup_effect(window, cx, {
        let status = status.clone();
        move || {
            let is_saved = status() == SaveStatus::Saved;
            if !is_saved {
                return;
            }
            let timer = start_timeout(
                {
                    let status = status.clone();
                    move || status.set(SaveStatus::Idle)
                },
                SAVED_HOLD_MS,
            );
            on_cleanup(move || timer.clear());
        }
    });
    SettingsDraft {
        saved,
        draft,
        pending,
        status,
    }
}

pub fn has_change_in(changed_keys: &[&'static str], section_keys: &[&'static str]) -> bool {
    section_keys.iter().any(|key| changed_keys.contains(key))
}

pub struct SettingsPage {
    key: Key,
    title: &'static str,
    line: String,
    bar: AnyElement,
    children: Vec<AnyElement>,
}

component!(SettingsPage);
ndekoui_gpui::default_new!(SettingsPage);

#[allow(dead_code)]
impl SettingsPage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: String::new(),
            bar: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn bar(mut self, bar: impl IntoElement) -> Self {
        self.bar = bar.into_any_element();
        self
    }
}

impl ParentElement for SettingsPage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            bar,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .overflow_y_scroll(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(56.0))
                            .flex_1()
                            .flex_col()
                            .gap_6()
                            .px_4()
                            .py_8()
                            .md(|look| look.gap_8().px_6().py_10()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(line),
                            ),
                    )
                    .children(children),
            )
            .child(bar)
    }
}

#[derive(Clone, Copy)]
pub struct NavItem {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Icon,
    pub has_changes: bool,
}

struct UnsavedDot {
    key: Key,
    is_shown: bool,
}

component!(UnsavedDot);

impl UnsavedDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }
}

impl RenderOnce for UnsavedDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_shown, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = dot_variants_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_shown, motion);
        if presence.is_mounted() {
            div()
                .look(cn([
                    Look::new()
                        .bg(theme().primary)
                        .ml_auto()
                        .size_1p5()
                        .flex_shrink_0()
                        .rounded_full(),
                    presence.look(),
                ]))
                .child(div().look(Look::new().sr_only()).child("Unsaved changes"))
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

pub fn section_tabs(
    label: &'static str,
    items: &[NavItem],
    value: &'static str,
    on_value_change: impl Fn(&'static str) + 'static,
    children: AnyElement,
) -> AnyElement {
    let ids: Vec<&'static str> = items.iter().map(|item| item.id).collect();
    let change_value = move |next: String| {
        let found = ids.iter().find(|id| **id == next);
        if let Some(id) = found {
            on_value_change(id);
        }
    };
    TabsPrimitive::new()
        .look(tabs_look())
        .value(value)
        .on_value_change(change_value)
        .orientation(Orientation::Vertical)
        .child(
            TabsListPrimitive::new()
                .look(tab_list_look())
                .aria_label(label)
                .children(items.iter().map(|item| {
                    TabsTabPrimitive::new()
                        .key(item.id)
                        .look(tab_look())
                        .value(item.id)
                        .child((item.icon).draw().into_any_element())
                        .child(item.label)
                        .child(UnsavedDot::new().is_shown(item.has_changes))
                }))
                .child(TabsIndicatorPrimitive::new().look(tab_indicator_look())),
        )
        .child(children)
        .into_any_element()
}

fn panel_key_of(key: &&'static str) -> &'static str {
    key
}

#[track_caller]
fn use_panel_list(
    window: &mut Window,
    cx: &mut App,
    should_enter: bool,
) -> PresenceList<&'static str, &'static str> {
    let items = [PANEL_KEY];
    if should_enter {
        return use_entering_presence_list(window, cx, &items, panel_key_of, PresenceMode::Sync);
    }
    use_presence_list(window, cx, &items, panel_key_of, PresenceMode::Sync)
}

struct PanelRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(PanelRow);

impl PanelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            children: Vec::new(),
        }
    }
}

impl ParentElement for PanelRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PanelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex().flex_col().gap_8(), presence.look()]))
            .children(children)
            .carried(presence)
    }
}

struct PanelBody {
    key: Key,
    animates_in: bool,
    content: Drawing,
}

roots!(PanelBody);

impl PanelBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            animates_in: false,
            content: Drawing::default(),
        }
    }

    pub fn animates_in(mut self, animates_in: bool) -> Self {
        self.animates_in = animates_in;
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderRoots for PanelBody {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            animates_in,
            content,
            ..
        } = self;

        let should_enter = use_hook(window, cx, || animates_in);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = panel_variants_of(should_reduce_motion());
        let list = use_panel_list(window, cx, should_enter);
        let rows = list.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            PanelRow::new(row.presence, motion)
                .key(row.key)
                .child(content.clone())
        }))
    }
}

pub struct SectionPanel {
    key: Key,
    value: &'static str,
    animates_in: bool,
    content: Drawing,
}

component!(SectionPanel);
ndekoui_gpui::default_new!(SectionPanel);

#[allow(dead_code)]
impl SectionPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: "",
            animates_in: false,
            content: Drawing::default(),
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn animates_in(mut self, animates_in: bool) -> Self {
        self.animates_in = animates_in;
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderOnce for SectionPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            animates_in,
            content,
            ..
        } = self;

        TabsPanelPrimitive::new()
            .look(panel_look())
            .value(value)
            .children(
                PanelBody::new()
                    .animates_in(animates_in)
                    .content(move || content.clone())
                    .roots(window, cx),
            )
    }
}

pub struct SettingsSection {
    key: Key,
    title: &'static str,
    line: &'static str,
    children: Vec<AnyElement>,
}

component!(SettingsSection);
ndekoui_gpui::default_new!(SettingsSection);

#[allow(dead_code)]
impl SettingsSection {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: "",
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(line),
                            ),
                    ),
            )
            .child(div().look(settings_surface_look()).children(children))
    }
}

#[allow(dead_code)]
pub struct SettingsRow {
    key: Key,
    label: &'static str,
    line: AnyElement,
    label_id: Option<String>,
    line_id: Option<String>,
    html_for: Option<String>,
    children: Vec<AnyElement>,
}

component!(SettingsRow);
ndekoui_gpui::default_new!(SettingsRow);

#[allow(dead_code)]
impl SettingsRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: Empty.into_any_element(),
            label_id: None,
            line_id: None,
            html_for: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: impl IntoElement) -> Self {
        self.line = line.into_any_element();
        self
    }

    pub fn label_id(mut self, label_id: impl Into<String>) -> Self {
        self.label_id = Some(label_id.into());
        self
    }

    pub fn line_id(mut self, line_id: impl Into<String>) -> Self {
        self.line_id = Some(line_id.into());
        self
    }

    pub fn html_for(mut self, html_for: impl Into<String>) -> Self {
        self.html_for = Some(html_for.into());
        self
    }
}

impl ParentElement for SettingsRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            label_id,
            html_for,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h(rems(3.5))
                    .flex_col()
                    .gap_3()
                    .px_4()
                    .py_3()
                    .sm(|look| look.flex_row().items_center().justify_between().gap_6()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .map(|parent| {
                        if let Some(target) = html_for {
                            return parent.child(
                                html::label()
                                    .look(row_label_look())
                                    .when_some(label_id, |parent, text| parent.id(text))
                                    .r#for(target)
                                    .child(label),
                            );
                        }
                        parent.child(div().look(row_label_look()).child(label))
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .flex_col()
                            .sm(|look| look.items_end()),
                    )
                    .children(children),
            )
    }
}

fn save_label_of(status: SaveStatus) -> &'static str {
    match status {
        SaveStatus::Saving => "Saving",
        SaveStatus::Saved => "Saved",
        SaveStatus::Idle => "Save changes",
    }
}

fn save_glyphs_of(status: SaveStatus) -> Vec<SaveStatus> {
    if status == SaveStatus::Idle {
        return Vec::new();
    }
    vec![status]
}

fn save_glyph_of(status: SaveStatus) -> AnyElement {
    if status == SaveStatus::Saving {
        return LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element();
    }
    CheckIcon::new().into_any_element()
}

fn status_key_of(status: &SaveStatus) -> SaveStatus {
    *status
}

fn label_key_of(label: &&'static str) -> &'static str {
    label
}

struct GlyphRow {
    key: Key,
    status: SaveStatus,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(status: SaveStatus, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status,
            presence,
            motion,
        }
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(save_glyph_of(status))
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div().look(presence.look()).child(label).carried(presence)
    }
}

struct SaveButton {
    key: Key,
    status: SaveStatus,
    on_save: EventHandler<()>,
}

component!(SaveButton);

impl SaveButton {
    #[track_caller]
    pub fn new(status: SaveStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for SaveButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status, on_save, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion());
        let label = save_label_of(status);
        let glyphs = save_glyphs_of(status);
        let is_busy = status != SaveStatus::Idle;
        let glyph_list =
            use_presence_list(window, cx, &glyphs, status_key_of, PresenceMode::PopLayout);
        let label_list = use_swap(window, cx, &label, label_key_of);
        let glyph_rows = glyph_list.rows();
        let label_rows = label_list.rows();
        Button::new()
            .look(Look::new().when_data("disabled", |look| look.opacity(1.0)))
            .size(ButtonSize::Sm)
            .disabled(is_busy)
            .focusable_when_disabled(true)
            .on_click(move |_| on_save.call(()))
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .content_look(Look::new().relative().flex().items_center().gap_1p5())
                    .children(glyph_rows.into_iter().map(|row| {
                        GlyphRow::new(row.item, row.presence, motion).key(format!("{:?}", row.key))
                    }))
                    .children(label_rows.into_iter().map(|row| {
                        LabelRow::new(row.presence, motion)
                            .key(row.key)
                            .label(row.item)
                    })),
            )
    }
}

fn change_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 unsaved change".to_string();
    }
    format!("{count} unsaved changes")
}

fn bar_message_of(status: SaveStatus, change_count: usize) -> String {
    if status == SaveStatus::Saved {
        return "All changes saved".to_string();
    }
    change_count_label_of(change_count)
}

pub struct UnsavedBar {
    key: Key,
    is_shown: bool,
    status: SaveStatus,
    change_count: usize,
    message: Option<String>,
    on_discard: EventHandler<()>,
    on_save: EventHandler<()>,
}

component!(UnsavedBar);

#[allow(dead_code)]
impl UnsavedBar {
    #[track_caller]
    pub fn new(status: SaveStatus) -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            status,
            change_count: 0,
            message: None,
            on_discard: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn change_count(mut self, change_count: usize) -> Self {
        self.change_count = change_count;
        self
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn on_discard(mut self, on_discard: impl Fn(()) + 'static) -> Self {
        self.on_discard = Callback::new(on_discard);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for UnsavedBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_shown,
            status,
            change_count,
            message,
            on_discard,
            on_save,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = bar_variants_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_shown, motion);
        let default_text = bar_message_of(status, change_count);
        let text = message.unwrap_or(default_text);
        let is_busy = status != SaveStatus::Idle;
        div()
            .look(
                Look::new()
                    .pointer_events_none()
                    .sticky()
                    .bottom_0()
                    .z(20)
                    .flex()
                    .justify_center()
                    .px_4()
                    .pb_4(),
            )
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([bar_look(), presence.look()]))
                        .role(Role::Region)
                        .aria_label("Unsaved changes")
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .tabular(),
                                )
                                .role(Role::Status)
                                .child(text),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .disabled(is_busy)
                                .on_click(move |_| on_discard.call(()))
                                .child("Discard"),
                        )
                        .child(SaveButton::new(status).on_save(move |event| on_save.call(event)))
                        .carried(presence),
                )
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceOption {
    pub value: &'static str,
    pub label: &'static str,
}

struct Thumb {
    key: Key,
    group: TravelGroup,
    transition: Transition,
}

component!(Thumb);

impl Thumb {
    #[track_caller]
    pub fn new(group: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            group,
            transition,
        }
    }
}

impl RenderOnce for Thumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group, transition, ..
        } = self;

        let thumb = use_travel(window, cx, group, transition);
        div()
            .look(thumb_look())
            .data("aria-hidden", true)
            .carried(thumb)
    }
}

#[allow(dead_code)]
struct SegmentedChoice {
    key: Key,
    options: &'static [ChoiceOption],
    value: &'static str,
    labelled_by: String,
    described_by: String,
    disabled: bool,
    on_value_change: EventHandler<&'static str>,
}

component!(SegmentedChoice);

#[allow(dead_code)]
impl SegmentedChoice {
    #[track_caller]
    pub fn new(options: &'static [ChoiceOption]) -> Self {
        Self {
            key: Key::here(),
            options,
            value: "",
            labelled_by: String::new(),
            described_by: String::new(),
            disabled: false,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn labelled_by(mut self, labelled_by: impl Into<String>) -> Self {
        self.labelled_by = labelled_by.into();
        self
    }

    pub fn described_by(mut self, described_by: impl Into<String>) -> Self {
        self.described_by = described_by.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for SegmentedChoice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            options,
            value,
            disabled,
            on_value_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel = thumb_travel_of(should_reduce_motion());
        let thumb = use_travel_group(window, cx);
        let change_value = {
            move |next: String| {
                let found = options.iter().find(|option| option.value == next);
                if let Some(option) = found {
                    on_value_change.call(option.value);
                }
            }
        };
        RadioGroupPrimitive::new()
            .look(segmented_look())
            .value(value)
            .on_value_change(change_value)
            .disabled(disabled)
            .children(options.iter().map(|option| {
                RadioPrimitive::new()
                    .key(option.value)
                    .look(segment_look())
                    .value(option.value)
                    .when(option.value == value, |parent| {
                        parent.child(Thumb::new(thumb, travel))
                    })
                    .child(div().look(Look::new().relative()).child(option.label))
            }))
    }
}

#[allow(dead_code)]
pub struct ErrorPresence {
    key: Key,
    id: String,
    error: Option<String>,
}

component!(ErrorPresence);
ndekoui_gpui::default_new!(ErrorPresence);

#[allow(dead_code)]
impl ErrorPresence {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            error: None,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }
}

impl RenderOnce for ErrorPresence {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { error, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = error_variants_of(should_reduce_motion());
        let has_error = error.is_some();
        let presence = use_presence(window, cx, has_error, motion);
        let kept_error = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(text) = error {
            kept_error.set(text);
        }
        let shown_error = kept_error.cloned();
        if presence.is_mounted() {
            div()
                .look(cn([error_look(), presence.look()]))
                .child(div().look(Look::new().block().pt_1p5()).child(shown_error))
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

#[allow(dead_code)]
pub struct TextRow {
    key: Key,
    input_id: String,
    label: &'static str,
    line: String,
    value: String,
    error: Option<String>,
    auto_complete: &'static str,
    r#type: Option<&'static str>,
    input_mode: Option<&'static str>,
    placeholder: Option<&'static str>,
    max_length: Option<u32>,
    on_value_change: EventHandler<String>,
}

component!(TextRow);
ndekoui_gpui::default_new!(TextRow);

#[allow(dead_code)]
impl TextRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            input_id: String::new(),
            label: "",
            line: String::new(),
            value: String::new(),
            error: None,
            auto_complete: "",
            r#type: None,
            input_mode: None,
            placeholder: None,
            max_length: None,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn input_id(mut self, input_id: impl Into<String>) -> Self {
        self.input_id = input_id.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn auto_complete(mut self, auto_complete: &'static str) -> Self {
        self.auto_complete = auto_complete;
        self
    }

    pub fn r#type(mut self, r#type: &'static str) -> Self {
        self.r#type = Some(r#type);
        self
    }

    pub fn input_mode(mut self, input_mode: &'static str) -> Self {
        self.input_mode = Some(input_mode);
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn max_length(mut self, max_length: u32) -> Self {
        self.max_length = Some(max_length);
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for TextRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            input_id,
            label,
            line,
            value,
            error,
            r#type,
            placeholder,
            max_length,
            on_value_change,
            ..
        } = self;

        let error_id = use_id(window, cx);
        let has_error = error.is_some();
        let label_for = input_id.clone();
        SettingsRow::new()
            .label(label)
            .line(line.into_any_element())
            .html_for(label_for)
            .child(
                Input::new()
                    .look(Look::new().w_full().sm(|look| look.w_64()))
                    .id(input_id)
                    .value(value)
                    .on_value_change(move |event| on_value_change.call(event))
                    .aria_invalid(has_error)
                    .when_some(r#type, |parent, text| parent.r#type(text))
                    .when_some(placeholder, |parent, text| parent.placeholder(text))
                    .when_some(max_length, |parent, length| parent.maxlength(length)),
            )
            .child(
                ErrorPresence::new()
                    .id(error_id)
                    .when_some(error, |parent, error| parent.error(error)),
            )
    }
}

pub struct SwitchRow {
    key: Key,
    label: &'static str,
    line: AnyElement,
    checked: bool,
    disabled: bool,
    on_checked_change: EventHandler<bool>,
}

component!(SwitchRow);
ndekoui_gpui::default_new!(SwitchRow);

#[allow(dead_code)]
impl SwitchRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: Empty.into_any_element(),
            checked: false,
            disabled: false,
            on_checked_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: impl IntoElement) -> Self {
        self.line = line.into_any_element();
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_checked_change(mut self, on_checked_change: impl Fn(bool) + 'static) -> Self {
        self.on_checked_change = Callback::new(on_checked_change);
        self
    }
}

impl RenderOnce for SwitchRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            checked,
            disabled,
            on_checked_change,
            ..
        } = self;

        let label_id = use_id(window, cx);
        let line_id = use_id(window, cx);
        SettingsRow::new()
            .label(label)
            .line(line)
            .label_id(label_id)
            .line_id(line_id)
            .child(
                Switch::new()
                    .checked(checked)
                    .disabled(disabled)
                    .on_checked_change(move |event| on_checked_change.call(event)),
            )
    }
}

fn select_labels_of(options: &'static [ChoiceOption]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.value.to_string(), option.label));
    labels.collect()
}

pub struct SelectRow {
    key: Key,
    label: &'static str,
    line: &'static str,
    value: &'static str,
    options: &'static [ChoiceOption],
    on_value_change: EventHandler<&'static str>,
}

component!(SelectRow);

#[allow(dead_code)]
impl SelectRow {
    #[track_caller]
    pub fn new(options: &'static [ChoiceOption]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            value: "",
            options,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for SelectRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            value,
            options,
            on_value_change,
            ..
        } = self;

        let label_id = use_id(window, cx);
        let change_value = {
            move |next: Option<String>| {
                let Some(next) = next else {
                    return;
                };
                let found = options.iter().find(|option| option.value == next);
                if let Some(option) = found {
                    on_value_change.call(option.value);
                }
            }
        };
        let picked = Some(value.to_string());
        SettingsRow::new()
            .label(label)
            .line(line)
            .label_id(label_id)
            .child(
                Select::new()
                    .items(select_labels_of(options))
                    .value(picked)
                    .on_value_change(change_value)
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().w_full().sm(|look| look.w_64()))
                            .child(SelectValue::new()),
                    )
                    .child(
                        SelectContent::new()
                            .align(Align::End)
                            .children(options.iter().map(|option| {
                                SelectItem::new()
                                    .key(option.value)
                                    .value(option.value)
                                    .child(option.label)
                            })),
                    ),
            )
    }
}

pub struct ChoiceRow {
    key: Key,
    label: &'static str,
    line: AnyElement,
    value: &'static str,
    options: &'static [ChoiceOption],
    disabled: bool,
    on_value_change: EventHandler<&'static str>,
}

component!(ChoiceRow);

#[allow(dead_code)]
impl ChoiceRow {
    #[track_caller]
    pub fn new(options: &'static [ChoiceOption]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: Empty.into_any_element(),
            value: "",
            options,
            disabled: false,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: impl IntoElement) -> Self {
        self.line = line.into_any_element();
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ChoiceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            value,
            options,
            disabled,
            on_value_change,
            ..
        } = self;

        let label_id = use_id(window, cx);
        let line_id = use_id(window, cx);
        let labelled_by = label_id.clone();
        let described_by = line_id.clone();
        SettingsRow::new()
            .label(label)
            .line(line)
            .label_id(label_id)
            .line_id(line_id)
            .child(
                SegmentedChoice::new(options)
                    .value(value)
                    .labelled_by(labelled_by)
                    .described_by(described_by)
                    .disabled(disabled)
                    .on_value_change(move |event| on_value_change.call(event)),
            )
    }
}
