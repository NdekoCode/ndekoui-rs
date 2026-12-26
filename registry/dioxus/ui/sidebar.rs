#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PanelLeftIcon, PanelRightIcon};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_is_narrow::{NarrowBox, use_is_narrow};
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::tooltip::{
    Side, Tooltip, TooltipContent, TooltipTrigger, TriggerRender,
};

const SHORTCUT_KEY: &str = "b";

const SHORTCUT_HINT: &str = "Meta+B Control+B";

const SHEET_NAME: &str = "sidebar";

const SHEET_CLOSER: &str = "[data-sheet-close=\"sidebar\"]";

const TRIGGER: &str = "[data-sidebar-trigger]";

const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-narrow="${mark}"] ${selector}`)?.focus();
});
"#;

const FOLLOW_SHORTCUT: &str = r#"
const followShortcut = (event) => {
  const isKey = event.key.toLowerCase() === "b";
  const hasCommand = event.metaKey || event.ctrlKey;
  const isShortcut = isKey && hasCommand;
  if (!isShortcut) {
    return;
  }
  event.preventDefault();
  dioxus.send(true);
};
document.addEventListener("keydown", followShortcut);
await dioxus.recv();
document.removeEventListener("keydown", followShortcut);
"#;

const PROVIDER: &str = "group/provider @container/sidebar text-foreground relative flex min-h-0 w-full outline-none [--sidebar-width:15rem] [--sidebar-width-icon:3rem] has-[[data-sidebar-variant=inset]]:bg-sidebar";

const ASIDE: &str = "group/sidebar relative hidden shrink-0 overflow-hidden transition-[width] duration-250 ease-(--ease-out-strong) motion-reduce:transition-none";

const PANEL: &str = "relative flex min-h-0 shrink-0 flex-col overflow-hidden transition-[width] duration-250 ease-(--ease-out-strong) motion-reduce:transition-none";

const STILL: &str = "transition-none";

const PANEL_FLOATING: &str =
    "bg-card hairline-ring ring-border m-2 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const INNER: &str = "flex min-h-0 w-(--sidebar-width) flex-1 flex-col";

const INSET: &str = "bg-background relative flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden group-has-[[data-sidebar-variant=inset]]/provider:hairline-ring group-has-[[data-sidebar-variant=inset]]/provider:ring-border group-has-[[data-sidebar-variant=inset]]/provider:m-2 group-has-[[data-sidebar-variant=inset]]/provider:rounded-lg group-has-[[data-sidebar-variant=inset]]/provider:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const RAIL: &str = "group/rail absolute inset-y-0 z-20 hidden w-3 cursor-pointer justify-center in-data-[slot=sidebar]:flex";

const RAIL_LINE: &str =
    "group-hover/rail:bg-foreground/20 h-full w-0.5 bg-transparent transition-colors duration-150";

const HEADER: &str = "flex shrink-0 flex-col gap-2 p-2";

const CONTENT: &str =
    "flex min-h-0 flex-1 flex-col overflow-x-hidden overflow-y-auto overscroll-contain";

const FOOTER: &str = "mt-auto flex shrink-0 flex-col gap-2 p-2";

const GROUP: &str = "relative flex w-full min-w-0 flex-col p-2";

const GROUP_LABEL: &str = "text-muted-foreground flex h-7 shrink-0 items-center gap-2 px-2 text-xs font-medium whitespace-nowrap transition-opacity duration-150 group-data-[collapsed=icon]/sidebar:opacity-0";

const MENU: &str = "flex w-full min-w-0 flex-col gap-px";

const MENU_ITEM: &str = "group/menu-item relative";

const MENU_BUTTON: &str = "relative isolate flex w-full min-w-0 items-center gap-2 overflow-hidden rounded-md text-left text-[13px] font-medium whitespace-nowrap text-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-inset focus-visible:ring-ring/25 group-has-[[data-slot=sidebar-menu-action]]/menu-item:pr-9 group-has-[[data-slot=sidebar-menu-badge]]/menu-item:pr-9 group-data-[collapsed=icon]/sidebar:w-8 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground";

const ACTIVE_MARK: &str = "bg-foreground/[0.07] absolute inset-0 -z-10";

const MENU_BADGE: &str = "text-muted-foreground pointer-events-none absolute top-0 right-2 flex h-8 items-center text-xs tabular-nums transition-opacity duration-150 group-data-[collapsed=icon]/sidebar:opacity-0";

pub const SIDEBAR_ACTION: &str = "text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground focus-visible:ring-ring/25 data-popup-open:bg-foreground/[0.06] data-popup-open:text-foreground data-popup-open:opacity-100 absolute top-1 right-1 flex size-6 items-center justify-center rounded-md outline-none transition-[background-color,color,opacity] duration-150 group-data-[collapsed=icon]/sidebar:invisible focus-visible:ring-[3px] [&_svg]:pointer-events-none [&_svg]:size-4";

pub const SIDEBAR_ACTION_ON_HOVER: &str = "opacity-0 group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 pointer-coarse:opacity-100";

const GROUP_ACTION: &str = "top-2.5 right-3";

const MENU_SUB: &str = "hairline-l border-border ml-4 flex min-w-0 flex-col gap-px py-0.5 pl-2 group-data-[collapsed=icon]/sidebar:hidden";

const SUB_BUTTON: &str = "font-normal";

const SUB_ITEM: &str = "relative";

const MENU_SKELETON: &str = "flex h-8 items-center gap-2 px-2";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

impl SidebarSide {
    fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    fn edge(self) -> &'static str {
        match self {
            Self::Left => "hairline-r border-border",
            Self::Right => "hairline-l border-border",
        }
    }

    fn rail(self) -> &'static str {
        match self {
            Self::Left => "right-0",
            Self::Right => "left-0",
        }
    }

    fn inline_sheet(self) -> InlineSheetSide {
        match self {
            Self::Left => InlineSheetSide::Start,
            Self::Right => InlineSheetSide::Bottom,
        }
    }

    fn inline_panel(self) -> &'static str {
        match self {
            Self::Left => "bg-sidebar p-1",
            Self::Right => "bg-sidebar h-[85%] p-1",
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
    fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Floating => "floating",
            Self::Inset => "inset",
        }
    }

    fn panel(self) -> &'static str {
        match self {
            Self::Plain => "bg-sidebar",
            Self::Floating => PANEL_FLOATING,
            Self::Inset => "bg-sidebar",
        }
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

    fn shown(self) -> &'static str {
        match self {
            Self::Compact => "@lg/sidebar:flex",
            Self::Default => "@3xl/sidebar:flex",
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
    fn class(self) -> &'static str {
        match self {
            Self::Sm => "h-7 px-2",
            Self::Default => "h-8 px-2",
            Self::Lg => "h-11 px-1",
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

    fn as_str(self) -> Option<&'static str> {
        match self {
            Self::Open => None,
            Self::Icons => Some("icon"),
            Self::Away => Some("offcanvas"),
        }
    }

    fn aside_width(self, variant: SidebarVariant) -> &'static str {
        let is_floating = variant == SidebarVariant::Floating;
        match (self, is_floating) {
            (Self::Open, false) => "w-(--sidebar-width)",
            (Self::Open, true) => "w-[calc(var(--sidebar-width)+1rem)]",
            (Self::Icons, false) => "w-(--sidebar-width-icon)",
            (Self::Icons, true) => "w-[calc(var(--sidebar-width-icon)+1rem)]",
            (Self::Away, _) => "w-0",
        }
    }

    fn panel_width(self) -> &'static str {
        if self == Self::Icons {
            return "w-(--sidebar-width-icon)";
        }
        "w-(--sidebar-width)"
    }
}

fn anchor_of(collapsible: SidebarCollapsible, side: SidebarSide) -> &'static str {
    let leaves_the_page = collapsible == SidebarCollapsible::Offcanvas;
    let is_left = side == SidebarSide::Left;
    let slides_left = leaves_the_page && is_left;
    if slides_left {
        return "justify-end";
    }
    ""
}

fn edge_of(variant: SidebarVariant, side: SidebarSide) -> &'static str {
    if variant == SidebarVariant::Plain {
        return side.edge();
    }
    ""
}

fn still_of(is_resizing: bool) -> &'static str {
    if is_resizing {
        return STILL;
    }
    ""
}

fn width_style_of(width: Option<String>) -> Option<String> {
    let width = width?;
    Some(format!("--sidebar-width:{width}"))
}

fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

pub fn sidebar_menu_button_variants(size: SidebarMenuButtonSize) -> String {
    let parts = [MENU_BUTTON, size.class()];
    parts.join(" ")
}

#[derive(Clone, Copy, PartialEq)]
pub struct SidebarContext {
    is_open: Memo<bool>,
    is_sheet_open: Signal<bool>,
    narrow: NarrowBox,
    is_contained: bool,
    has_shortcut: bool,
    breakpoint: SidebarBreakpoint,
    change_open: Callback<bool>,
}

impl SidebarContext {
    pub fn is_open(&self) -> bool {
        (self.is_open)()
    }

    pub fn is_narrow(&self) -> bool {
        self.narrow.is_narrow()
    }

    pub fn is_sheet_open(&self) -> bool {
        (self.is_sheet_open)()
    }

    pub fn is_shown(&self) -> bool {
        if self.is_narrow() {
            return self.is_sheet_open();
        }
        self.is_open()
    }

    pub fn set_open(&self, next: bool) {
        self.change_open.call(next);
    }

    pub fn open_sheet(&self) {
        let mut is_sheet_open = self.is_sheet_open;
        is_sheet_open.set(true);
        self.focus(SHEET_CLOSER);
    }

    pub fn close_sheet(&self) {
        let mut is_sheet_open = self.is_sheet_open;
        let is_shut = !*is_sheet_open.peek();
        if is_shut {
            return;
        }
        is_sheet_open.set(false);
        self.focus(TRIGGER);
    }

    pub fn toggle(&self) {
        let is_narrow = self.is_narrow();
        if !is_narrow {
            let is_open = *self.is_open.peek();
            self.set_open(!is_open);
            return;
        }
        let is_sheet_open = *self.is_sheet_open.peek();
        if is_sheet_open {
            self.close_sheet();
            return;
        }
        self.open_sheet();
    }

    fn focus(&self, selector: &str) {
        if !self.is_contained {
            return;
        }
        let Some(mark) = self.narrow.mark() else {
            return;
        };
        let script = document::eval(FOCUS_LATER);
        let _ = script.send((mark, selector));
    }
}

#[derive(Clone, Copy, PartialEq)]
struct PanelContext {
    is_rail: Memo<bool>,
    travel: TravelGroup,
}

pub fn use_sidebar() -> SidebarContext {
    use_context::<SidebarContext>()
}

async fn listen(mut script: Eval, context: SidebarContext) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        context.toggle();
    }
}

fn stop_listening(script: CopyValue<Option<Eval>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

fn is_shortcut(event: &KeyboardEvent) -> bool {
    let key = event.key().to_string();
    let is_key = key.to_lowercase() == SHORTCUT_KEY;
    let modifiers = event.modifiers();
    let has_command = modifiers.meta() || modifiers.ctrl();
    is_key && has_command
}

#[component]
pub fn SidebarProvider(
    open: Option<bool>,
    #[props(default = true)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] contained: bool,
    #[props(default = true)] shortcut: bool,
    #[props(default)] breakpoint: SidebarBreakpoint,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut held_open = use_signal(|| default_open);
    let is_open = use_memo(use_reactive((&open,), move |(open,)| {
        open.unwrap_or(held_open())
    }));
    let is_sheet_open = use_signal(|| false);
    let narrow = use_is_narrow(breakpoint.rem());
    let change_open = use_callback(move |next: bool| {
        held_open.set(next);
        if let Some(handler) = on_open_change {
            handler.call(next);
        }
    });
    let context = use_context_provider(|| SidebarContext {
        is_open,
        has_shortcut: shortcut,
        is_sheet_open,
        narrow,
        is_contained: contained,
        breakpoint,
        change_open,
    });

    let listens_on_page = shortcut && !contained;
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    use_effect(move || {
        if !listens_on_page {
            return;
        }
        let running = document::eval(FOLLOW_SHORTCUT);
        script.set(Some(running));
        spawn(listen(running, context));
    });
    use_drop(move || stop_listening(script));

    let listens_inside = shortcut && contained;
    let follow_shortcut = move |event: KeyboardEvent| {
        let is_wanted = listens_inside && is_shortcut(&event);
        if !is_wanted {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        context.toggle();
    };
    let tab_index = contained.then_some("-1");
    let classes = classes_of(PROVIDER, class);
    rsx! {
        div {
            "data-slot": "sidebar-provider",
            "data-ndekoui-narrow": narrow.mark(),
            tabindex: tab_index,
            onmounted: move |event| narrow.on_mounted(event),
            onkeydown: follow_shortcut,
            class: classes,
            ..attributes,
            {children}
        }
    }
}

#[component]
pub fn Sidebar(
    #[props(default)] side: SidebarSide,
    #[props(default)] variant: SidebarVariant,
    #[props(default)] collapsible: SidebarCollapsible,
    #[props(into, default = "Sidebar".to_string())] label: String,
    #[props(into, default = "Close the sidebar".to_string())] close_label: String,
    #[props(into)] width: Option<String>,
    #[props(default)] is_resizing: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let context = use_sidebar();
    let travel = use_travel_group();
    let is_rail = use_memo(use_reactive((&collapsible,), move |(collapsible,)| {
        let is_open = context.is_open();
        let is_narrow = context.is_narrow();
        let fold = Fold::of(collapsible, is_open);
        let is_icons = fold == Fold::Icons;
        is_icons && !is_narrow
    }));
    use_context_provider(|| PanelContext { is_rail, travel });

    let is_narrow = context.is_narrow();
    let is_in_box = is_narrow && context.is_contained;
    if is_in_box {
        return rsx! {
            InlineSheet {
                side: side.inline_sheet(),
                is_open: context.is_sheet_open(),
                on_close: move |()| context.close_sheet(),
                label,
                close_label,
                name: SHEET_NAME,
                panel_class: side.inline_panel(),
                {children}
            }
        };
    }
    if is_narrow {
        let mut is_sheet_open = context.is_sheet_open;
        return rsx! {
            Sheet {
                open: is_sheet_open(),
                on_open_change: move |next: bool| is_sheet_open.set(next),
                SheetContent {
                    side: side.sheet(),
                    close_label,
                    class: "bg-sidebar w-72 gap-0 p-1 pt-10",
                    SheetTitle { class: "sr-only", "{label}" }
                    {children}
                }
            }
        };
    }

    let fold = Fold::of(collapsible, context.is_open());
    let is_away = fold == Fold::Away;
    let still = still_of(is_resizing);
    let aside_class = cn(&[
        ASIDE,
        context.breakpoint.shown(),
        anchor_of(collapsible, side),
        fold.aside_width(variant),
        still,
    ]);
    let caller_classes = class.unwrap_or_default();
    let panel_class = cn(&[
        PANEL,
        variant.panel(),
        edge_of(variant, side),
        fold.panel_width(),
        still,
        &caller_classes,
    ]);
    rsx! {
        aside {
            "data-slot": "sidebar",
            "data-sidebar-variant": variant.as_str(),
            "data-side": side.as_str(),
            "data-collapsed": fold.as_str(),
            "inert": is_away.then_some(true),
            aria_label: label,
            style: width_style_of(width),
            class: aside_class,
            div { class: panel_class,
                div { class: INNER, {children} }
            }
        }
    }
}

#[component]
pub fn SidebarTrigger(
    #[props(default)] side: SidebarSide,
    #[props(into, default = "Toggle the sidebar".to_string())] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let context = use_sidebar();
    let is_shown = context.is_shown();
    let classes = classes_of("text-muted-foreground", class);
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class: classes,
            "data-sidebar-trigger": "",
            aria_label: label,
            aria_expanded: "{is_shown}",
            "aria-keyshortcuts": context.has_shortcut.then_some(SHORTCUT_HINT),
            onclick: move |_| context.toggle(),
            if side == SidebarSide::Left {
                PanelLeftIcon {}
            } else {
                PanelRightIcon {}
            }
        }
    }
}

#[component]
pub fn SidebarRail(#[props(default)] side: SidebarSide) -> Element {
    let context = use_sidebar();
    let classes = cn(&[RAIL, side.rail()]);
    rsx! {
        button {
            r#type: "button",
            tabindex: "-1",
            "data-slot": "sidebar-rail",
            aria_label: "Toggle the sidebar",
            onclick: move |_| context.toggle(),
            class: classes,
            span { class: RAIL_LINE }
        }
    }
}

#[component]
pub fn SidebarInset(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(INSET, class);
    rsx! {
        div { "data-slot": "sidebar-inset", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarHeader(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(HEADER, class);
    rsx! {
        div { "data-slot": "sidebar-header", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarContent(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CONTENT, class);
    rsx! {
        div { "data-slot": "sidebar-content", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarFooter(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(FOOTER, class);
    rsx! {
        div { "data-slot": "sidebar-footer", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarGroup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(GROUP, class);
    rsx! {
        div { "data-slot": "sidebar-group", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarGroupLabel(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(GROUP_LABEL, class);
    rsx! {
        div { "data-slot": "sidebar-group-label", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarGroupAction(
    #[props(into)] label: String,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SIDEBAR_ACTION, GROUP_ACTION, &caller_classes]);
    let press = move |event: MouseEvent| {
        if let Some(handler) = onclick {
            handler.call(event);
        }
    };
    rsx! {
        button {
            r#type: "button",
            "data-slot": "sidebar-group-action",
            aria_label: label,
            onclick: press,
            class: classes,
            {children}
        }
    }
}

#[component]
pub fn SidebarMenu(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(MENU, class);
    rsx! {
        ul { "data-slot": "sidebar-menu", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarMenuItem(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(MENU_ITEM, class);
    rsx! {
        li { "data-slot": "sidebar-menu-item", class: classes, ..attributes, {children} }
    }
}

#[component]
fn ActiveMark(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            style: "border-radius:6px",
            class: ACTIVE_MARK,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

#[component]
pub fn SidebarMenuButton(
    #[props(default)] is_active: bool,
    #[props(default)] size: SidebarMenuButtonSize,
    #[props(into)] href: Option<String>,
    #[props(into)] tooltip: Option<String>,
    #[props(default)] keeps_sheet: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    aria_expanded: Option<bool>,
    #[props(into)] aria_label: Option<String>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let context = use_sidebar();
    let panel = use_context::<PanelContext>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = spring_of(should_reduce_motion());
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&sidebar_menu_button_variants(size), &caller_classes]);
    let link_class = classes.clone();
    let is_link = href.is_some();
    let link = use_callback(move |trigger: TriggerRender| {
        rsx! {
            a {
                id: trigger.id,
                class: link_class.clone(),
                href: href.clone(),
                ..trigger.attributes,
                {trigger.children}
            }
        }
    });
    let press = move |event: MouseEvent| {
        if let Some(handler) = onclick {
            handler.call(event);
        }
        if !keeps_sheet {
            context.close_sheet();
        }
    };
    let hint = tooltip.unwrap_or_default();
    let has_hint = !hint.is_empty();
    let is_rail = (panel.is_rail)();
    let shows_hint = has_hint && is_rail;
    let expanded = aria_expanded.map(|is_expanded| is_expanded.to_string());
    rsx! {
        Tooltip { disabled: !shows_hint,
            TooltipTrigger {
                plain: true,
                render: is_link.then_some(link),
                class: classes,
                "data-active": is_active.then_some("true"),
                aria_current: aria_current_of(is_active),
                aria_expanded: expanded,
                aria_label,
                onclick: press,
                if is_active {
                    ActiveMark { travel: panel.travel, transition }
                }
                {children}
            }
            TooltipContent { side: Side::Right, "{hint}" }
        }
    }
}

#[component]
pub fn SidebarMenuBadge(#[props(into)] class: Option<String>, children: Element) -> Element {
    let classes = classes_of(MENU_BADGE, class);
    rsx! {
        span { "data-slot": "sidebar-menu-badge", class: classes, {children} }
    }
}

fn reveal_of(shows_on_hover: bool) -> &'static str {
    if shows_on_hover {
        return SIDEBAR_ACTION_ON_HOVER;
    }
    ""
}

#[component]
pub fn SidebarMenuAction(
    #[props(into)] label: String,
    #[props(default)] shows_on_hover: bool,
    pressed: Option<bool>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SIDEBAR_ACTION, reveal_of(shows_on_hover), &caller_classes]);
    let press = move |event: MouseEvent| {
        if let Some(handler) = onclick {
            handler.call(event);
        }
    };
    let pressed = pressed.map(|is_pressed| is_pressed.to_string());
    rsx! {
        button {
            r#type: "button",
            "data-slot": "sidebar-menu-action",
            aria_label: label,
            aria_pressed: pressed,
            onclick: press,
            class: classes,
            {children}
        }
    }
}

#[component]
pub fn SidebarMenuSub(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(MENU_SUB, class);
    rsx! {
        ul { "data-slot": "sidebar-menu-sub", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn SidebarMenuSubItem(#[props(into)] class: Option<String>, children: Element) -> Element {
    let classes = classes_of(SUB_ITEM, class);
    rsx! {
        li { "data-slot": "sidebar-menu-sub-item", class: classes, {children} }
    }
}

#[component]
pub fn SidebarMenuSubButton(
    #[props(default)] is_active: bool,
    #[props(into)] href: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = classes_of(SUB_BUTTON, class);
    rsx! {
        SidebarMenuButton {
            size: SidebarMenuButtonSize::Sm,
            is_active,
            href,
            onclick,
            class: classes,
            {children}
        }
    }
}

#[component]
pub fn SidebarMenuSkeleton(
    #[props(default = true)] shows_icon: bool,
    #[props(into, default = "70%".to_string())] width: String,
) -> Element {
    rsx! {
        div { "data-slot": "sidebar-menu-skeleton", class: MENU_SKELETON,
            if shows_icon {
                Skeleton { class: "size-4 shrink-0" }
            }
            Skeleton { class: "h-3", style: "width:{width}" }
        }
    }
}
