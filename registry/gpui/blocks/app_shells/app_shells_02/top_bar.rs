use gpui::Role;
use ndekoui_gpui::icons::{ArrowLeftToLineIcon, ArrowRightToLineIcon, MenuIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{NavItem, Person};
use super::sidebar_parts::PersonAvatar;

const STACK_LIMIT: usize = 4;

fn stacked_avatar_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().background)
        .ml_neg_1p5()
        .size_6()
        .text_size(px(10.0))
        .first(|look| look.ml_0())
}

fn hidden_count_look() -> Look {
    Look::new()
        .bg(theme().muted)
        .text_color(theme().muted_foreground)
        .ring(px(2.0), theme().background)
        .ml_neg_1p5()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn page_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
}

fn toggle_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hidden()
        .md(|look| look.flex())
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn toggle_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Expand sidebar";
    }
    "Collapse sidebar"
}

fn glyph_key_of(is_collapsed: &bool) -> bool {
    *is_collapsed
}

struct ToggleGlyph {
    key: Key,
    is_collapsed: bool,
}

component!(ToggleGlyph);

impl ToggleGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_collapsed: false,
        }
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }
}

impl RenderOnce for ToggleGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_collapsed, .. } = self;

        if is_collapsed {
            return ArrowRightToLineIcon::new().into_any_element();
        }
        ArrowLeftToLineIcon::new().into_any_element()
    }
}

struct GlyphRow {
    key: Key,
    is_collapsed: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_collapsed: false,
            presence,
            motion,
        }
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_collapsed,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(ToggleGlyph::new().is_collapsed(is_collapsed))
            .carried(presence)
    }
}

struct SidebarToggle {
    key: Key,
    is_collapsed: bool,
    on_toggle: EventHandler<()>,
}

component!(SidebarToggle);

impl SidebarToggle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_collapsed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for SidebarToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_collapsed,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion());
        let label = toggle_label_of(is_collapsed);
        let is_expanded = !is_collapsed;
        let expanded_text = is_expanded.to_string();
        let glyphs = use_swap(window, cx, &is_collapsed, glyph_key_of);
        let rows = glyphs.rows();
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let looks = cn([look, toggle_look()]);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(looks)
                    .aria_label(label)
                    .aria_expanded(expanded_text == "true")
                    .on_click(move |_| on_toggle.call(()))
                    .children(rows.into_iter().map(|row| {
                        GlyphRow::new(row.presence, motion)
                            .key(row.key.to_string())
                            .is_collapsed(row.item)
                    })),
            )
            .child(TooltipContent::new().side(Side::Bottom).child(label))
    }
}

fn page_icon_of(page: &NavItem) -> AnyElement {
    (page.icon).draw().look(page_icon_look()).into_any_element()
}

struct AvatarStack {
    key: Key,
    people: &'static [Person],
}

component!(AvatarStack);

impl AvatarStack {
    #[track_caller]
    pub fn new(people: &'static [Person]) -> Self {
        Self {
            key: Key::here(),
            people,
        }
    }
}

impl RenderOnce for AvatarStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { people, .. } = self;

        let shown_count = people.len().min(STACK_LIMIT);
        let shown = &people[..shown_count];
        let hidden_count = people.len() - shown.len();
        let has_hidden = hidden_count > 0;
        div()
            .look(Look::new().hidden().items_center().sm(|look| look.flex()))
            .role(Role::Group)
            .aria_label("Team members")
            .children(shown.iter().map(|person| {
                PersonAvatar::new(person)
                    .key(person.id)
                    .look(stacked_avatar_look())
            }))
            .when(has_hidden, |parent| {
                parent.child(
                    div()
                        .look(hidden_count_look())
                        .child(format!("+{hidden_count}")),
                )
            })
    }
}

pub struct TopBar {
    key: Key,
    page: &'static NavItem,
    ancestor: Option<&'static str>,
    people: &'static [Person],
    is_sidebar_collapsed: bool,
    on_toggle_sidebar: EventHandler<()>,
    on_open_navigation: EventHandler<()>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(page: &'static NavItem, people: &'static [Person]) -> Self {
        Self {
            key: Key::here(),
            page,
            ancestor: None,
            people,
            is_sidebar_collapsed: false,
            on_toggle_sidebar: Callback::new(|_| {}),
            on_open_navigation: Callback::new(|_| {}),
        }
    }

    pub fn ancestor(mut self, ancestor: &'static str) -> Self {
        self.ancestor = Some(ancestor);
        self
    }

    pub fn is_sidebar_collapsed(mut self, is_sidebar_collapsed: bool) -> Self {
        self.is_sidebar_collapsed = is_sidebar_collapsed;
        self
    }

    pub fn on_toggle_sidebar(mut self, on_toggle_sidebar: impl Fn(()) + 'static) -> Self {
        self.on_toggle_sidebar = Callback::new(on_toggle_sidebar);
        self
    }

    pub fn on_open_navigation(mut self, on_open_navigation: impl Fn(()) + 'static) -> Self {
        self.on_open_navigation = Callback::new(on_open_navigation);
        self
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            page,
            ancestor,
            people,
            is_sidebar_collapsed,
            on_toggle_sidebar,
            on_open_navigation,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .h_11()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .md(|look| look.px_4()),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .md(|look| look.hidden()),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Open navigation")
                    .on_click(move |_| on_open_navigation.call(()))
                    .child(MenuIcon::new()),
            )
            .child(
                SidebarToggle::new()
                    .is_collapsed(is_sidebar_collapsed)
                    .on_toggle(move |event| on_toggle_sidebar.call(event)),
            )
            .child(
                Breadcrumb::new().look(Look::new().min_w_0()).child(
                    BreadcrumbList::new()
                        .look(Look::new().flex_nowrap())
                        .child(
                            div()
                                .look(Look::new().flex())
                                .data("aria-hidden", true)
                                .child(page_icon_of(page)),
                        )
                        .when_some(ancestor, |parent, name| {
                            parent
                                .child(
                                    BreadcrumbItem::new()
                                        .look(Look::new().hidden().sm(|look| look.flex()))
                                        .child(name),
                                )
                                .child(
                                    BreadcrumbSeparator::new()
                                        .look(Look::new().hidden().sm(|look| look.block())),
                                )
                        })
                        .child(
                            BreadcrumbItem::new().look(Look::new().min_w_0()).child(
                                BreadcrumbPage::new()
                                    .look(Look::new().truncate())
                                    .child(page.label),
                            ),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_2())
                    .child(AvatarStack::new(people)),
            )
    }
}
