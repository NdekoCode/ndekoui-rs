#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::rc::Rc;

use gpui::{
    ClickEvent, Empty, FocusHandle, KeyDownEvent, MouseClickEvent, MouseDownEvent, MouseUpEvent,
    Role, Toggled,
};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Attributes, text_of, use_focus_handle};
use ndekoui_gpui::focus_trap::InitialFocusTarget;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::layer::{
    BareButton, Floating, Layer, LayerOptions, Row, Rows, Spot, anchor_probe, bare_button,
    float_beside, floating, is_kept_by, mark_trigger, parts, typeahead_entries, use_anchor,
    use_focus_out, use_layer, use_popup_focus, use_rows, use_stage,
};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::popup::{InteractionType, OpenChangeReason};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{now_ms, wait_ms};
use ndekoui_gpui::typeahead::{TypeaheadOptions, use_typeahead};

pub use ndekoui_gpui::position::{Align, Side};

use crate::components::lib::recipes::{
    menu_item, menu_item_destructive, menu_label, menu_popup, menu_separator, menu_shortcut,
};
use crate::components::ui::dialog::without_reason;
use crate::components::ui::popover::plain_part;
use crate::components::ui::selected_mark::SelectedMark;

const EXIT_MS: u64 = 100;

const MENU_RESET_MS: u32 = 500;

const MARK_MS: u64 = 150;

const SUB_OPEN_MS: u64 = 100;

/// How long an open sub-menu waits for a pointer that crosses other items on its way to it.
const SUB_CLOSE_MS: u64 = 200;

/// A press that opens the menu does not choose the item that comes under the pointer.
const PRESS_GRACE_MS: f64 = 200.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    Destructive,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Edge {
    First,
    Last,
}

/// One menu: the root one, or a sub-menu, which knows the menu it is opened from.
#[derive(Clone, Copy)]
pub(crate) struct Menu {
    pub layer: Layer,
    pub rows: Rows,
    root: Layer,
    parent: CopyValue<Option<Menu>>,
    is_modal: bool,
    pub is_disabled: bool,
    /// Goes to the next menu of a bar, or to the one before.
    pub step_aside: CopyValue<Option<Callback<isize>>>,
    focus: CopyValue<Option<FocusHandle>>,
    opens_on: CopyValue<Option<Edge>>,
    opened_at: CopyValue<f64>,
    hover_timer: CopyValue<Option<Task>>,
    /// The row of the parent menu that opens this one.
    trigger_row: CopyValue<Option<usize>>,
    /// The row whose sub-menu is open, or was the last one to be.
    open_row: CopyValue<Option<usize>>,
}

impl Menu {
    pub(crate) fn open(&self, edge: Option<Edge>, reason: OpenChangeReason) {
        self.stop_timer();
        self.opens_on.set(edge);
        match self.parent.get() {
            Some(parent) => parent.make_room_for(self.trigger_row.get()),
            None => self.opened_at.set(now_ms()),
        }
        self.layer.set_opened_with(edge.is_some());
        let is_hovered = reason == OpenChangeReason::TriggerHover;
        if is_hovered {
            self.layer.forget_opened_with();
        }
        self.layer.change(true, reason);
    }

    /// One sub-menu is open at a time.
    fn make_room_for(&self, row: Option<usize>) {
        self.stop_timer();
        self.layer.close_inner(OpenChangeReason::SiblingOpen);
        self.open_row.set(row);
    }

    fn close(&self, reason: OpenChangeReason) {
        self.stop_timer();
        self.layer.close_inner(reason);
        self.layer.change(false, reason);
    }

    fn close_all(&self, reason: OpenChangeReason) {
        self.root.close_inner(reason);
        self.root.change(false, reason);
    }

    /// Left and Right, when they neither open a sub-menu nor leave one.
    fn turn(&self, step: isize) {
        if let Some(parent) = self.parent.get() {
            parent.turn(step);
            return;
        }
        let step_aside = self.step_aside.get();
        if let Some(step_aside) = step_aside {
            step_aside.call(step);
        }
    }

    fn stop_timer(&self) {
        let timer = self.hover_timer.write().take();
        if let Some(timer) = timer {
            timer.cancel();
        }
    }

    fn after(&self, delay_ms: u64, work: impl FnOnce() + 'static) {
        self.stop_timer();
        let timer = spawn(async move {
            wait_ms(delay_ms).await;
            work();
        });
        self.hover_timer.set(Some(timer));
    }

    fn is_on_trigger(&self, parent: Menu) -> bool {
        let trigger_row = self.trigger_row.get();
        trigger_row.is_some_and(|index| parent.rows.is_active(index))
    }

    /// Whether the press that opened the menu may still be going on.
    fn is_just_open(&self) -> bool {
        let elapsed = now_ms() - self.opened_at.get();
        elapsed < PRESS_GRACE_MS
    }

    /// The pointer moves on a row: this menu takes the keys, and the menu it is opened from
    /// shows the row that opened it again.
    fn hover_row(&self, index: usize, window: &mut Window, cx: &mut App) {
        let is_same = self.rows.is_active(index);
        self.rows.set_active(Some(index));
        if let Some(parent) = self.parent.get() {
            parent.stop_timer();
            parent.rows.set_active(self.trigger_row.get());
        }
        if let Some(focus) = self.focus.get() {
            let has_focus = focus.contains_focused(window, cx);
            if !has_focus {
                focus.focus(window, cx);
            }
        }
        if is_same {
            return;
        }
        let menu = *self;
        let has_open_sub = menu.layer.has_open_inner();
        let is_its_own = menu.open_row.get() == Some(index);
        if !has_open_sub || is_its_own {
            menu.stop_timer();
            return;
        }
        menu.after(SUB_CLOSE_MS, move || {
            let is_still_here = menu.rows.is_active(index);
            if is_still_here {
                menu.layer.close_inner(OpenChangeReason::SiblingOpen);
            }
        });
    }

    /// Goes to the first or the last row when the keys opened the menu. The rows are known from
    /// the second draw on.
    fn start_on_edge(&self, rows: &[Row], is_first_draw: bool, window: &mut Window) {
        let Some(edge) = self.opens_on.get() else {
            return;
        };
        if is_first_draw {
            window.request_animation_frame();
            return;
        }
        self.opens_on.set(None);
        self.rows.reach_edge(rows, edge == Edge::Last);
    }

    fn leave_row(&self, index: usize) {
        let is_here = self.rows.is_active(index);
        let has_open_sub = self.layer.has_open_inner();
        if is_here && !has_open_sub {
            self.rows.set_active(None);
        }
    }

    fn key_down(&self, event: &KeyDownEvent) -> bool {
        let key = event.keystroke.key.as_str();
        let is_sub = self.parent.peek().is_some();
        match key {
            "escape" => self.close(OpenChangeReason::EscapeKey),
            "enter" | "space" => {
                if !event.is_held {
                    self.rows.press();
                }
            }
            "right" if self.rows.is_on_branch() => self.rows.press(),
            "right" => self.turn(1),
            "left" if is_sub => self.close(OpenChangeReason::ListNavigation),
            "left" => self.turn(-1),
            _ => return self.rows.step(key),
        }
        true
    }
}

#[track_caller]
pub(crate) fn use_menu(window: &mut Window, cx: &mut App) -> Menu {
    use_context(window, cx)
}

pub(crate) struct MenuRoot {
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<Callback<bool>>,
    pub is_modal: bool,
    pub is_disabled: bool,
    pub parent: Option<Menu>,
}

#[track_caller]
pub(crate) fn use_menu_root(window: &mut Window, cx: &mut App, options: MenuRoot) -> Menu {
    let layer = use_layer(
        window,
        cx,
        LayerOptions {
            open: options.open,
            default_open: options.default_open,
            on_open_change: without_reason(options.on_open_change),
        },
    );
    let parent = options.parent;
    let root = parent.map_or(layer, |parent| parent.root);
    Menu {
        layer,
        rows: use_rows(window, cx),
        root,
        parent: use_hook(window, cx, || CopyValue::new(parent)),
        is_modal: options.is_modal,
        is_disabled: options.is_disabled,
        step_aside: use_hook(window, cx, || CopyValue::new(None)),
        focus: use_hook(window, cx, || CopyValue::new(None)),
        opens_on: use_hook(window, cx, || CopyValue::new(None)),
        opened_at: use_hook(window, cx, || CopyValue::new(0.0)),
        hover_timer: use_hook(window, cx, || CopyValue::new(None)),
        trigger_row: use_hook(window, cx, || CopyValue::new(None)),
        open_row: use_hook(window, cx, || CopyValue::new(None)),
    }
}

control! {
    DropdownMenu as "dropdown-menu" {
        props {
            default_open: bool = false,
            modal: bool = true,
            disabled: bool = false,
        }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu_root(
            window,
            cx,
            MenuRoot {
                open: self.open,
                default_open: self.default_open,
                on_open_change: self.on_open_change,
                is_modal: self.modal,
                is_disabled: self.disabled,
                parent: None,
            },
        );
        provide(menu.layer, provide(menu, parts(self.children)))
    }
}

control! {
    DropdownMenuTrigger as "dropdown-menu-trigger" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for DropdownMenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let anchor = use_anchor(window, cx, menu.layer);
        let is_disabled = self.disabled || menu.is_disabled;
        let on_click = self.on_click;
        let button = BareButton {
            attributes: self.attributes,
            look: self.look,
            disabled: is_disabled,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |event, window, cx| {
            is_kept_by(on_click.as_ref(), event, window, cx);
        });
        opens_menu(button, menu, is_disabled)
            .children(self.children)
            .child(anchor_probe(anchor))
    }
}

/// Makes a button open the menu: a press with the pointer, Enter, Space or an arrow.
pub(crate) fn opens_menu(button: Boxed, menu: Menu, is_disabled: bool) -> Boxed {
    let button = mark_trigger(button, menu.layer.is_open());
    if is_disabled {
        return button;
    }
    button
        .on_mouse_down(MouseButton::Left, move |_, _, _| {
            if menu.layer.is_open() {
                menu.close_all(OpenChangeReason::TriggerPress);
                return;
            }
            menu.open(None, OpenChangeReason::TriggerPress);
        })
        .on_key_down(move |event, _, cx| {
            let edge = match event.keystroke.key.as_str() {
                "enter" | "space" | "down" => Edge::First,
                "up" => Edge::Last,
                _ => return,
            };
            if event.is_held || menu.layer.is_open() {
                return;
            }
            cx.stop_propagation();
            menu.open(Some(edge), OpenChangeReason::TriggerPress);
        })
}

pub(crate) struct Content {
    pub menu: Menu,
    pub look: Look,
    pub spot: Spot,
    pub attributes: Attributes,
    pub children: Vec<AnyElement>,
}

#[track_caller]
pub(crate) fn menu_content(window: &mut Window, cx: &mut App, content: Content) -> Floating {
    let menu = content.menu;
    let layer = menu.layer;
    let is_open = layer.is_open();
    let stage = use_stage(window, cx, is_open, EXIT_MS);
    let inside = use_focus_handle(window, cx);
    menu.focus.set(Some(inside.clone()));
    let is_sub = menu.parent.peek().is_some();
    let choose = Callback::new(move |opened_with: Option<InteractionType>| {
        let is_hovered = is_sub && opened_with.is_none();
        if is_hovered {
            return InitialFocusTarget::Unchanged;
        }
        InitialFocusTarget::Popup
    });
    use_popup_focus(window, cx, layer, &inside, Some(choose));
    use_focus_out(window, cx, layer, &inside, move || {
        menu.close_all(OpenChangeReason::FocusOut);
    });
    let last_rows = menu.rows.start_draw();
    let active = menu.rows.active();
    let mut typing = TypeaheadOptions::new(Callback::new(move |index| {
        menu.rows.reach(Some(index));
    }));
    typing.open = is_open;
    typing.items = typeahead_entries(&last_rows);
    typing.active = active;
    typing.reset_ms = MENU_RESET_MS;
    let typeahead = use_typeahead(window, cx, typing);
    use_reactive_effect(window, cx, is_open, move |is_open| {
        if is_open {
            return;
        }
        layer.close_inner(OpenChangeReason::None);
        menu.rows.set_active(None);
    });
    if !stage.is_mounted {
        return floating(None);
    }
    menu.start_on_edge(&last_rows, stage.is_first, window);
    let look = cn([menu_popup(), layer.origin(), content.look]);
    let closes_on_press = is_open && !is_sub && !menu.is_modal;
    let popup = layer
        .described(content.attributes, Role::Menu)
        .draw(look)
        .track_focus(&inside.tab_stop(false))
        .track_scroll(&menu.rows.scroll())
        .on_key_down(move |event, window, cx| {
            let is_typed = typeahead.key_down(event, window, cx);
            if is_typed {
                return;
            }
            let is_handled = menu.key_down(event);
            if is_handled {
                cx.stop_propagation();
            }
        })
        .when(closes_on_press, |popup| {
            popup.on_mouse_down_out(move |event, _, _| layer.press_outside(event))
        })
        .children(content.children);
    let popup = stage.mark(popup, is_open);
    let anchor = layer.anchor_bounds();
    float_beside(layer, anchor, content.spot, popup, window)
}

control! {
    DropdownMenuContent as "dropdown-menu-content" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 6.0,
            align: Align = Align::Start,
            align_offset: f64 = 0.0,
        }
    }
}

impl RenderOnce for DropdownMenuContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let is_open = menu.layer.is_open();
        let content = Content {
            menu,
            look: self.look,
            spot: Spot {
                side: self.side,
                side_offset: self.side_offset,
                align: self.align,
                align_offset: self.align_offset,
                is_modal: is_open && menu.is_modal,
                takes_pointer: true,
            },
            attributes: self.attributes,
            children: self.children,
        };
        menu_content(window, cx, content)
    }
}

/// The rows of a group, one under the other.
fn group_box(mut attributes: Attributes, look: Look, children: Vec<AnyElement>) -> Boxed {
    attributes.set_default_role(Role::Group);
    let column = Look::new().flex().flex_col();
    attributes.draw(cn([column, look])).children(children)
}

control! { DropdownMenuGroup as "dropdown-menu-group" {} }

impl RenderOnce for DropdownMenuGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        group_box(self.attributes, self.look, self.children)
    }
}

fn inset_look(is_inset: bool) -> Look {
    if is_inset {
        return Look::new().pl_8();
    }
    Look::new()
}

control! {
    DropdownMenuLabel as "dropdown-menu-label" {
        props { inset: bool = false }
    }
}

impl RenderOnce for DropdownMenuLabel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([menu_label(), inset_look(self.inset), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}

plain_part!(DropdownMenuGroupLabel as "dropdown-menu-group-label", menu_label());

struct Item {
    menu: Menu,
    attributes: Attributes,
    role: Role,
    look: Look,
    disabled: bool,
    label: Option<SharedString>,
    closes: bool,
    is_branch: bool,
    press: Callback<ClickEvent>,
}

fn click_of(up: &MouseUpEvent) -> ClickEvent {
    let down = MouseDownEvent {
        button: up.button,
        position: up.position,
        modifiers: up.modifiers,
        click_count: up.click_count,
        first_mouse: false,
    };
    ClickEvent::Mouse(MouseClickEvent {
        down,
        up: up.clone(),
    })
}

/// A row of a menu. It is chosen when the pointer is released on it, so that a press can go from
/// the trigger to the item in one move.
fn menu_row(item: Item, mut children: Vec<AnyElement>) -> Boxed {
    let menu = item.menu;
    let label = item.label.or_else(|| text_of(&mut children));
    let press = item.press;
    let closes = item.closes;
    let choose: Rc<dyn Fn(ClickEvent)> = Rc::new(move |event| {
        press.call(event);
        if closes {
            menu.close_all(OpenChangeReason::ItemPress);
        }
    });
    let pressed = choose.clone();
    let index = menu.rows.join(Row {
        label: label.clone(),
        disabled: item.disabled,
        is_branch: item.is_branch,
        press: Callback::new(move |event| pressed(event)),
    });
    let is_active = menu.rows.is_active(index);
    let is_enabled = !item.disabled;
    let mut attributes = item.attributes;
    attributes.set_default_role(item.role);
    let spoken = attributes.label().or(label);
    if let Some(spoken) = spoken {
        attributes.set_label(spoken);
    }
    attributes
        .draw(item.look)
        .when(is_active, |row| row.aria_active_descendant())
        .data("highlighted", is_active)
        .data("disabled", item.disabled)
        .children(children)
        .child(menu.rows.probe(index))
        .when(is_enabled, |row| {
            row.on_mouse_move(move |_, window, cx| menu.hover_row(index, window, cx))
                .on_hover(move |is_over, _, _| {
                    if *is_over {
                        return;
                    }
                    menu.leave_row(index);
                })
                .on_mouse_up(MouseButton::Left, move |event, _, _| {
                    if menu.is_just_open() {
                        return;
                    }
                    choose(click_of(event));
                })
        })
}

control! {
    DropdownMenuItem as "dropdown-menu-item" {
        props {
            inset: bool = false,
            variant: DropdownMenuItemVariant = DropdownMenuItemVariant::Default,
            disabled: bool = false,
            close_on_click: bool = true,
        }
        texts { label }
        events { on_click(ClickEvent) }
    }
}

fn variant_look(variant: DropdownMenuItemVariant) -> Look {
    match variant {
        DropdownMenuItemVariant::Default => Look::new(),
        DropdownMenuItemVariant::Destructive => menu_item_destructive(),
    }
}

impl RenderOnce for DropdownMenuItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let on_click = self.on_click;
        let look = cn([
            menu_item(),
            variant_look(self.variant),
            inset_look(self.inset),
            self.look,
        ]);
        let item = Item {
            menu,
            attributes: self.attributes,
            role: Role::MenuItem,
            look,
            disabled: self.disabled,
            label: self.label,
            closes: self.close_on_click,
            is_branch: false,
            press: Callback::new(move |event| {
                if let Some(on_click) = &on_click {
                    on_click.call(event);
                }
            }),
        };
        menu_row(item, self.children)
    }
}

fn item_indicator() -> Look {
    Look::new()
        .absolute()
        .right_1p5()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .transition(Moves::OPACITY | Moves::MOVE, MARK_MS, Curve::OutStrong)
        .starting(|look| look.scale(0.75).opacity(0.0))
        .ending(|look| look.scale(0.75).opacity(0.0))
}

/// The mark at the end of a chosen row, which comes and goes.
pub(crate) struct ChosenMark {
    key: Key,
    is_chosen: bool,
}

component!(ChosenMark);

impl ChosenMark {
    #[track_caller]
    pub(crate) fn new(is_chosen: bool) -> Self {
        Self {
            key: Key::here(),
            is_chosen,
        }
    }
}

impl RenderOnce for ChosenMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stage = use_stage(window, cx, self.is_chosen, MARK_MS);
        if !stage.is_mounted {
            return Empty.into_any_element();
        }
        let mark = div().look(item_indicator()).child(SelectedMark::new());
        stage.mark(mark, self.is_chosen).into_any_element()
    }
}

fn toggled(is_checked: bool) -> Toggled {
    if is_checked {
        return Toggled::True;
    }
    Toggled::False
}

fn checkable_look(look: Look) -> Look {
    cn([menu_item(), Look::new().pr_8(), look])
}

control! {
    DropdownMenuCheckboxItem as "dropdown-menu-checkbox-item" {
        props {
            default_checked: bool = false,
            disabled: bool = false,
            close_on_click: bool = false,
        }
        options { checked: bool }
        texts { label }
        events {
            on_checked_change(bool),
            on_click(ClickEvent),
        }
    }
}

impl RenderOnce for DropdownMenuCheckboxItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let default_checked = self.default_checked;
        let own_checked = use_signal(window, cx, || default_checked);
        let is_checked = self.checked.unwrap_or_else(|| own_checked.get());
        let on_checked_change = self.on_checked_change;
        let on_click = self.on_click;
        let item = Item {
            menu,
            attributes: self.attributes,
            role: Role::MenuItemCheckBox,
            look: checkable_look(self.look),
            disabled: self.disabled,
            label: self.label,
            closes: self.close_on_click,
            is_branch: false,
            press: Callback::new(move |event| {
                if let Some(on_click) = &on_click {
                    on_click.call(event);
                }
                let next = !is_checked;
                own_checked.set(next);
                if let Some(on_checked_change) = &on_checked_change {
                    on_checked_change.call(next);
                }
            }),
        };
        menu_row(item, self.children)
            .aria_toggled(toggled(is_checked))
            .child(ChosenMark::new(is_checked))
    }
}

#[derive(Clone, Copy)]
struct RadioChoice {
    given: CopyValue<Option<String>>,
    own: Signal<Option<String>>,
    on_change: CopyValue<Option<Callback<String>>>,
}

impl RadioChoice {
    fn is_chosen(&self, value: &str) -> bool {
        let given = self.given.get();
        let chosen = given.or_else(|| self.own.get());
        chosen.as_deref() == Some(value)
    }

    fn choose(&self, value: String) {
        self.own.set(Some(value.clone()));
        let on_change = self.on_change.get();
        if let Some(on_change) = on_change {
            on_change.call(value);
        }
    }
}

control! {
    DropdownMenuRadioGroup as "dropdown-menu-radio-group" {
        texts { value, default_value }
        events { on_value_change(String) }
    }
}

impl RenderOnce for DropdownMenuRadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let given = self.value.map(String::from);
        let default_value = self.default_value.map(String::from);
        let choice = RadioChoice {
            given: use_hook(window, cx, || CopyValue::new(None)),
            own: use_signal(window, cx, || default_value),
            on_change: use_hook(window, cx, || CopyValue::new(None)),
        };
        choice.given.set(given);
        choice.on_change.set(self.on_value_change);
        let group = group_box(self.attributes, self.look, self.children);
        provide(choice, group)
    }
}

control! {
    DropdownMenuRadioItem as "dropdown-menu-radio-item" {
        props {
            disabled: bool = false,
            close_on_click: bool = false,
        }
        texts { value, label }
    }
}

impl RenderOnce for DropdownMenuRadioItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let choice = use_context::<RadioChoice>(window, cx);
        let value = self.value.map(String::from).unwrap_or_default();
        let is_chosen = choice.is_chosen(&value);
        let item = Item {
            menu,
            attributes: self.attributes,
            role: Role::MenuItemRadio,
            look: checkable_look(self.look),
            disabled: self.disabled,
            label: self.label,
            closes: self.close_on_click,
            is_branch: false,
            press: Callback::new(move |_| choice.choose(value.clone())),
        };
        menu_row(item, self.children)
            .aria_toggled(toggled(is_chosen))
            .child(ChosenMark::new(is_chosen))
    }
}

plain_part!(DropdownMenuSeparator as "dropdown-menu-separator", menu_separator().flex_shrink_0());

plain_part!(DropdownMenuShortcut as "dropdown-menu-shortcut", menu_shortcut());

control! {
    DropdownMenuSub as "dropdown-menu-sub" {
        props { default_open: bool = false }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for DropdownMenuSub {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let parent = use_menu(window, cx);
        let menu = use_menu_root(
            window,
            cx,
            MenuRoot {
                open: self.open,
                default_open: self.default_open,
                on_open_change: self.on_open_change,
                is_modal: false,
                is_disabled: false,
                parent: Some(parent),
            },
        );
        provide(menu.layer, provide(menu, parts(self.children)))
    }
}

fn sub_trigger() -> Look {
    let color = theme().foreground.opacity(0.05);
    Look::new().when_data("popup-open", move |look| look.bg(color))
}

control! {
    DropdownMenuSubTrigger as "dropdown-menu-sub-trigger" {
        props {
            inset: bool = false,
            disabled: bool = false,
        }
        texts { label }
    }
}

impl RenderOnce for DropdownMenuSubTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let parent = menu.parent.get();
        let parent = parent.expect("a sub-menu trigger is drawn inside DropdownMenuSub");
        let anchor = use_anchor(window, cx, menu.layer);
        let is_open = menu.layer.is_open();
        let is_enabled = !self.disabled;
        let look = cn([
            menu_item(),
            sub_trigger(),
            inset_look(self.inset),
            self.look,
        ]);
        let item = Item {
            menu: parent,
            attributes: self.attributes,
            role: Role::MenuItem,
            look,
            disabled: self.disabled,
            label: self.label,
            closes: false,
            is_branch: true,
            press: Callback::new(move |event: ClickEvent| {
                let edge = event.is_keyboard().then_some(Edge::First);
                menu.open(edge, OpenChangeReason::TriggerPress);
            }),
        };
        let chevron = ChevronRightIcon::new().look(Look::new().ml_auto().size_3p5());
        let row = menu_row(item, self.children)
            .data("popup-open", is_open)
            .aria_expanded(is_open)
            .child(chevron)
            .child(anchor_probe(anchor));
        menu.trigger_row.set(parent.rows.last_index());
        if !is_enabled {
            return row;
        }
        follow_pointer(row, menu, parent)
    }
}

/// Opens the sub-menu when the pointer rests on its trigger.
fn follow_pointer(row: Boxed, menu: Menu, parent: Menu) -> Boxed {
    row.on_mouse_move(move |_, _, _| {
        let is_waiting = menu.hover_timer.peek().is_some();
        if menu.layer.is_open() || is_waiting {
            return;
        }
        menu.after(SUB_OPEN_MS, move || {
            menu.hover_timer.set(None);
            let is_left = !menu.is_on_trigger(parent);
            if is_left {
                return;
            }
            menu.open(None, OpenChangeReason::TriggerHover);
        });
    })
}

control! {
    DropdownMenuSubContent as "dropdown-menu-sub-content" {
        props {
            side_offset: f64 = 2.0,
            align_offset: f64 = -4.0,
        }
    }
}

impl RenderOnce for DropdownMenuSubContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let content = Content {
            menu,
            look: cn([Look::new().min_w_40(), self.look]),
            spot: Spot {
                side: Side::Right,
                side_offset: self.side_offset,
                align: Align::Start,
                align_offset: self.align_offset,
                is_modal: false,
                takes_pointer: true,
            },
            attributes: self.attributes,
            children: self.children,
        };
        menu_content(window, cx, content)
    }
}
