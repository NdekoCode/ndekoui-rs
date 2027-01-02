//! What the menus share: the menu and its sub-menus, their rows, their keys, and the parts without a
//! style that go in a `DropdownMenu`.

use std::rc::Rc;

use gpui::{
    ClickEvent, FocusHandle, KeyDownEvent, MouseClickEvent, MouseDownEvent, MouseUpEvent, Role,
    Toggled,
};
pub use ndekoui_core::menu::*;
use ndekoui_core::popup::{InteractionType, OpenChangeReason};

use crate::control;
use crate::control::{Attributes, follow, text_of, use_focus_handle, use_held};
use crate::focus_trap::InitialFocusTarget;
use crate::layer::{
    BareButton, EXIT_MS, Floating, Layer, LayerOptions, OpenChange, Row, Rows, Spot, anchor_probe,
    bare_button, float_beside, floating, is_kept_by, mark_trigger, typeahead_entries, use_anchor,
    use_focus_out, use_layer, use_popup_focus, use_rows, use_stage,
};
use crate::prelude::*;
use crate::state::runtime;
use crate::time::{now_ms, wait_ms};
use crate::typeahead::{TypeaheadOptions, use_typeahead};

const MENU_RESET_MS: u32 = 500;

const SUB_OPEN_MS: u64 = 100;

/// How long an open sub-menu waits for a pointer that crosses other items on its way to it.
const SUB_CLOSE_MS: u64 = 200;

/// A press that opens the menu does not choose the item that comes under the pointer.
const PRESS_GRACE_MS: f64 = 200.0;

fn without_reason(on_open_change: Option<Callback<bool>>) -> Option<OpenChange> {
    let on_open_change = on_open_change?;
    let handler = Callback::new(move |(is_open, _): (bool, OpenChangeReason)| {
        on_open_change.call(is_open);
    });
    Some(handler)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Edge {
    First,
    Last,
}

/// One menu: the root one, or a sub-menu, which knows the menu it is opened from.
#[derive(Clone, Copy)]
pub struct Menu {
    pub layer: Layer,
    pub rows: Rows,
    root: Layer,
    pub parent: CopyValue<Option<Menu>>,
    pub is_modal: bool,
    pub is_disabled: bool,
    /// Goes to the next menu of a bar, or to the one before.
    pub step_aside: CopyValue<Option<Callback<isize>>>,
    focus: CopyValue<Option<FocusHandle>>,
    opens_on: CopyValue<Option<Edge>>,
    opened_at: CopyValue<f64>,
    pub hover_timer: CopyValue<Option<Task>>,
    /// The row of the parent menu that opens this one.
    pub trigger_row: CopyValue<Option<usize>>,
    /// The row whose sub-menu is open, or was the last one to be.
    open_row: CopyValue<Option<usize>>,
}

impl Menu {
    pub fn open(&self, edge: Option<Edge>, reason: OpenChangeReason) {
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

    pub fn close(&self, reason: OpenChangeReason) {
        self.stop_timer();
        self.layer.close_inner(reason);
        self.layer.change(false, reason);
    }

    pub fn close_all(&self, reason: OpenChangeReason) {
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

    pub fn after(&self, delay_ms: u64, work: impl FnOnce() + 'static) {
        self.stop_timer();
        let timer = spawn(async move {
            wait_ms(delay_ms).await;
            work();
        });
        self.hover_timer.set(Some(timer));
    }

    pub fn is_on_trigger(&self, parent: Menu) -> bool {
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
pub fn use_menu(window: &mut Window, cx: &mut App) -> Menu {
    use_context(window, cx)
}

pub struct MenuRoot {
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<Callback<bool>>,
    pub is_modal: bool,
    pub is_disabled: bool,
    pub parent: Option<Menu>,
}

#[track_caller]
pub fn use_menu_root(window: &mut Window, cx: &mut App, options: MenuRoot) -> Menu {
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

/// Makes a button open the menu: a press with the pointer, Enter, Space or an arrow.
pub fn opens_menu(button: Boxed, menu: Menu, is_disabled: bool) -> Boxed {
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

pub struct Content {
    pub menu: Menu,
    pub look: Look,
    pub spot: Spot,
    pub attributes: Attributes,
    pub children: Vec<AnyElement>,
}

#[track_caller]
pub fn menu_content(window: &mut Window, cx: &mut App, content: Content) -> Floating {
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
    let look = cn([layer.origin(), content.look]);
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

/// What a row of a menu is made of.
pub struct Item {
    pub menu: Menu,
    pub attributes: Attributes,
    pub role: Role,
    pub look: Look,
    pub disabled: bool,
    pub label: Option<SharedString>,
    pub closes: bool,
    pub is_branch: bool,
    pub press: Callback<ClickEvent>,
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
pub fn menu_row(item: Item, mut children: Vec<AnyElement>) -> Boxed {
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

pub fn toggled(is_checked: bool) -> Toggled {
    if is_checked {
        return Toggled::True;
    }
    Toggled::False
}

/// Opens the sub-menu when the pointer rests on its trigger.
pub fn follow_pointer(row: Boxed, menu: Menu, parent: Menu) -> Boxed {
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
    MenuTrigger as "menu-trigger" {
        props { disabled: bool = false }
        events {
            on_click(ClickEvent),
            on_pointer_down(MouseDownEvent),
        }
    }
}

impl RenderOnce for MenuTrigger {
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
            .when_some(self.on_pointer_down, |button, on_pointer_down| {
                button.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    control::handle(window, cx, || on_pointer_down.call(event.clone()));
                })
            })
            .children(self.children)
            .child(anchor_probe(anchor))
    }
}

/// A row is pressed without the app at hand, so the address opens right after.
fn follow_later(href: Option<SharedString>) {
    let opening = async move {
        runtime::app().update(|cx| follow(href.as_deref(), cx));
    };
    runtime::executor().spawn(opening).detach();
}

control! {
    MenuLinkItem as "menu-link-item" {
        props { close_on_click: bool = false }
        texts { href, label }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for MenuLinkItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let on_click = self.on_click;
        let href = self.href;
        let item = Item {
            menu,
            attributes: self.attributes,
            role: Role::MenuItem,
            look: self.look,
            disabled: false,
            label: self.label,
            closes: self.close_on_click,
            is_branch: false,
            press: Callback::new(move |event| {
                let asked = control::asked_by(|| {
                    if let Some(on_click) = &on_click {
                        on_click.call(event);
                    }
                });
                if !asked.prevents_default {
                    follow_later(href.clone());
                }
            }),
        };
        menu_row(item, self.children)
    }
}

control! {
    MenuCheckboxItem as "menu-checkbox-item" {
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

impl RenderOnce for MenuCheckboxItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let default_checked = self.default_checked;
        let checked = use_held(
            window,
            cx,
            self.checked,
            || default_checked,
            self.on_checked_change,
        );
        let is_checked = checked.get();
        let on_click = self.on_click;
        let item = Item {
            menu,
            attributes: self.attributes,
            role: Role::MenuItemCheckBox,
            look: self.look,
            disabled: self.disabled,
            label: self.label,
            closes: self.close_on_click,
            is_branch: false,
            press: Callback::new(move |event| {
                if let Some(on_click) = &on_click {
                    on_click.call(event);
                }
                checked.change(!checked.peek());
            }),
        };
        menu_row(item, self.children)
            .aria_toggled(toggled(is_checked))
            .data("checked", is_checked)
            .data("unchecked", !is_checked)
    }
}
