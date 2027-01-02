//! The elements of a page that do more than hold a look: they hear events, take the focus or read
//! a text. A plain `div`, `span` or `p` stays a `div()`.

use std::ops::Range;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, ClipboardItem, Display, Entity, ExternalPaths,
    FocusHandle, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseClickEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Role, ScrollEvent as WheelEvent,
    SharedString, Size, TextAlign, Window, canvas, div, point, px,
};
use gpui_base::input::{InputBaseState, InputMode, Paste, TextareaMode};

use crate::callback::Callback;
use crate::control;
use crate::control::{
    FocusEvents, Form, Pressable, handle, use_focus_events, use_focus_handle, use_label_scope,
};
use crate::look::{Boxed, Look, Looked, cn};
use crate::motion::{ScrollContainer, use_scroll_container};
use crate::page::{
    FieldAct, measure, name_field, name_focus, name_place, name_scroll, name_text, note_input,
    note_scroller,
};
use crate::state::{CopyValue, provide, runtime, try_use_context, use_hook};
use crate::table::{
    RowScope, TableLayout, TableScope, table_cell as cell_in_column, use_table, use_table_row,
};
use crate::text_field::{FormEvent, TextKind, TextMode, TextSettings, paint_text, use_text_field};
use crate::theme::theme;

/// The mark of a table whose columns ignore their content.
const FIXED: &str = "table-fixed";

/// The name `descendants` finds a cell by.
const CELL: &str = "td";

/// The keys by the names a page gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebKey {
    Character(String),
    Alt,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    Backspace,
    Control,
    Delete,
    End,
    Enter,
    Escape,
    Home,
    Meta,
    PageDown,
    PageUp,
    Shift,
    Tab,
    Unidentified,
}

impl std::fmt::Display for WebKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Character(character) => formatter.write_str(character),
            other => write!(formatter, "{other:?}"),
        }
    }
}

pub fn key_of(event: &KeyDownEvent) -> WebKey {
    key_of_stroke(&event.keystroke)
}

pub fn key_of_stroke(keystroke: &Keystroke) -> WebKey {
    match keystroke.key.as_str() {
        "alt" => WebKey::Alt,
        "backspace" => WebKey::Backspace,
        "control" => WebKey::Control,
        "delete" => WebKey::Delete,
        "down" => WebKey::ArrowDown,
        "end" => WebKey::End,
        "enter" => WebKey::Enter,
        "escape" => WebKey::Escape,
        "home" => WebKey::Home,
        "left" => WebKey::ArrowLeft,
        "pagedown" => WebKey::PageDown,
        "pageup" => WebKey::PageUp,
        "platform" => WebKey::Meta,
        "right" => WebKey::ArrowRight,
        "shift" => WebKey::Shift,
        "space" => WebKey::Character(" ".to_string()),
        "tab" => WebKey::Tab,
        "up" => WebKey::ArrowUp,
        key => {
            let typed = keystroke.key_char.as_deref();
            WebKey::Character(typed.unwrap_or(key).to_string())
        }
    }
}

/// GPUI keeps the keys of a text being composed for the field.
pub fn is_composing(_: &KeyDownEvent) -> bool {
    false
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
}

impl From<Point<Pixels>> for Spot {
    fn from(point: Point<Pixels>) -> Self {
        Self {
            x: f64::from(f32::from(point.x)),
            y: f64::from(f32::from(point.y)),
        }
    }
}

/// The pointer over an element.
#[derive(Clone, Debug)]
pub struct PointerEvent {
    position: Point<Pixels>,
    origin: Point<Pixels>,
    button: Option<MouseButton>,
    modifiers: Modifiers,
}

/// A key let go, as the event of a key.
pub fn let_go(event: &KeyUpEvent) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: event.keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    }
}

impl PointerEvent {
    /// Where the element is stays unknown: only the place in the window is right.
    pub fn pressed(event: &MouseDownEvent) -> Self {
        let button = Some(event.button);
        pointer_event(event.position, button, event.modifiers, Bounds::default())
    }

    pub fn released(event: &MouseUpEvent) -> Self {
        let button = Some(event.button);
        pointer_event(event.position, button, event.modifiers, Bounds::default())
    }

    /// From the corner of the window.
    pub fn client_coordinates(&self) -> Spot {
        self.position.into()
    }

    /// From the corner of the element.
    pub fn element_coordinates(&self) -> Spot {
        (self.position - self.origin).into()
    }

    pub fn trigger_button(&self) -> Option<MouseButton> {
        self.button
    }

    pub fn held_buttons(&self) -> Option<MouseButton> {
        self.button
    }

    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    pub fn pointer_id(&self) -> i32 {
        1
    }

    pub fn pointer_type(&self) -> String {
        "mouse".to_string()
    }
}

/// Where a press happened, from the corner of the window.
pub fn place_of(event: &ClickEvent) -> Spot {
    event.position().into()
}

/// The event of a mouse button, as one of a click.
pub fn mouse_event(
    position: Point<Pixels>,
    button: MouseButton,
    modifiers: Modifiers,
) -> ClickEvent {
    let down = MouseDownEvent {
        button,
        position,
        modifiers,
        click_count: 1,
        ..Default::default()
    };
    let up = MouseUpEvent {
        button,
        position,
        modifiers,
        click_count: 1,
    };
    ClickEvent::Mouse(MouseClickEvent { down, up })
}

/// How far a box is scrolled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollEvent {
    top: f64,
    left: f64,
    room: Spot,
    frame: Spot,
}

impl ScrollEvent {
    fn of(container: ScrollContainer) -> Self {
        let handle = container.handle();
        let frame = handle.bounds().size;
        Self {
            top: container.scroll_top(),
            left: container.scroll_left(),
            room: handle.max_offset().into(),
            frame: Spot {
                x: f64::from(frame.width),
                y: f64::from(frame.height),
            },
        }
    }

    pub fn scroll_top(&self) -> f64 {
        self.top
    }

    pub fn scroll_left(&self) -> f64 {
        self.left
    }

    pub fn scroll_height(&self) -> i32 {
        (self.room.y + self.frame.y).round() as i32
    }

    pub fn scroll_width(&self) -> i32 {
        (self.room.x + self.frame.x).round() as i32
    }

    pub fn client_height(&self) -> i32 {
        self.frame.y.round() as i32
    }

    pub fn client_width(&self) -> i32 {
        self.frame.x.round() as i32
    }
}

/// The box of an element has another size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizeEvent {
    size: Size<Pixels>,
}

/// A size with the names the web gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extent {
    pub width: f64,
    pub height: f64,
}

impl ResizeEvent {
    /// A `Result` as on the web, where the browser may not know.
    pub fn get_content_box_size(&self) -> Result<Extent, std::convert::Infallible> {
        Ok(Extent {
            width: f64::from(self.size.width),
            height: f64::from(self.size.height),
        })
    }

    pub fn get_border_box_size(&self) -> Result<Extent, std::convert::Infallible> {
        self.get_content_box_size()
    }
}

/// Files let go over an element.
#[derive(Clone, Debug)]
pub struct DropEvent {
    pub paths: Vec<std::path::PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagKind {
    Anchor,
    Box,
    Button,
    Caption,
    Cell,
    Label,
    Part,
    Row,
    Table,
}

impl TagKind {
    fn is_pressed(self) -> bool {
        matches!(self, Self::Anchor | Self::Button)
    }

    fn role(self) -> Option<Role> {
        let role = match self {
            Self::Anchor => Role::Link,
            Self::Button => Role::Button,
            Self::Caption => Role::Caption,
            Self::Cell => Role::Cell,
            Self::Part => Role::RowGroup,
            Self::Row => Role::Row,
            Self::Table => Role::Table,
            Self::Box | Self::Label => return None,
        };
        Some(role)
    }

    /// How a browser lays it out before any class. `asked` is the look given to it.
    fn look(self, asked: &Look) -> Look {
        match self {
            Self::Button => button_look(asked),
            Self::Anchor | Self::Label => Look::new().cursor_pointer(),
            Self::Row => Look::new().flex().w_full(),
            Self::Table => Look::new().flex().flex_col(),
            Self::Cell => cell_look(asked),
            Self::Box | Self::Caption | Self::Part => Look::new(),
        }
    }
}

/// The content of a cell stands in the middle of its height, on the side of its text.
fn cell_look(asked: &Look) -> Look {
    let look = Look::new().flex().flex_col().justify_center();
    match asked.style.text.text_align {
        Some(TextAlign::Right) => look.items_end(),
        Some(TextAlign::Center) => look.items_center(),
        _ => look,
    }
}

/// A button centres its content, unless its look lays the content out.
fn button_look(asked: &Look) -> Look {
    let look = Look::new().hugs().text_center().cursor_pointer();
    let is_laid_out = asked.style.display.is_some();
    // A text only ends with "…" in a plain block.
    let text = &asked.style.text;
    let is_cut = text.text_overflow.is_some() || text.line_clamp.is_some();
    if is_laid_out || is_cut {
        return look;
    }
    let look = look.flex().items_center().words();
    match asked.style.text.text_align {
        Some(TextAlign::Left) => look.justify_start(),
        Some(TextAlign::Right) => look.justify_end(),
        _ => look.justify_center(),
    }
}

control! {
    Tag as "tag" {
        props {
            kind: TagKind = TagKind::Box,
            disabled: bool = false,
            inert: bool = false,
            captures_pointer: bool = false,
        }
        options { scroller: ScrollContainer }
        texts { href, r#for, r#type }
        events {
            on_click(ClickEvent),
            on_double_click(ClickEvent),
            on_mouse_down(ClickEvent),
            on_mouse_move(ClickEvent),
            on_mouse_up(ClickEvent),
            on_mouse_enter(ClickEvent),
            on_mouse_leave(ClickEvent),
            on_context_menu(ClickEvent),
            on_pointer_down(PointerEvent),
            on_pointer_move(PointerEvent),
            on_pointer_up(PointerEvent),
            on_pointer_enter(PointerEvent),
            on_pointer_leave(PointerEvent),
            on_pointer_cancel(PointerEvent),
            on_key_down(KeyDownEvent),
            on_key_up(KeyDownEvent),
            on_focus(()),
            on_blur(()),
            on_focus_in(()),
            on_focus_out(()),
            on_wheel(WheelEvent),
            on_scroll(ScrollEvent),
            on_resize(ResizeEvent),
            on_paste(ClipboardItem),
            on_drop(DropEvent),
            on_mounted(FocusHandle),
        }
        numbers { colspan, rowspan }
    }
}

macro_rules! tags {
    ($($name:ident as $kind:ident;)*) => {
        $(
            #[track_caller]
            pub fn $name() -> Tag {
                Tag::new().kind(TagKind::$kind)
            }
        )*
    };
}

tags! {
    anchor as Anchor;
    button as Button;
    caption as Caption;
    label as Label;
    table as Table;
    table_cell as Cell;
    table_part as Part;
    table_row as Row;
    tag as Box;
}

/// A box whose children follow one another as words do.
pub fn inline() -> Boxed {
    div().look(Look::new().flex().flex_wrap().items_baseline().words())
}

/// A block whose children are the words of one text, each with its look: `<p><span/><span/></p>`.
pub fn sentence() -> Boxed {
    div().look(Look::new()).child("")
}

/// The words of a long inline text as boxes, for a `sentence` where it has a background that
/// glides: its lines break where the others do.
pub fn words(text: &str, look: Look) -> Vec<AnyElement> {
    let words: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    let last = words.len().saturating_sub(1);
    let boxes = words.into_iter().enumerate().map(|(index, word)| {
        let word = SharedString::from(word.to_string());
        let mut word_look = look.clone().hugs_letters();
        // The room and the round corners at both ends of the text are not between its words.
        if index > 0 {
            word_look = word_look.pl_0().rounded_l_none();
        }
        if index < last {
            word_look = word_look.pr_0().rounded_r_none();
        }
        div().look(word_look).child(word).into_any_element()
    });
    boxes.collect()
}

fn pointer_event(
    position: Point<Pixels>,
    button: Option<MouseButton>,
    modifiers: Modifiers,
    bounds: Bounds<Pixels>,
) -> PointerEvent {
    PointerEvent {
        position,
        origin: bounds.origin,
        button,
        modifiers,
    }
}

/// What `setPointerCapture` does on the web: a pointer pressed on the element is heard until it
/// is let go, wherever it goes.
struct CapturedPointer {
    place: CopyValue<Bounds<Pixels>>,
    is_captured: CopyValue<bool>,
    on_move: Option<Callback<PointerEvent>>,
    on_release: Option<Callback<PointerEvent>>,
}

impl CapturedPointer {
    fn listen(self, window: &mut Window) {
        let place = self.place;
        let is_captured = self.is_captured;
        let on_move = self.on_move;
        let on_release = self.on_release;
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            let is_heard = phase.capture() && is_captured.get();
            if !is_heard {
                return;
            }
            let Some(on_move) = &on_move else {
                return;
            };
            let button = event.pressed_button;
            let event = pointer_event(event.position, button, event.modifiers, *place.peek());
            handle(window, cx, || on_move.call(event));
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            let is_main_button = event.button == MouseButton::Left;
            let is_heard = phase.capture() && is_main_button && is_captured.get();
            if !is_heard {
                return;
            }
            is_captured.set(false);
            let Some(on_release) = &on_release else {
                return;
            };
            let button = Some(event.button);
            let event = pointer_event(event.position, button, event.modifiers, *place.peek());
            handle(window, cx, || on_release.call(event));
        });
    }
}

impl RenderOnce for Tag {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = cn([self.kind.look(&self.look), std::mem::take(&mut self.look)]);
        // A table written as a grid has no columns of its own.
        let is_grid = look.style.display == Some(Display::Grid);
        match self.kind {
            _ if is_grid => self.drawn(look, window, cx),
            TagKind::Table => self.table(look, window, cx),
            TagKind::Row => {
                let row = use_table_row(window, cx);
                provide(row, self.drawn(look, window, cx)).into_any_element()
            }
            TagKind::Cell => self.cell(look, window, cx),
            _ => self.drawn(look, window, cx),
        }
    }
}

impl Tag {
    fn table(self, look: Look, window: &mut Window, cx: &mut App) -> AnyElement {
        let mut layout = TableLayout::Auto;
        if self.attributes.is_marked(FIXED) {
            layout = TableLayout::Fixed;
        }
        let scope = use_table(window, cx, layout);
        let least = Look::new().min_w(scope.least_width());
        let table = self.child(scope.watcher());
        let table = table.drawn(cn([least, look]), window, cx);
        provide(scope, table).into_any_element()
    }

    fn cell(self, look: Look, window: &mut Window, cx: &mut App) -> AnyElement {
        let table = try_use_context::<TableScope>(window, cx);
        let row = try_use_context::<RowScope>(window, cx);
        let (Some(table), Some(row)) = (table, row) else {
            let share = Look::new().flex_1().min_w_0();
            return self.drawn(cn([share, look]), window, cx);
        };
        let span = self.colspan.unwrap_or(1.0) as usize;
        let cell = cell_in_column(table, row, span, look, |look| self.drawn(look, window, cx));
        cell.into_any_element()
    }

    fn drawn(mut self, look: Look, window: &mut Window, cx: &mut App) -> AnyElement {
        let focus = use_focus_handle(window, cx);
        let place = use_hook(window, cx, || CopyValue::new(Bounds::default()));
        let scrolled = use_hook(window, cx, || CopyValue::new(ScrollEvent::default()));
        let is_captured = use_hook(window, cx, || CopyValue::new(false));
        // On the web, a key whose usual act was prevented does not click when it goes up.
        let is_key_refused = use_hook(window, cx, || CopyValue::new(false));
        let scope = use_label_scope(window, cx);
        let form = try_use_context::<Form>(window, cx);
        let kind = self.kind;
        if let Some(role) = kind.role() {
            self.attributes.set_default_role(role);
        }
        let hears_focus = self.on_focus.is_some() || self.on_blur.is_some();
        let hears_inside = self.on_focus_in.is_some() || self.on_focus_out.is_some();
        let has_handle = hears_focus || hears_inside || self.on_mounted.is_some();
        let has_index = self.attributes.has_tab_index();
        let is_focusable = kind.is_pressed() || has_index || has_handle;
        let is_enabled = !self.disabled && !self.inert;
        let is_in_order = is_enabled && (kind.is_pressed() || has_index);
        let focus = self.attributes.focus_of(window, cx, &focus, is_in_order);
        note_input(window, cx);
        let names = self.attributes.names();
        if is_focusable {
            for name in &names {
                name_focus(name.clone(), &focus);
            }
        }
        let scrolls = look.scrolls() || self.on_scroll.is_some();
        let own_container = use_scroll_container(window, cx);
        let container = self.scroller.unwrap_or(own_container);
        if scrolls {
            for name in &names {
                name_scroll(name.clone(), container);
            }
            note_scroller(&focus, container);
        }
        if has_handle {
            let events = FocusEvents {
                on_focus: self.on_focus.or(self.on_focus_in),
                on_blur: self.on_blur.or(self.on_focus_out),
                on_mounted: self.on_mounted,
            };
            use_focus_events(window, cx, &focus, events);
        }
        let mut element = self
            .attributes
            .draw(look)
            .data("disabled", self.disabled)
            .data("inert", self.inert)
            .data(CELL, kind == TagKind::Cell);
        if !is_enabled {
            return element.children(self.children).into_any_element();
        }
        let is_submit = kind == TagKind::Button && self.r#type.as_deref() == Some("submit");
        let on_click = self.on_click;
        let href = self.href.filter(|href| opens_outside(href));
        let presses = on_click.is_some() || is_submit || href.is_some();
        if kind.is_pressed() {
            let pressable = Pressable {
                focus: focus.clone(),
                is_disabled: false,
                is_focusable_when_disabled: false,
            };
            element = pressable.press(element, window, move |event, window, cx| {
                if event.is_keyboard() && is_key_refused.get() {
                    return;
                }
                let asked = handle(window, cx, || {
                    if let Some(on_click) = &on_click {
                        on_click.call(event.clone());
                    }
                });
                if asked.prevents_default {
                    return;
                }
                if let (true, Some(form)) = (is_submit, &form) {
                    form.submit();
                }
                if let Some(href) = &href {
                    cx.open_url(href);
                }
            });
        } else {
            element = element
                .when(is_focusable, |element| element.track_focus(&focus))
                .when(presses, |element| {
                    element.on_click(move |event, window, cx| {
                        if event.is_keyboard() && is_key_refused.get() {
                            return;
                        }
                        handle(window, cx, || {
                            if let Some(on_click) = &on_click {
                                on_click.call(event.clone());
                            }
                        });
                    })
                });
        }
        if kind == TagKind::Label {
            element = element.on_mouse_up(MouseButton::Left, move |_, window, cx| {
                scope.press(window, cx);
            });
        }
        let watches_pointer = self.on_pointer_down.is_some()
            || self.on_pointer_move.is_some()
            || self.on_pointer_up.is_some();
        let captures = self.captures_pointer;
        let captured = CapturedPointer {
            place,
            is_captured,
            on_move: self.on_pointer_move.clone(),
            on_release: self.on_pointer_up.clone(),
        };
        let element = element
            .when_some(self.on_double_click, |element, heard| {
                element.on_click(move |event, window, cx| {
                    if event.click_count() == 2 {
                        handle(window, cx, || heard.call(event.clone()));
                    }
                })
            })
            .when_some(self.on_mouse_down, |element, heard| {
                element.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    let event = mouse_event(event.position, event.button, event.modifiers);
                    handle(window, cx, || heard.call(event));
                })
            })
            .when_some(self.on_mouse_up, |element, heard| {
                element.on_mouse_up(MouseButton::Left, move |event, window, cx| {
                    let event = mouse_event(event.position, event.button, event.modifiers);
                    handle(window, cx, || heard.call(event));
                })
            })
            .when_some(self.on_mouse_move, |element, heard| {
                element.on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                    let button = event.pressed_button.unwrap_or(MouseButton::Left);
                    let event = mouse_event(event.position, button, event.modifiers);
                    handle(window, cx, || heard.call(event));
                })
            })
            .when_some(self.on_context_menu, |element, heard| {
                element.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    let event = mouse_event(event.position, event.button, event.modifiers);
                    handle(window, cx, || heard.call(event));
                })
            })
            .when_some(self.on_key_down, |element, heard| {
                element.on_key_down(move |event, window, cx| {
                    let asked = handle(window, cx, || heard.call(event.clone()));
                    is_key_refused.set(asked.prevents_default);
                })
            })
            .when_some(self.on_key_up, |element, heard| {
                element.on_key_up(move |event, window, cx| {
                    handle(window, cx, || heard.call(let_go(event)));
                })
            })
            .when_some(self.on_wheel, |element, heard| {
                element.on_scroll(move |event, window, cx| {
                    handle(window, cx, || heard.call(event.clone()));
                })
            })
            .when_some(self.on_drop, |element, heard| {
                element.on_drop::<ExternalPaths>(move |dropped, window, cx| {
                    let paths = dropped.paths().to_vec();
                    handle(window, cx, || heard.call(DropEvent { paths }));
                })
            })
            .when(captures, |element| {
                // Before the children, which can keep the press for themselves.
                element.capture_any_mouse_down(move |event, _, _| {
                    let is_main_button = event.button == MouseButton::Left;
                    if is_main_button {
                        is_captured.set(true);
                    }
                })
            })
            .when_some(self.on_pointer_down, |element, heard| {
                element.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    let button = Some(event.button);
                    let event =
                        pointer_event(event.position, button, event.modifiers, *place.peek());
                    handle(window, cx, || heard.call(event));
                })
            })
            .when_some(self.on_pointer_up, |element, heard| {
                element.on_mouse_up(MouseButton::Left, move |event, window, cx| {
                    if captures {
                        return;
                    }
                    let button = Some(event.button);
                    let event =
                        pointer_event(event.position, button, event.modifiers, *place.peek());
                    handle(window, cx, || heard.call(event));
                })
            })
            .when_some(self.on_pointer_move, |element, heard| {
                element.on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                    if is_captured.get() {
                        return;
                    }
                    let button = event.pressed_button;
                    let event =
                        pointer_event(event.position, button, event.modifiers, *place.peek());
                    handle(window, cx, || heard.call(event));
                })
            });
        let pointer = [self.on_pointer_enter, self.on_pointer_leave];
        let mouse = [self.on_mouse_enter, self.on_mouse_leave];
        let hears_hover = pointer.iter().any(Option::is_some) || mouse.iter().any(Option::is_some);
        let element = element.when(hears_hover, |element| {
            element.on_hover(move |is_over, window, cx| {
                let side = usize::from(!*is_over);
                let position = window.mouse_position();
                let modifiers = window.modifiers();
                handle(window, cx, || {
                    if let Some(heard) = &pointer[side] {
                        heard.call(pointer_event(position, None, modifiers, *place.peek()));
                    }
                    if let Some(heard) = &mouse[side] {
                        heard.call(mouse_event(position, MouseButton::Left, modifiers));
                    }
                });
            })
        });
        let has_names = !names.is_empty();
        let on_resize = self.on_resize;
        let on_scroll = self.on_scroll;
        let watches_place = watches_pointer
            || hears_hover
            || has_handle
            || on_resize.is_some()
            || on_scroll.is_some();
        let watched = focus.clone();
        let watcher = canvas(
            move |bounds, _, _| {
                let before = place.get();
                place.set(bounds);
                let room = container.handle().max_offset();
                let content = Bounds {
                    origin: bounds.origin,
                    size: Size {
                        width: bounds.size.width + room.x,
                        height: bounds.size.height + room.y,
                    },
                };
                measure(&watched, bounds, content);
                if let (Some(heard), true) = (&on_resize, before.size != bounds.size) {
                    heard.call(ResizeEvent { size: bounds.size });
                }
                let event = ScrollEvent::of(container);
                let before = scrolled.get();
                scrolled.set(event);
                let has_moved = before.top != event.top || before.left != event.left;
                if let (Some(heard), true) = (&on_scroll, has_moved) {
                    heard.call(event);
                }
            },
            move |_, _, window, _| {
                if captures {
                    captured.listen(window);
                }
            },
        );
        let element = element
            .when(scrolls, |element| element.track_scroll(&container.handle()))
            .children(self.children)
            .when(has_names, |element| {
                element.children(names.into_iter().map(name_place))
            })
            .when(watches_place, |element| {
                element.child(watcher.absolute().inset_0())
            });
        if kind == TagKind::Label {
            return provide(scope, element).into_any_element();
        }
        element.into_any_element()
    }
}

/// The place in bytes of a character.
fn byte_at(text: &str, position: usize) -> usize {
    let mut places = text.char_indices().map(|(at, _)| at);
    places.nth(position).unwrap_or(text.len())
}

/// What the page asks of a field: select, place the caret, tell what is selected.
pub(crate) fn field_act<M: TextMode>(
    state: &Entity<InputBaseState<M>>,
) -> impl Fn(FieldAct) + 'static {
    let state = state.clone();
    move |act| {
        let mut app = runtime::app();
        state.update(&mut app, |state, cx| {
            let text = state.value().to_string();
            match act {
                FieldAct::SelectAll => state.set_selected_range(0..text.len(), cx),
                FieldAct::CaretAtEnd => state.set_selected_range(text.len()..text.len(), cx),
                FieldAct::Select(range) => {
                    let start = byte_at(&text, range.start);
                    let end = byte_at(&text, range.end);
                    state.set_selected_range(start..end, cx);
                }
                FieldAct::Read(tell) => {
                    let range = state.selected_range();
                    let start = text[..range.start].chars().count();
                    let end = text[..range.end].chars().count();
                    tell(start, end);
                }
            }
        });
    }
}

/// Where a part of the text is, one box per line it runs over.
fn text_boxes_of<M: TextMode>(
    state: &Entity<InputBaseState<M>>,
) -> impl Fn(Range<usize>, &App) -> Vec<Bounds<Pixels>> + 'static {
    let state = state.clone();
    move |range, cx| {
        let state = state.read(cx);
        let text = state.value();
        let mut lines: Vec<Bounds<Pixels>> = Vec::new();
        let Some(start) = state.range_to_bounds(&(0..0)) else {
            return lines;
        };
        for (at, letter) in text.char_indices() {
            if !range.contains(&at) {
                continue;
            }
            let next = at + letter.len_utf8();
            let before = state.range_to_bounds(&(at..at));
            let after = state.range_to_bounds(&(next..next));
            let (Some(before), Some(after)) = (before, after) else {
                continue;
            };
            let is_same_line = before.top() == after.top();
            let left = if is_same_line {
                before.left()
            } else {
                start.left()
            };
            let letter = Bounds::from_corners(point(left, after.top()), after.bottom_right());
            match lines.last_mut() {
                Some(line) if line.top() == letter.top() => *line = line.union(&letter),
                _ => lines.push(letter),
            }
        }
        lines.retain(|line| line.size.width > px(0.0));
        lines
    }
}

/// A line of text never grows.
fn keep_one_line(
    _: &mut Window,
    _: &mut App,
    _: &Entity<InputBaseState<InputMode>>,
    _: f64,
    _: f64,
) {
}

/// As tall as its text, from `least` rows to `tallest` pixels.
#[track_caller]
fn grow(
    window: &mut Window,
    cx: &mut App,
    state: &Entity<InputBaseState<TextareaMode>>,
    least: f64,
    tallest: f64,
) {
    let row = f64::from(window.line_height());
    let most = (tallest / row).floor().max(least);
    let limits = (least as usize, most as usize);
    let kept = use_hook(window, cx, || CopyValue::new(None::<(usize, usize)>));
    let is_same = kept.get() == Some(limits);
    if is_same {
        return;
    }
    kept.set(Some(limits));
    state.update(cx, |state, cx| state.set_auto_grow(limits.0, limits.1, cx));
}

/// What a field tells beside its text.
struct FieldPresses {
    on_key_up: Option<Callback<KeyDownEvent>>,
    on_click: Option<Callback<ClickEvent>>,
    on_pointer_down: Option<Callback<PointerEvent>>,
    on_paste: Option<Callback<()>>,
    on_select: Option<Callback<()>>,
}

impl FieldPresses {
    fn hear(self, element: Boxed) -> Boxed {
        let on_select_by_key = self.on_select.clone();
        element
            .when_some(self.on_key_up, |element, on_key_up| {
                element.on_key_up(move |event, window, cx| {
                    handle(window, cx, || on_key_up.call(let_go(event)));
                })
            })
            .when_some(on_select_by_key, |element, on_select| {
                element.on_key_up(move |_, window, cx| {
                    handle(window, cx, || on_select.call(()));
                })
            })
            .when_some(self.on_select, |element, on_select| {
                element.on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    handle(window, cx, || on_select.call(()));
                })
            })
            .when_some(self.on_click, |element, on_click| {
                element.on_click(move |event, window, cx| {
                    handle(window, cx, || on_click.call(event.clone()));
                })
            })
            .when_some(self.on_pointer_down, |element, on_pointer_down| {
                element.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    handle(window, cx, || {
                        on_pointer_down.call(PointerEvent::pressed(event))
                    });
                })
            })
            .when_some(self.on_paste, |element, on_paste| {
                // The field takes the shortcut as an action, before any key listener.
                element.capture_action::<Paste>(move |_, window, cx| {
                    handle(window, cx, || on_paste.call(()));
                })
            })
    }
}

const MANY_LINES: &str = "raw-textarea";

fn placeholder_look(look: &Look) -> Look {
    let ink = look
        .placeholder_look()
        .and_then(|look| look.clone().text_style().color);
    Look::new().text_color(ink.unwrap_or(theme().muted_foreground))
}

/// The editor cuts a long placeholder: this one goes on with the next line.
fn over_look(look: &Look) -> Look {
    let mut over = placeholder_look(look).absolute().inset_0();
    over.style().padding = look.clone().style().padding.clone();
    over
}

macro_rules! fields {
    ($($name:ident as $slot:literal from $open:ident with $mode:ty, $grow:ident;)*) => {
        $(
            control! {
                $name as $slot {
                    props {
                        disabled: bool = false,
                        readonly: bool = false,
                        required: bool = false,
                        autofocus: bool = false,
                    }
                    texts { value, initial_value, placeholder, name, r#type, accept, min, max, step }
                    events {
                        on_input(FormEvent),
                        on_change(FormEvent),
                        on_focus(()),
                        on_blur(()),
                        on_key_down(KeyDownEvent),
                        on_key_up(KeyDownEvent),
                        on_click(ClickEvent),
                        on_pointer_down(PointerEvent),
                        on_paste(()),
                        on_select(()),
                        on_mounted(FocusHandle),
                    }
                    numbers { maxlength, minlength, rows, cols, grows_to }
                }
            }

            #[track_caller]
            pub fn $open() -> $name {
                $name::new()
            }

            impl RenderOnce for $name {
                fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                    let kind = self.r#type.as_deref().map(TextKind::named);
                    let placeholder = self.placeholder.unwrap_or_default();
                    let has_lines = $slot == MANY_LINES;
                    let settings = TextSettings {
                        value: self.value,
                        default_value: self.initial_value,
                        placeholder: placeholder.clone(),
                        wraps_placeholder: has_lines,
                        label: self.attributes.label(),
                        name: self.attributes.name(),
                        role: self.attributes.chosen_role(),
                        kind: kind.unwrap_or_default(),
                        is_disabled: self.disabled,
                        is_readonly: self.readonly,
                        is_required: self.required,
                        max_length: self.maxlength.map(|most| most as usize),
                        on_input: self.on_input,
                        on_change: self.on_change,
                        on_focus: self.on_focus,
                        on_blur: self.on_blur,
                        on_key_down: self.on_key_down,
                        on_mounted: self.on_mounted,
                        ..TextSettings::default()
                    };
                    let text = use_text_field::<$mode>(window, cx, settings);
                    note_input(window, cx);
                    let own_name = SharedString::from(format!("{:?}", text.focus));
                    let names = self.attributes.names().into_iter();
                    for name in names.chain([own_name]) {
                        name_focus(name.clone(), &text.focus);
                        name_field(name.clone(), field_act(&text.state));
                        name_text(name, text_boxes_of(&text.state));
                    }
                    if let Some(tallest) = self.grows_to {
                        let least = self.rows.unwrap_or(1.0);
                        $grow(window, cx, &text.state, least, tallest);
                    }
                    paint_text(&text.state, &self.look, cx);
                    let is_focused = text.focus.is_focused(window);
                    let heard = FieldPresses {
                        on_key_up: self.on_key_up,
                        on_click: self.on_click,
                        on_pointer_down: self.on_pointer_down,
                        on_paste: self.on_paste,
                        on_select: self.on_select,
                    };
                    let shows_placeholder =
                        has_lines && text.value.is_empty() && !placeholder.is_empty();
                    let is_tall_as_placeholder = shows_placeholder && self.grows_to.is_some();
                    let mut over_look = over_look(&self.look);
                    let mut text_look = None;
                    if is_tall_as_placeholder {
                        text_look = Some(over_look);
                        over_look = placeholder_look(&self.look).w_full();
                    }
                    let over = shows_placeholder.then(|| {
                        div()
                            .look(over_look)
                            .data("aria-hidden", true)
                            .child(placeholder)
                    });
                    let mut look = self.look;
                    if has_lines {
                        look = cn([Look::new().relative(), look]);
                    }
                    let element = self
                        .attributes
                        .silent()
                        .draw(look)
                        .data("focus", is_focused)
                        .data("focus-visible", is_focused)
                        .data("disabled", self.disabled);
                    let mut words = text.state.into_any_element();
                    if let Some(look) = text_look {
                        words = div().look(look).child(words).into_any_element();
                    }
                    heard.hear(element).child(words).children(over)
                }
            }
        )*
    };
}

fields! {
    Input as "raw-input" from input with InputMode, keep_one_line;
    Textarea as "raw-textarea" from textarea with TextareaMode, grow;
}

/// The role a page calls `name`, when GPUI knows it.
pub fn role_named(name: impl AsRef<str>) -> Option<Role> {
    let role = match name.as_ref() {
        "alert" => Role::Alert,
        "alertdialog" => Role::AlertDialog,
        "article" => Role::Article,
        "button" => Role::Button,
        "cell" => Role::Cell,
        "checkbox" => Role::CheckBox,
        "columnheader" => Role::ColumnHeader,
        "combobox" => Role::ComboBox,
        "complementary" => Role::Complementary,
        "dialog" => Role::Dialog,
        "feed" => Role::Feed,
        "figure" => Role::Figure,
        "form" => Role::Form,
        "grid" => Role::Grid,
        "gridcell" => Role::GridCell,
        "group" => Role::Group,
        "heading" => Role::Heading,
        "img" | "image" => Role::Image,
        "link" => Role::Link,
        "list" => Role::List,
        "listbox" => Role::ListBox,
        "listitem" => Role::ListItem,
        "log" => Role::Log,
        "main" => Role::Main,
        "menu" => Role::Menu,
        "menuitem" => Role::MenuItem,
        "menuitemcheckbox" => Role::MenuItemCheckBox,
        "menuitemradio" => Role::MenuItemRadio,
        "meter" => Role::Meter,
        "navigation" => Role::Navigation,
        "note" => Role::Note,
        "option" => Role::ListBoxOption,
        "progressbar" => Role::ProgressIndicator,
        "radio" => Role::RadioButton,
        "radiogroup" => Role::RadioGroup,
        "region" => Role::Region,
        "row" => Role::Row,
        "rowgroup" => Role::RowGroup,
        "rowheader" => Role::RowHeader,
        "search" => Role::Search,
        "separator" => Role::Splitter,
        "slider" => Role::Slider,
        "spinbutton" => Role::SpinButton,
        "status" => Role::Status,
        "switch" => Role::Switch,
        "tab" => Role::Tab,
        "table" => Role::Table,
        "tablist" => Role::TabList,
        "tabpanel" => Role::TabPanel,
        "textbox" => Role::TextInput,
        "timer" => Role::Timer,
        "toolbar" => Role::Toolbar,
        "tooltip" => Role::Tooltip,
        "tree" => Role::Tree,
        "treeitem" => Role::TreeItem,
        _ => return None,
    };
    Some(role)
}

/// A number written as a text: `aria-valuenow="40"`. 0 for what is not a number.
pub fn number(text: &str) -> f64 {
    text.trim().parse().unwrap_or(0.0)
}

/// The addresses that the system opens: a site, a mail, a call.
fn opens_outside(href: &str) -> bool {
    let schemes = ["http:", "https:", "mailto:", "tel:"];
    schemes.iter().any(|scheme| href.starts_with(scheme))
}
