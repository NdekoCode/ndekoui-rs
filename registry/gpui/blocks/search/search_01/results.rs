use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    BookOpenIcon, ChevronRightIcon, CodeIcon, HistoryIcon, Icon, MessageCircleIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup, use_layout_slide,
    use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::{EASE_OUT_STRONG, SPRING, spring_of};

use super::data::{IndexedPage, PageType};
use super::search::marked_parts_of;

const ROW_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_ENTER_REDUCED: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const ROW_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

fn list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn option_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn glyph_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_4()
}

#[derive(Clone, PartialEq)]
struct ShownResult {
    index: i32,
    page: &'static IndexedPage,
}

fn row_enter_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return ROW_ENTER_REDUCED;
    }
    ROW_ENTER
}

fn row_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: ROW_HIDDEN,
        animate: ROW_SHOWN,
        exit: ROW_HIDDEN,
        transition: row_enter_of(should_reduce_motion),
        delay: 0.0,
        exit_transition: ROW_LEAVE,
        exit_delay: 0.0,
    }
}

fn glyph_of(kind: PageType) -> Icon {
    match kind {
        PageType::Guide => BookOpenIcon,
        PageType::Api => CodeIcon,
        PageType::Changelog => HistoryIcon,
        PageType::Community => MessageCircleIcon,
    }
}

fn glyph_view_of(kind: PageType) -> AnyElement {
    let icon = glyph_of(kind);
    icon.draw().look(glyph_look()).into_any_element()
}

pub fn option_id_of(list_id: &str, index: i32) -> String {
    format!("{list_id}-{index}")
}

fn shown_of(results: &[&'static IndexedPage]) -> Vec<ShownResult> {
    let indexed = results.iter().copied().zip(0..);
    let shown = indexed.map(|(page, index)| ShownResult { index, page });
    shown.collect()
}

fn layout_of(results: &[&'static IndexedPage]) -> String {
    let ids: Vec<&str> = results.iter().map(|page| page.id).collect();
    ids.join(" ")
}

struct Marked {
    key: Key,
    text: &'static str,
    words: Vec<String>,
}

roots!(Marked);

impl Marked {
    #[track_caller]
    pub fn new(words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            text: "",
            words,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderRoots for Marked {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, words, .. } = self;

        let parts = marked_parts_of(text, &words);
        Roots::new().children(parts.into_iter().map(|part| {
            if part.is_match {
                return div()
                    .look(
                        Look::new()
                            .bg(theme().primary.opacity(0.15))
                            .text_color(theme().foreground)
                            .rounded(px(3.0)),
                    )
                    .child(part.text.clone())
                    .into_any_element();
            }
            SharedString::from(part.text.clone()).into_any_element()
        }))
    }
}

struct Trail {
    key: Key,
    trail: &'static [&'static str],
}

component!(Trail);

impl Trail {
    #[track_caller]
    pub fn new(trail: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            trail,
        }
    }
}

impl RenderOnce for Trail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { trail, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .children(trail.iter().enumerate().map(|(index, step)| {
                div()
                    .id(*step)
                    .look(Look::new().flex().min_w_0().items_center().gap_1())
                    .when(index > 0, |parent| {
                        parent.child(
                            ChevronRightIcon::new().look(Look::new().size_3().flex_shrink_0()),
                        )
                    })
                    .child(div().look(Look::new().truncate()).child(*step))
            }))
    }
}

struct Highlight {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .absolute()
                    .inset_0()
                    .z(-10)
                    .rounded(theme().radius_lg),
            )
            .carried(mark)
    }
}

struct ResultRow {
    key: Key,
    shown: ShownResult,
    presence: PresenceRow,
    words: Vec<String>,
    active_index: i32,
    list_id: String,
    travel: TravelGroup,
    travel_transition: Transition,
    row_motion: PresenceMotion,
}

component!(ResultRow);

impl ResultRow {
    #[track_caller]
    pub fn new(
        shown: ShownResult,
        presence: PresenceRow,
        words: Vec<String>,
        travel: TravelGroup,
        travel_transition: Transition,
        row_motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            shown,
            presence,
            words,
            active_index: 0,
            list_id: String::new(),
            travel,
            travel_transition,
            row_motion,
        }
    }

    pub fn active_index(mut self, active_index: i32) -> Self {
        self.active_index = active_index;
        self
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = list_id.into();
        self
    }
}

impl RenderOnce for ResultRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown,
            presence,
            words,
            active_index,
            list_id,
            travel,
            travel_transition,
            row_motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, row_motion);
        let page = shown.page;
        let is_active = shown.index == active_index;
        let option_id = option_id_of(&list_id, shown.index);
        div()
            .look(presence.look())
            .child(
                html::anchor()
                    .look(option_look())
                    .id(option_id)
                    .role(Role::ListBoxOption)
                    .aria_selected(is_active)
                    .href(page.href)
                    .tabindex(-1)
                    .when(is_active, |parent| {
                        parent.child(Highlight::new(travel, travel_transition))
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .flex()
                                    .size_8()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(glyph_view_of(page.kind)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(Trail::new(page.trail))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .children(
                                        Marked::new(words.clone())
                                            .text(page.title)
                                            .roots(window, cx),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .line_clamp(2)
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .children(
                                        Marked::new(words).text(page.excerpt).roots(window, cx),
                                    ),
                            ),
                    ),
            )
            .carried(presence)
    }
}

pub struct ResultList {
    key: Key,
    list_id: String,
    results: Vec<&'static IndexedPage>,
    words: Vec<String>,
    active_index: i32,
}

component!(ResultList);

#[allow(dead_code)]
impl ResultList {
    #[track_caller]
    pub fn new(results: Vec<&'static IndexedPage>, words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            list_id: String::new(),
            results,
            words,
            active_index: 0,
        }
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = list_id.into();
        self
    }

    pub fn active_index(mut self, active_index: i32) -> Self {
        self.active_index = active_index;
        self
    }
}

impl RenderOnce for ResultList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            list_id,
            results,
            words,
            active_index,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let row_motion = row_motion_of(reduce);
        let travel = use_travel_group(window, cx);
        let travel_transition = spring_of(reduce);
        let layout = layout_of(&results);
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &SPRING, reduce);
        let shown = shown_of(&results);
        let list = use_presence_list(
            window,
            cx,
            &shown,
            |shown: &ShownResult| shown.page.id,
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        div()
            .look(list_look())
            .role(Role::ListBox)
            .aria_label("Results")
            .children(rows.into_iter().map(|row| {
                ResultRow::new(
                    row.item,
                    row.presence,
                    words.clone(),
                    travel,
                    travel_transition,
                    row_motion,
                )
                .key(row.key)
                .active_index(active_index)
                .list_id(list_id.clone())
            }))
    }
}
