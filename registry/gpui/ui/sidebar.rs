#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{
    AnyWindowHandle, ClickEvent, KeyDownEvent, Keystroke, Length, Pixels, Role, Subscription,
};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Held, use_focus_handle, use_held};
use ndekoui_gpui::icons::{PanelLeftIcon, PanelRightIcon};
use ndekoui_gpui::layer::{BareButton, bare_button, use_stage};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::motion::{Carry, Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::{NarrowBox, use_is_narrow};
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::popover::plain_part;
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::tooltip::{Side, Tooltip, TooltipContent, TooltipTrigger};

const SHORTCUT_KEY: &str = "b";

const SHEET_NAME: &str = "sidebar";

const FOLD_MS: u64 = 250;

const WIDTH: &str = "sidebar-width";

const ICON_WIDTH: &str = "sidebar-width-icon";

const FLOATING_ROOM: Pixels = px(16.0);

const COLLAPSED_TO_ICONS: &str = "collapsed=icon";

const IS_INSET: &str = "has-sidebar-variant=inset";

/// A length written as in CSS: `17rem`, `320px`, `70%`.
fn length_of(text: &str) -> Option<Length> {
    let text = text.trim();
    if let Some(share) = text.strip_suffix('%') {
        let share: f32 = share.parse().ok()?;
        return Some(relative(share / 100.0).into());
    }
    if let Some(length) = text.strip_suffix("rem") {
        let length: f32 = length.parse().ok()?;
        return Some(rems(length).into());
    }
    let length: f32 = text.strip_suffix("px")?.parse().ok()?;
    Some(px(length).into())
}

fn quiet_shadow() -> BoxShadow {
    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

impl SidebarSide {
    fn edge(self) -> Look {
        let look = Look::new().border_color(theme().border);
        match self {
            Self::Left => look.hairline_r(),
            Self::Right => look.hairline_l(),
        }
    }

    fn rail(self) -> Look {
        match self {
            Self::Left => Look::new().right_0(),
            Self::Right => Look::new().left_0(),
        }
    }

    fn inline_sheet(self) -> InlineSheetSide {
        match self {
            Self::Left => InlineSheetSide::Start,
            Self::Right => InlineSheetSide::Bottom,
        }
    }

    fn inline_panel(self) -> Look {
        let look = Look::new().bg(theme().sidebar).p_1();
        match self {
            Self::Left => look,
            Self::Right => look.h(relative(0.85)),
        }
    }

    fn sheet(self) -> SheetSide {
        match self {
            Self::Left => SheetSide::Left,
            Self::Right => SheetSide::Right,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    #[default]
    Plain,
    Floating,
    Inset,
}

impl SidebarVariant {
    fn panel(self) -> Look {
        let theme = theme();
        if self != Self::Floating {
            return Look::new().bg(theme.sidebar);
        }
        Look::new()
            .m_2()
            .rounded(theme.radius_xl)
            .bg(theme.card)
            .ring(theme.hairline, theme.border)
            .shadow_css(&[quiet_shadow()])
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    Icon,
    #[default]
    Offcanvas,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarBreakpoint {
    Compact,
    #[default]
    Default,
}

impl SidebarBreakpoint {
    fn rem(self) -> f64 {
        match self {
            Self::Compact => 32.0,
            Self::Default => 48.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl SidebarMenuButtonSize {
    fn look(self) -> Look {
        match self {
            Self::Sm => Look::new().h_7().px_2(),
            Self::Default => Look::new().h_8().px_2(),
            Self::Lg => Look::new().h_11().px_1(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fold {
    Open,
    Icons,
    Away,
}

impl Fold {
    fn of(collapsible: SidebarCollapsible, is_open: bool) -> Self {
        if is_open {
            return Self::Open;
        }
        match collapsible {
            SidebarCollapsible::Icon => Self::Icons,
            SidebarCollapsible::Offcanvas => Self::Away,
            SidebarCollapsible::None => Self::Open,
        }
    }

    fn panel_width(self) -> &'static str {
        if self == Self::Icons {
            return ICON_WIDTH;
        }
        WIDTH
    }

    fn aside_look(self, variant: SidebarVariant) -> Look {
        if self == Self::Away {
            return Look::new().w(px(0.0));
        }
        let width = self.panel_width();
        let mut room = px(0.0);
        if variant == SidebarVariant::Floating {
            room = FLOATING_ROOM;
        }
        Look::new().using(move |look, vars| look.w(vars.px(width) + room))
    }

    fn panel_look(self) -> Look {
        let width = self.panel_width();
        Look::new().using(move |look, vars| look.w(vars.px(width)))
    }
}

/// The width of the two boxes moves together. A drag of the edge is followed at once.
fn folding(look: Look, is_resizing: bool) -> Look {
    if is_resizing {
        return look.no_transition();
    }
    look.transition(Moves::SIZE, FOLD_MS, Curve::OutStrong)
}

#[derive(Clone, Copy)]
pub struct SidebarContext {
    held_open: Held<bool>,
    is_sheet_open: Signal<bool>,
    narrow: NarrowBox,
    breakpoint_rem: f64,
    is_contained: bool,
}

impl SidebarContext {
    pub fn is_open(&self) -> bool {
        self.held_open.get()
    }

    pub fn is_narrow(&self) -> bool {
        self.narrow.is_narrow()
    }

    pub fn is_sheet_open(&self) -> bool {
        self.is_sheet_open.get()
    }

    pub fn is_shown(&self) -> bool {
        if self.is_narrow() {
            return self.is_sheet_open();
        }
        self.is_open()
    }

    pub fn set_open(&self, next: bool) {
        self.held_open.change(next);
    }

    pub fn open_sheet(&self) {
        self.is_sheet_open.set(true);
    }

    pub fn close_sheet(&self) {
        let is_open = *self.is_sheet_open.peek();
        if is_open {
            self.is_sheet_open.set(false);
        }
    }

    pub fn toggle(&self) {
        if !self.is_narrow() {
            let is_open = self.held_open.peek();
            self.set_open(!is_open);
            return;
        }
        let is_sheet_open = *self.is_sheet_open.peek();
        self.is_sheet_open.set(!is_sheet_open);
    }
}

#[derive(Clone, Copy)]
struct PanelContext {
    is_rail: bool,
    travel: TravelGroup,
}

pub fn use_sidebar(window: &mut Window, cx: &mut App) -> SidebarContext {
    use_context::<SidebarContext>(window, cx)
}

fn is_shortcut(keystroke: &Keystroke) -> bool {
    let is_key = keystroke.key == SHORTCUT_KEY;
    let modifiers = keystroke.modifiers;
    let has_command = modifiers.platform || modifiers.control;
    is_key && has_command
}

struct PageShortcut {
    toggle: Option<Callback<()>>,
    _keys: Subscription,
}

/// Hears the shortcut wherever the focus is in the window.
fn use_page_shortcut(window: &mut Window, cx: &mut App, toggle: Option<Callback<()>>) {
    let page = window.window_handle();
    let shortcut = window.use_keyed_state("shortcut", cx, |_, cx| {
        let this = cx.weak_entity();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let pressed_in: AnyWindowHandle = window.window_handle();
            let is_wanted = pressed_in == page && is_shortcut(&event.keystroke);
            if !is_wanted {
                return;
            }
            let toggle = this.read_with(cx, |shortcut: &PageShortcut, _| shortcut.toggle.clone());
            let Some(toggle) = toggle.ok().flatten() else {
                return;
            };
            cx.stop_propagation();
            toggle.call(());
        });
        PageShortcut {
            toggle: None,
            _keys: keys,
        }
    });
    shortcut.update(cx, |shortcut, _| shortcut.toggle = toggle);
}

fn provider() -> Look {
    let theme = theme();
    Look::new()
        .group("provider")
        .container_named("sidebar")
        .relative()
        .flex()
        .min_h_0()
        .w_full()
        .text_color(theme.foreground)
        .var(WIDTH, rems(15.0))
        .var(ICON_WIDTH, rems(3.0))
        .has_data("sidebar-variant=inset", move |look| look.bg(theme.sidebar))
}

ndekoui_gpui::control! {
    SidebarProvider as "sidebar-provider" {
        props {
            default_open: bool = true,
            contained: bool = false,
            shortcut: bool = true,
            breakpoint: SidebarBreakpoint = SidebarBreakpoint::default(),
        }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for SidebarProvider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let breakpoint_rem = self.breakpoint.rem();
        let context = SidebarContext {
            held_open: use_held(window, cx, self.open, || default_open, self.on_open_change),
            is_sheet_open: use_signal(window, cx, || false),
            narrow: use_is_narrow(window, cx, breakpoint_rem),
            breakpoint_rem,
            is_contained: self.contained,
        };
        let listens_on_page = self.shortcut && !self.contained;
        let toggle = listens_on_page.then(|| Callback::new(move |()| context.toggle()));
        use_page_shortcut(window, cx, toggle);
        let focus = use_focus_handle(window, cx);
        let listens_inside = self.shortcut && self.contained;
        let box_around = self
            .attributes
            .draw(cn([provider(), self.look]))
            .when(self.contained, |provider| {
                provider.track_focus(&focus.tab_stop(false))
            })
            .when(listens_inside, |provider| {
                provider.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let is_wanted = is_shortcut(&event.keystroke);
                    if !is_wanted {
                        return;
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    context.toggle();
                })
            })
            .children(self.children)
            .child(context.narrow.probe());
        provide(context, box_around)
    }
}

ndekoui_gpui::control! {
    Sidebar as "sidebar" {
        props {
            side: SidebarSide = SidebarSide::default(),
            variant: SidebarVariant = SidebarVariant::default(),
            collapsible: SidebarCollapsible = SidebarCollapsible::default(),
            is_resizing: bool = false,
        }
        texts { label, close_label, width }
    }
}

struct SheetFace {
    side: SidebarSide,
    label: SharedString,
    close_label: SharedString,
}

/// On a narrow page the sidebar is a sheet over the page, or over its box when it has one.
fn draw_sheet(context: SidebarContext, face: SheetFace, children: Vec<AnyElement>) -> AnyElement {
    let side = face.side;
    if context.is_contained {
        return InlineSheet::new()
            .side(side.inline_sheet())
            .is_open(context.is_sheet_open())
            .on_close(move |()| context.close_sheet())
            .label(face.label)
            .close_label(face.close_label)
            .name(SHEET_NAME)
            .panel_look(side.inline_panel())
            .children(children)
            .into_any_element();
    }
    let look = Look::new().w_72().gap_0().bg(theme().sidebar).p_1().pt_10();
    let title = SheetTitle::new()
        .look(Look::new().sr_only())
        .child(face.label);
    let content = SheetContent::new()
        .side(side.sheet())
        .close_label(face.close_label)
        .look(look)
        .child(title)
        .children(children);
    Sheet::new()
        .open(context.is_sheet_open())
        .on_open_change(move |next: bool| context.is_sheet_open.set(next))
        .child(content)
        .into_any_element()
}

fn aside() -> Look {
    Look::new()
        .group("sidebar")
        .relative()
        .hidden()
        .flex_shrink_0()
        .overflow_hidden()
}

fn panel() -> Look {
    Look::new()
        .relative()
        .flex()
        .min_h_0()
        .flex_shrink_0()
        .flex_col()
        .overflow_hidden()
}

fn panel_inner() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_1()
        .flex_col()
        .using(|look, vars| look.w(vars.px(WIDTH)))
}

impl RenderOnce for Sidebar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar(window, cx);
        let travel = use_travel_group(window, cx);
        let is_narrow = context.is_narrow();
        let fold = Fold::of(self.collapsible, context.is_open());
        let is_away = fold == Fold::Away;
        let stage = use_stage(window, cx, !is_away, FOLD_MS);
        let panel_context = PanelContext {
            is_rail: fold == Fold::Icons && !is_narrow,
            travel,
        };
        let default_label = SharedString::from("Sidebar");
        let default_close_label = SharedString::from("Close the sidebar");
        let label = self.label.unwrap_or(default_label);
        if is_narrow {
            let face = SheetFace {
                side: self.side,
                label,
                close_label: self.close_label.unwrap_or(default_close_label),
            };
            return provide(panel_context, draw_sheet(context, face, self.children));
        }
        let is_left = self.side == SidebarSide::Left;
        let leaves_the_page = self.collapsible == SidebarCollapsible::Offcanvas;
        let is_plain = self.variant == SidebarVariant::Plain;
        let is_inset = self.variant == SidebarVariant::Inset;
        // Out of sight once folded away, and out of the way of the Tab key.
        let is_gone = !stage.is_mounted;
        let breakpoint = window.rem_size() * context.breakpoint_rem as f32;
        let aside_look = cn([aside(), fold.aside_look(self.variant)])
            .at_container_named("sidebar", breakpoint, |look| look.flex())
            .when(is_left && leaves_the_page, |look| look.justify_end())
            .when(is_gone, |look| look.invisible());
        let width = self.width.as_deref().and_then(length_of);
        let aside_look = match width {
            Some(width) => aside_look.var(WIDTH, width),
            None => aside_look,
        };
        let mut edge = Look::new();
        if is_plain {
            edge = self.side.edge();
        }
        let panel_look = cn([panel(), self.variant.panel(), edge, fold.panel_look()]);
        let panel_look = cn([folding(panel_look, self.is_resizing), self.look]);
        self.attributes.set_default_role(Role::Complementary);
        self.attributes.set_default_label(Some(label));
        let inner = div().look(panel_inner()).children(self.children);
        let drawn = self
            .attributes
            .draw(folding(aside_look, self.is_resizing))
            .data("sidebar-variant=inset", is_inset)
            .data(COLLAPSED_TO_ICONS, fold == Fold::Icons)
            .data("collapsed=offcanvas", is_away)
            .child(div().look(panel_look).child(inner));
        provide(panel_context, drawn)
    }
}

ndekoui_gpui::control! {
    SidebarTrigger as "sidebar-trigger" {
        props { side: SidebarSide = SidebarSide::default() }
        texts { label }
    }
}

impl RenderOnce for SidebarTrigger {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar(window, cx);
        let default_label = SharedString::from("Toggle the sidebar");
        let label = self.label.unwrap_or(default_label);
        self.attributes.set_default_label(Some(label));
        let quiet = Look::new().text_color(theme().muted_foreground);
        let button = Button::new()
            .attributes(self.attributes)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .look(cn([quiet, self.look]))
            .aria_expanded(context.is_shown())
            .on_click(move |_| context.toggle());
        match self.side {
            SidebarSide::Left => button.child(PanelLeftIcon::new()),
            SidebarSide::Right => button.child(PanelRightIcon::new()),
        }
    }
}

ndekoui_gpui::control! {
    SidebarRail as "sidebar-rail" {
        props { side: SidebarSide = SidebarSide::default() }
    }
}

impl RenderOnce for SidebarRail {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar(window, cx);
        let rail = Look::new()
            .group("rail")
            .absolute()
            .top_0()
            .bottom_0()
            .z(20)
            .hidden()
            .w_3()
            .cursor_pointer()
            .justify_center()
            .in_data("slot=sidebar", |look| look.flex());
        let line_color = theme().foreground.opacity(0.2);
        let line = Look::new()
            .h_full()
            .w_0p5()
            .transition(Moves::COLORS, 150, Curve::Default)
            .group_hover("rail", move |look| look.bg(line_color));
        self.attributes.set_tab_index(-1);
        let label = SharedString::from("Toggle the sidebar");
        self.attributes.set_default_label(Some(label));
        let button = BareButton {
            attributes: self.attributes,
            look: cn([rail, self.side.rail(), self.look]),
            disabled: false,
            focusable_when_disabled: false,
        };
        bare_button(window, cx, button, move |_, _, _| context.toggle()).child(div().look(line))
    }
}

fn sidebar_inset() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .bg(theme.background)
        .group_data("provider", IS_INSET, move |look| {
            look.m_2()
                .rounded(theme.radius_lg)
                .ring(theme.hairline, theme.border)
                .shadow_css(&[quiet_shadow()])
        })
}

plain_part!(SidebarInset as "sidebar-inset", sidebar_inset());

fn sidebar_edge_row() -> Look {
    Look::new().flex().flex_shrink_0().flex_col().gap_2().p_2()
}

plain_part!(SidebarHeader as "sidebar-header", sidebar_edge_row());

fn sidebar_content() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_1()
        .flex_col()
        .overflow_y_scroll()
}

plain_part!(SidebarContent as "sidebar-content", sidebar_content());

plain_part!(SidebarFooter as "sidebar-footer", sidebar_edge_row().mt_auto());

fn sidebar_group() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .flex_col()
        .p_2()
}

plain_part!(SidebarGroup as "sidebar-group", sidebar_group());

fn fading_with_fold(look: Look) -> Look {
    look.transition(Moves::OPACITY, 150, Curve::Default)
        .group_data("sidebar", COLLAPSED_TO_ICONS, |look| look.opacity(0.0))
}

fn sidebar_group_label() -> Look {
    let label = Look::new()
        .flex()
        .h_7()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_2()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(theme().muted_foreground);
    fading_with_fold(label)
}

plain_part!(SidebarGroupLabel as "sidebar-group-label", sidebar_group_label());

/// The look of a small button at the end of a row.
pub fn sidebar_action() -> Look {
    let theme = theme();
    let pressed = theme.foreground.opacity(0.06);
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .absolute()
        .top_1()
        .right_1()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme.radius_md)
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS | Moves::OPACITY, 150, Curve::Default)
        .hover(move |look| look.bg(pressed).text_color(theme.foreground))
        .when_data("popup-open", move |look| {
            look.bg(pressed).text_color(theme.foreground).opacity(1.0)
        })
        .focus_visible(move |look| look.ring(px(3.0), ring))
        .group_data("sidebar", COLLAPSED_TO_ICONS, |look| look.invisible())
        .svg_look(|look| look.size_4())
}

/// Added to `sidebar_action` to show the button when the pointer or the focus is on its row.
pub fn sidebar_action_on_hover() -> Look {
    Look::new()
        .opacity(0.0)
        .group_focus_within("menu-item", |look| look.opacity(1.0))
        .group_hover("menu-item", |look| look.opacity(1.0))
        .when_data("popup-open", |look| look.opacity(1.0))
}

ndekoui_gpui::control! {
    SidebarGroupAction as "sidebar-group-action" {
        texts { label }
        events { on_click(ClickEvent) }
    }
}

struct ActionButton {
    attributes: control::Attributes,
    label: Option<SharedString>,
    look: Look,
    on_click: Option<Callback<ClickEvent>>,
}

#[track_caller]
fn action_button(window: &mut Window, cx: &mut App, action: ActionButton) -> Boxed {
    let mut attributes = action.attributes;
    attributes.set_default_label(action.label);
    let button = BareButton {
        attributes,
        look: action.look,
        disabled: false,
        focusable_when_disabled: false,
    };
    let on_click = action.on_click;
    bare_button(window, cx, button, move |event, window, cx| {
        if let Some(on_click) = &on_click {
            control::handle(window, cx, || on_click.call(event.clone()));
        }
    })
}

impl RenderOnce for SidebarGroupAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let place = Look::new().top_2p5().right_3();
        let action = ActionButton {
            attributes: self.attributes,
            label: self.label,
            look: cn([sidebar_action(), place, self.look]),
            on_click: self.on_click,
        };
        action_button(window, cx, action).children(self.children)
    }
}

fn sidebar_menu() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .flex_col()
        .gap(px(1.0))
}

plain_part!(SidebarMenu as "sidebar-menu", sidebar_menu());

fn sidebar_menu_item() -> Look {
    Look::new().group("menu-item").relative()
}

plain_part!(SidebarMenuItem as "sidebar-menu-item", sidebar_menu_item());

pub fn sidebar_menu_button_variants(size: SidebarMenuButtonSize) -> Look {
    let theme = theme();
    let lit = theme.foreground.opacity(0.05);
    let ring = theme.ring.opacity(0.25);
    let button = Look::new()
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2()
        .overflow_hidden()
        .rounded(theme.radius_md)
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(theme.foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(lit))
        .when_data("popup-open", move |look| look.bg(lit))
        .focus_visible(move |look| look.inset_ring(px(3.0), ring))
        .group_data("menu-item", "has-slot=sidebar-menu-action", |look| {
            look.pr_9()
        })
        .group_data("menu-item", "has-slot=sidebar-menu-badge", |look| {
            look.pr_9()
        })
        .group_data("sidebar", COLLAPSED_TO_ICONS, |look| look.w_8())
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(move |look| look.size_4().text_color(theme.muted_foreground));
    cn([size.look(), button])
}

/// The fill of the current row, which slides from the one before.
struct ActiveMark {
    key: Key,
    group: TravelGroup,
    transition: Transition,
}

component!(ActiveMark);

impl RenderOnce for ActiveMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let travel = use_travel(window, cx, self.group, self.transition);
        let fill = Look::new()
            .absolute()
            .inset_0()
            .rounded(px(6.0))
            .bg(theme().foreground.opacity(0.07));
        div().look(cn([fill, travel.look()])).carried(travel)
    }
}

ndekoui_gpui::control! {
    SidebarMenuButton as "sidebar-menu-button" {
        props {
            is_active: bool = false,
            size: SidebarMenuButtonSize = SidebarMenuButtonSize::default(),
            keeps_sheet: bool = false,
        }
        texts { href, tooltip }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for SidebarMenuButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_sidebar(window, cx);
        let panel = use_context::<PanelContext>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let transition = spring_of(should_reduce_motion);
        let on_click = self.on_click;
        let keeps_sheet = self.keeps_sheet;
        let press = move |event: ClickEvent| {
            if let Some(on_click) = &on_click {
                on_click.call(event);
            }
            if !keeps_sheet {
                context.close_sheet();
            }
        };
        let hint = self.tooltip.unwrap_or_default();
        let shows_hint = panel.is_rail && !hint.is_empty();
        let mark = self.is_active.then(|| ActiveMark {
            key: Key::here(),
            group: panel.travel,
            transition,
        });
        let look = sidebar_menu_button_variants(self.size);
        let trigger = TooltipTrigger::new()
            .plain(true)
            .attributes(self.attributes)
            .look(cn([look, self.look]))
            .data("active", self.is_active)
            .data("aria-current=page", self.is_active)
            .when_some(self.href, TooltipTrigger::href)
            .on_click(press)
            .children(mark)
            .children(self.children);
        Tooltip::new()
            .disabled(!shows_hint)
            .child(trigger)
            .child(TooltipContent::new().side(Side::Right).child(hint))
    }
}

fn sidebar_menu_badge() -> Look {
    let badge = Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .right_2()
        .flex()
        .h_8()
        .items_center()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .tabular()
        .text_color(theme().muted_foreground);
    fading_with_fold(badge)
}

ndekoui_gpui::control! { SidebarMenuBadge as "sidebar-menu-badge" {} }

impl RenderOnce for SidebarMenuBadge {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes
            .draw(cn([sidebar_menu_badge(), self.look]))
            .children(self.children)
    }
}

ndekoui_gpui::control! {
    SidebarMenuAction as "sidebar-menu-action" {
        props { shows_on_hover: bool = false }
        options { pressed: bool }
        texts { label }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for SidebarMenuAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut reveal = Look::new();
        if self.shows_on_hover {
            reveal = sidebar_action_on_hover();
        }
        let action = ActionButton {
            attributes: self.attributes,
            label: self.label,
            look: cn([sidebar_action(), reveal, self.look]),
            on_click: self.on_click,
        };
        action_button(window, cx, action)
            .when_some(self.pressed, |button, is_pressed| {
                button.aria_toggled(is_pressed.into())
            })
            .children(self.children)
    }
}

fn sidebar_menu_sub() -> Look {
    Look::new()
        .ml_4()
        .flex()
        .min_w_0()
        .flex_col()
        .gap(px(1.0))
        .border_color(theme().border)
        .hairline_l()
        .py_0p5()
        .pl_2()
        .group_data("sidebar", COLLAPSED_TO_ICONS, |look| look.hidden())
}

plain_part!(SidebarMenuSub as "sidebar-menu-sub", sidebar_menu_sub());

plain_part!(SidebarMenuSubItem as "sidebar-menu-sub-item", Look::new().relative());

ndekoui_gpui::control! {
    SidebarMenuSubButton as "sidebar-menu-sub-button" {
        props { is_active: bool = false }
        texts { href }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for SidebarMenuSubButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let light = Look::new().font_weight(FontWeight::NORMAL);
        let on_click = self.on_click;
        SidebarMenuButton::new()
            .attributes(self.attributes)
            .size(SidebarMenuButtonSize::Sm)
            .is_active(self.is_active)
            .when_some(self.href, SidebarMenuButton::href)
            .when_some(on_click, |button, on_click| {
                button.on_click(move |event| on_click.call(event))
            })
            .look(cn([light, self.look]))
            .children(self.children)
    }
}

ndekoui_gpui::control! {
    SidebarMenuSkeleton as "sidebar-menu-skeleton" {
        props { shows_icon: bool = true }
        texts { width }
    }
}

impl RenderOnce for SidebarMenuSkeleton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let row = Look::new().flex().h_8().items_center().gap_2().px_2();
        let given = self.width.as_deref().and_then(length_of);
        let width = given.unwrap_or(relative(0.7).into());
        let icon = self.shows_icon.then(|| {
            let look = Look::new().size_4().flex_shrink_0();
            Skeleton::new().look(look)
        });
        self.attributes
            .draw(cn([row, self.look]))
            .children(icon)
            .child(Skeleton::new().look(Look::new().h_3().w(width)))
    }
}
