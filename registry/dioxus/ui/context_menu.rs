#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{Timer, start_timeout};
use ndekoui_dioxus::portal::Portal;
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuTrigger, Side,
};
pub use crate::components::ui::dropdown_menu::{
    DropdownMenuCheckboxItem as ContextMenuCheckboxItem, DropdownMenuGroup as ContextMenuGroup,
    DropdownMenuGroupLabel as ContextMenuGroupLabel, DropdownMenuItem as ContextMenuItem,
    DropdownMenuItemVariant as ContextMenuItemVariant, DropdownMenuLabel as ContextMenuLabel,
    DropdownMenuRadioGroup as ContextMenuRadioGroup, DropdownMenuRadioItem as ContextMenuRadioItem,
    DropdownMenuSeparator as ContextMenuSeparator, DropdownMenuShortcut as ContextMenuShortcut,
    DropdownMenuSub as ContextMenuSub, DropdownMenuSubContent as ContextMenuSubContent,
    DropdownMenuSubTrigger as ContextMenuSubTrigger,
};

const AREA: &str = "outline-none [-webkit-touch-callout:none]";

const ANCHOR_PLACE: &str = "pointer-events-none fixed z-50 size-px opacity-0";

const ANCHOR: &str = "block size-px";

const REOPEN_MS: u64 = 20;

const OPENING_GRACE_MS: f64 = 150.0;

const REPEAT_GRACE_MS: f64 = 700.0;

const LONG_PRESS_MS: u64 = 500;

const PRESS_SLACK_PX: f64 = 10.0;

fn anchor_style_of(x: f64, y: f64) -> String {
    format!("left:{x}px;top:{y}px")
}

fn has_left(start: (f64, f64), x: f64, y: f64) -> bool {
    let across = (x - start.0).abs();
    let down = (y - start.1).abs();
    across > PRESS_SLACK_PX || down > PRESS_SLACK_PX
}

const KEEP_FOCUS: &str = r#"
const [id] = await dioxus.recv();
const area = document.getElementById(id);
const focused = document.activeElement;
const isOwn = focused?.closest("[role=menu], [data-context-anchor]");
if (area && !isOwn) {
  area.ndekouiReturnFocus = focused;
}
"#;

const RESTORE_FOCUS: &str = r#"
const [id] = await dioxus.recv();
const area = document.getElementById(id);
const target = area?.ndekouiReturnFocus;
if (target?.isConnected) {
  target.focus({ preventScroll: true });
}
"#;

const FOCUSED_PLACE: &str = r#"
const box = document.activeElement?.getBoundingClientRect();
dioxus.send([box?.left ?? 0, box?.bottom ?? 0]);
"#;

#[derive(Clone, Copy)]
struct ContextMenuState {
    is_open: Signal<bool>,
    place: Signal<(f64, f64)>,
    opened_at: CopyValue<f64>,
    area_id: CopyValue<String>,
    on_open_change: Option<EventHandler<bool>>,
}

impl ContextMenuState {
    fn open_at(self, x: f64, y: f64) {
        let since_opening = now_ms() - self.opened_at.cloned();
        let is_repeat = self.is_open.cloned() && since_opening < REPEAT_GRACE_MS;
        if is_repeat {
            return;
        }
        let script = document::eval(KEEP_FOCUS);
        let _ = script.send((self.area_id.cloned(),));
        let mut is_open = self.is_open;
        let mut place = self.place;
        let mut opened_at = self.opened_at;
        is_open.set(false);
        start_timeout(
            move || {
                place.set((x, y));
                opened_at.set(now_ms());
                is_open.set(true);
                self.tell(true);
            },
            REOPEN_MS,
        );
    }

    fn open_at_focus(self) {
        spawn(async move {
            let mut script = document::eval(FOCUSED_PLACE);
            let place = script.recv::<(f64, f64)>().await;
            let Ok((x, y)) = place else {
                return;
            };
            self.open_at(x, y);
        });
    }

    fn change(self, next: bool) {
        let since_opening = now_ms() - self.opened_at.cloned();
        let is_early = since_opening < OPENING_GRACE_MS;
        if is_early && !next {
            return;
        }
        let mut is_open = self.is_open;
        is_open.set(next);
        self.tell(next);
    }

    fn tell(self, next: bool) {
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.call(next);
        }
    }

    fn return_focus(self) {
        let is_showing = self.is_open.cloned();
        if is_showing {
            return;
        }
        let script = document::eval(RESTORE_FOCUS);
        let _ = script.send((self.area_id.cloned(),));
    }
}

#[component]
pub fn ContextMenu(on_open_change: Option<EventHandler<bool>>, children: Element) -> Element {
    let area_id = use_id();
    use_context_provider(|| ContextMenuState {
        is_open: Signal::new(false),
        place: Signal::new((0.0, 0.0)),
        opened_at: CopyValue::new(0.0),
        area_id: CopyValue::new(area_id),
        on_open_change,
    });
    rsx! {
        {children}
    }
}

#[component]
pub fn ContextMenuTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu = use_context::<ContextMenuState>();
    let mut press = use_hook(|| CopyValue::new(None::<(f64, f64)>));
    let mut waiting = use_hook(|| CopyValue::new(None::<Timer>));
    let mut end_press = move || {
        press.set(None);
        if let Some(timer) = waiting.cloned() {
            timer.clear();
        }
        waiting.set(None);
    };
    let press_right = move |event: MouseEvent| {
        if disabled {
            return;
        }
        event.prevent_default();
        end_press();
        let place = event.client_coordinates();
        let has_place = place.x > 0.0 || place.y > 0.0;
        if has_place {
            menu.open_at(place.x, place.y);
            return;
        }
        menu.open_at_focus();
    };
    let press_key = move |event: KeyboardEvent| {
        let is_menu_key = event.key() == Key::F10 && event.modifiers().shift();
        if !is_menu_key || disabled {
            return;
        }
        event.prevent_default();
        menu.open_at_focus();
    };
    let press_long = move |event: PointerEvent| {
        let is_touch = event.pointer_type() == "touch";
        if !is_touch || disabled {
            return;
        }
        let place = event.client_coordinates();
        press.set(Some((place.x, place.y)));
        let timer = start_timeout(move || menu.open_at(place.x, place.y), LONG_PRESS_MS);
        waiting.set(Some(timer));
    };
    let follow_press = move |event: PointerEvent| {
        let Some(start) = press.cloned() else {
            return;
        };
        let place = event.client_coordinates();
        if has_left(start, place.x, place.y) {
            end_press();
        }
    };
    let is_open = (menu.is_open)();
    let shown = is_open.then_some("");
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[AREA, &caller_classes]);
    rsx! {
        div {
            id: menu.area_id.cloned(),
            "data-slot": "context-menu-trigger",
            "data-popup-open": shown,
            class: classes,
            oncontextmenu: press_right,
            onkeydown: press_key,
            onpointerdown: press_long,
            onpointermove: follow_press,
            onpointerup: move |_| end_press(),
            onpointercancel: move |_| end_press(),
            ..attributes,
            {children}
        }
    }
}

#[component]
pub fn ContextMenuContent(
    #[props(into)] class: Option<String>,
    #[props(into, default = "Context menu".to_string())] label: String,
    children: Element,
) -> Element {
    let menu = use_context::<ContextMenuState>();
    let (x, y) = (menu.place)();
    rsx! {
        Portal {
            DropdownMenu {
                open: (menu.is_open)(),
                on_open_change: move |next: bool| menu.change(next),
                modal: false,
                span {
                    "data-context-anchor": "",
                    class: ANCHOR_PLACE,
                    style: anchor_style_of(x, y),
                    onfocusin: move |_| menu.return_focus(),
                    DropdownMenuTrigger { class: ANCHOR, tabindex: "-1",
                        span { class: "sr-only", "{label}" }
                    }
                }
                DropdownMenuContent {
                    class,
                    side: Side::Bottom,
                    side_offset: 2.0,
                    align: Align::Start,
                    {children}
                }
            }
        }
    }
}
