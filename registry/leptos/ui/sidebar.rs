#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PanelLeftIcon, PanelRightIcon};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_is_narrow::use_is_narrow;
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

fn classes_of(own: &'static str, class: MaybeProp<String>) -> impl Fn() -> String + Clone {
    move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[own, &caller_classes])
    }
}

pub fn sidebar_menu_button_variants(size: SidebarMenuButtonSize) -> String {
    let parts = [MENU_BUTTON, size.class()];
    parts.join(" ")
}

fn focus_in(root: NodeRef<Div>, selector: &'static str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let found = root.query_selector(selector);
    let Ok(Some(element)) = found else {
        return;
    };
    let Ok(target) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

#[derive(Clone, Copy)]
pub struct SidebarContext {
    is_open: Signal<bool>,
    is_sheet_open: RwSignal<bool>,
    is_narrow: Signal<bool>,
    root: NodeRef<Div>,
    is_contained: bool,
    has_shortcut: bool,
    breakpoint: SidebarBreakpoint,
    change_open: Callback<bool>,
}

impl SidebarContext {
    pub fn is_open(&self) -> bool {
        self.is_open.get()
    }

    pub fn is_narrow(&self) -> bool {
        self.is_narrow.get()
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
        self.change_open.run(next);
    }

    pub fn open_sheet(&self) {
        self.is_sheet_open.set(true);
        self.focus(SHEET_CLOSER);
    }

    pub fn close_sheet(&self) {
        let is_shut = !self.is_sheet_open.get_untracked();
        if is_shut {
            return;
        }
        self.is_sheet_open.set(false);
        self.focus(TRIGGER);
    }

    pub fn toggle(&self) {
        let is_narrow = self.is_narrow.get_untracked();
        if !is_narrow {
            let is_open = self.is_open.get_untracked();
            self.set_open(!is_open);
            return;
        }
        let is_sheet_open = self.is_sheet_open.get_untracked();
        if is_sheet_open {
            self.close_sheet();
            return;
        }
        self.open_sheet();
    }

    fn focus(&self, selector: &'static str) {
        if !self.is_contained {
            return;
        }
        let root = self.root;
        request_animation_frame(move || focus_in(root, selector));
    }
}

#[derive(Clone, Copy)]
struct PanelContext {
    is_rail: Signal<bool>,
    travel: TravelGroup,
}

pub fn use_sidebar() -> SidebarContext {
    expect_context::<SidebarContext>()
}

fn is_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let is_key = key.to_lowercase() == SHORTCUT_KEY;
    let has_command = event.meta_key() || event.ctrl_key();
    is_key && has_command
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Page,
    Box,
    Sheet,
}

impl Place {
    fn of(is_narrow: bool, is_contained: bool) -> Self {
        if !is_narrow {
            return Self::Page;
        }
        if is_contained {
            return Self::Box;
        }
        Self::Sheet
    }
}

#[component]
pub fn SidebarProvider(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(default = true)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(optional)] contained: bool,
    #[prop(default = true)] shortcut: bool,
    #[prop(optional)] breakpoint: SidebarBreakpoint,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let root = NodeRef::<Div>::new();
    let held_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let held = held_open.get();
        open.get().unwrap_or(held)
    });
    let is_sheet_open = RwSignal::new(false);
    let is_narrow = use_is_narrow(root, breakpoint.rem());
    let change_open = Callback::new(move |next: bool| {
        held_open.set(next);
        if let Some(handler) = on_open_change {
            handler.run(next);
        }
    });
    let context = SidebarContext {
        is_open,
        has_shortcut: shortcut,
        is_sheet_open,
        is_narrow,
        root,
        is_contained: contained,
        breakpoint,
        change_open,
    };
    provide_context(context);

    let listens_on_page = shortcut && !contained;
    Effect::new(move |_| {
        if !listens_on_page {
            return;
        }
        let handle = window_event_listener(ev::keydown, move |event| {
            if !is_shortcut(&event) {
                return;
            }
            event.prevent_default();
            context.toggle();
        });
        on_cleanup(move || handle.remove());
    });

    let listens_inside = shortcut && contained;
    let follow_shortcut = move |event: ev::KeyboardEvent| {
        let is_wanted = listens_inside && is_shortcut(&event);
        if !is_wanted {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        context.toggle();
    };
    let tab_index = contained.then_some("-1");
    view! {
        <div
            data-slot="sidebar-provider"
            node_ref=root
            tabindex=tab_index
            on:keydown=follow_shortcut
            class=classes_of(PROVIDER, class)
        >
            {children()}
        </div>
    }
}

#[component]
pub fn Sidebar(
    #[prop(optional)] side: SidebarSide,
    #[prop(optional)] variant: SidebarVariant,
    #[prop(optional)] collapsible: SidebarCollapsible,
    #[prop(into, default = "Sidebar".to_string())] label: String,
    #[prop(into, default = "Close the sidebar".to_string())] close_label: String,
    #[prop(into, optional)] width: MaybeProp<String>,
    #[prop(into, optional)] is_resizing: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_sidebar();
    let travel = use_travel_group();
    let fold = Memo::new(move |_| Fold::of(collapsible, context.is_open()));
    let is_rail = Signal::derive(move || {
        let is_icons = fold.get() == Fold::Icons;
        let is_narrow = context.is_narrow();
        is_icons && !is_narrow
    });
    provide_context(PanelContext { is_rail, travel });

    let label = StoredValue::new(label);
    let close_label = StoredValue::new(close_label);
    let children = StoredValue::new(children);
    let draw = move || children.with_value(|children| children());

    let in_box = move || {
        let close = Callback::new(move |()| context.close_sheet());
        view! {
            <InlineSheet
                side=side.inline_sheet()
                is_open=context.is_sheet_open
                on_close=close
                label=label.get_value()
                close_label=close_label.get_value()
                name=SHEET_NAME
                panel_class=side.inline_panel()
            >
                {draw()}
            </InlineSheet>
        }
    };
    let in_sheet = move || {
        let follow_sheet = move |next: bool| context.is_sheet_open.set(next);
        view! {
            <Sheet open=context.is_sheet_open on_open_change=follow_sheet>
                <SheetContent
                    side=side.sheet()
                    close_label=close_label.get_value()
                    class="bg-sidebar w-72 gap-0 p-1 pt-10"
                >
                    <SheetTitle class="sr-only">{label.get_value()}</SheetTitle>
                    {draw()}
                </SheetContent>
            </Sheet>
        }
    };
    let on_page = move || {
        let is_away = move || fold.get() == Fold::Away;
        let aside_class = move || {
            cn(&[
                ASIDE,
                context.breakpoint.shown(),
                anchor_of(collapsible, side),
                fold.get().aside_width(variant),
                still_of(is_resizing.get()),
            ])
        };
        let panel_class = move || {
            let caller_class = class.get();
            let caller_classes = caller_class.unwrap_or_default();
            cn(&[
                PANEL,
                variant.panel(),
                edge_of(variant, side),
                fold.get().panel_width(),
                still_of(is_resizing.get()),
                &caller_classes,
            ])
        };
        view! {
            <aside
                data-slot="sidebar"
                data-sidebar-variant=variant.as_str()
                data-side=side.as_str()
                data-collapsed=move || fold.get().as_str()
                inert=is_away
                aria-label=label.get_value()
                style=move || width_style_of(width.get())
                class=aside_class
            >
                <div class=panel_class>
                    <div class=INNER>{draw()}</div>
                </div>
            </aside>
        }
    };
    let place = Memo::new(move |_| Place::of(context.is_narrow(), context.is_contained));
    move || match place.get() {
        Place::Page => on_page().into_any(),
        Place::Box => in_box().into_any(),
        Place::Sheet => in_sheet().into_any(),
    }
}

#[component]
pub fn SidebarTrigger(
    #[prop(optional)] side: SidebarSide,
    #[prop(into, default = "Toggle the sidebar".to_string())] label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let context = use_sidebar();
    let expanded = move || context.is_shown().to_string();
    let toggle = move |_: ev::MouseEvent| context.toggle();
    let icon = match side {
        SidebarSide::Left => view! { <PanelLeftIcon /> }.into_any(),
        SidebarSide::Right => view! { <PanelRightIcon /> }.into_any(),
    };
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class=Signal::derive(classes_of("text-muted-foreground", class))
            attr:data-sidebar-trigger=""
            attr:aria-label=label
            attr:aria-expanded=expanded
            attr:aria-keyshortcuts=context.has_shortcut.then_some(SHORTCUT_HINT)
            on_click=toggle
        >
            {icon}
        </Button>
    }
}

#[component]
pub fn SidebarRail(#[prop(optional)] side: SidebarSide) -> impl IntoView {
    let context = use_sidebar();
    let classes = cn(&[RAIL, side.rail()]);
    view! {
        <button
            type="button"
            tabindex="-1"
            data-slot="sidebar-rail"
            aria-label="Toggle the sidebar"
            on:click=move |_| context.toggle()
            class=classes
        >
            <span class=RAIL_LINE></span>
        </button>
    }
}

#[component]
pub fn SidebarInset(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="sidebar-inset" class=classes_of(INSET, class)>
            {children()}
        </div>
    }
}

#[component]
pub fn SidebarHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="sidebar-header" class=classes_of(HEADER, class)>
            {children()}
        </div>
    }
}

#[component]
pub fn SidebarContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="sidebar-content" class=classes_of(CONTENT, class)>
            {children()}
        </div>
    }
}

#[component]
pub fn SidebarFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="sidebar-footer" class=classes_of(FOOTER, class)>
            {children()}
        </div>
    }
}

#[component]
pub fn SidebarGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="sidebar-group" class=classes_of(GROUP, class)>
            {children()}
        </div>
    }
}

#[component]
pub fn SidebarGroupLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="sidebar-group-label" class=classes_of(GROUP_LABEL, class)>
            {children()}
        </div>
    }
}

#[component]
pub fn SidebarGroupAction(
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SIDEBAR_ACTION, GROUP_ACTION, &caller_classes])
    };
    let press = move |event: ev::MouseEvent| {
        if let Some(handler) = on_click {
            handler.run(event);
        }
    };
    view! {
        <button
            type="button"
            data-slot="sidebar-group-action"
            aria-label=move || label.get()
            on:click=press
            class=classes
        >
            {children()}
        </button>
    }
}

#[component]
pub fn SidebarMenu(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <ul data-slot="sidebar-menu" class=classes_of(MENU, class)>
            {children()}
        </ul>
    }
}

#[component]
pub fn SidebarMenuItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <li data-slot="sidebar-menu-item" class=classes_of(MENU_ITEM, class)>
            {children()}
        </li>
    }
}

#[component]
fn ActiveMark(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! {
        <span
            aria-hidden="true"
            node_ref=mark.node()
            style="border-radius:6px"
            class=ACTIVE_MARK
        ></span>
    }
}

#[component]
pub fn SidebarMenuButton(
    #[prop(into, optional)] is_active: Signal<bool>,
    #[prop(optional)] size: SidebarMenuButtonSize,
    #[prop(into, optional)] href: Option<String>,
    #[prop(into, optional)] tooltip: MaybeProp<String>,
    #[prop(optional)] keeps_sheet: bool,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] aria_expanded: MaybeProp<bool>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_sidebar();
    let panel = expect_context::<PanelContext>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let classes = Signal::derive(move || {
        let own = sidebar_menu_button_variants(size);
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[&own, &caller_classes])
    });
    let link = href.map(|href| {
        Callback::new(move |trigger: TriggerRender| {
            let TriggerRender {
                id,
                on_click,
                on_pointer_down,
                trigger_attribute,
                disabled_attribute,
                popup_open,
                children,
            } = trigger;
            let click = move |event: ev::MouseEvent| on_click.run(event);
            let pointer_down = move |event: ev::PointerEvent| on_pointer_down.run(event);
            view! {
                <a
                    id=id
                    class=classes
                    href=href.clone()
                    data-base-ui-tooltip-trigger=trigger_attribute
                    data-trigger-disabled=disabled_attribute
                    data-popup-open=popup_open
                    on:click=click
                    on:pointerdown=pointer_down
                >
                    {children()}
                </a>
            }
            .into_any()
        })
    });
    let press = Callback::new(move |event: ev::MouseEvent| {
        if let Some(handler) = on_click {
            handler.run(event);
        }
        if !keeps_sheet {
            context.close_sheet();
        }
    });
    let is_hint_off = Signal::derive(move || {
        let has_hint = tooltip.get().is_some();
        let is_rail = panel.is_rail.get();
        let shows_hint = has_hint && is_rail;
        !shows_hint
    });
    let active_mark = move || {
        let is_shown = is_active.get();
        is_shown.then(|| view! { <ActiveMark travel=panel.travel transition=transition /> })
    };
    let expanded = move || {
        let is_expanded = aria_expanded.get()?;
        Some(is_expanded.to_string())
    };
    view! {
        <Tooltip disabled=is_hint_off>
            <TooltipTrigger
                plain=true
                nostrip:render=link
                class=classes
                attr:data-active=move || is_active.get().then_some("true")
                attr:aria-current=move || aria_current_of(is_active.get())
                attr:aria-expanded=expanded
                attr:aria-label=move || aria_label.get()
                on_click=press
            >
                {active_mark}
                {children()}
            </TooltipTrigger>
            <TooltipContent side=Side::Right>{move || tooltip.get()}</TooltipContent>
        </Tooltip>
    }
}

#[component]
pub fn SidebarMenuBadge(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <span data-slot="sidebar-menu-badge" class=classes_of(MENU_BADGE, class)>
            {children()}
        </span>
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
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] shows_on_hover: Signal<bool>,
    #[prop(into, optional)] pressed: MaybeProp<bool>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            SIDEBAR_ACTION,
            reveal_of(shows_on_hover.get()),
            &caller_classes,
        ])
    };
    let press = move |event: ev::MouseEvent| {
        if let Some(handler) = on_click {
            handler.run(event);
        }
    };
    let pressed_text = move || {
        let is_pressed = pressed.get()?;
        Some(is_pressed.to_string())
    };
    view! {
        <button
            type="button"
            data-slot="sidebar-menu-action"
            aria-label=move || label.get()
            aria-pressed=pressed_text
            on:click=press
            class=classes
        >
            {children()}
        </button>
    }
}

#[component]
pub fn SidebarMenuSub(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <ul data-slot="sidebar-menu-sub" class=classes_of(MENU_SUB, class)>
            {children()}
        </ul>
    }
}

#[component]
pub fn SidebarMenuSubItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <li data-slot="sidebar-menu-sub-item" class=classes_of(SUB_ITEM, class)>
            {children()}
        </li>
    }
}

#[component]
pub fn SidebarMenuSubButton(
    #[prop(into, optional)] is_active: Signal<bool>,
    #[prop(into, optional)] href: Option<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <SidebarMenuButton
            size=SidebarMenuButtonSize::Sm
            is_active=is_active
            nostrip:href=href
            nostrip:on_click=on_click
            class=Signal::derive(classes_of(SUB_BUTTON, class))
        >
            {children()}
        </SidebarMenuButton>
    }
}

#[component]
pub fn SidebarMenuSkeleton(
    #[prop(default = true)] shows_icon: bool,
    #[prop(into, default = "70%".to_string())] width: String,
) -> impl IntoView {
    let icon = shows_icon.then(|| view! { <Skeleton class="size-4 shrink-0" /> });
    view! {
        <div data-slot="sidebar-menu-skeleton" class=MENU_SKELETON>
            {icon}
            <Skeleton class="h-3" attr:style=format!("width:{width}") />
        </div>
    }
}
