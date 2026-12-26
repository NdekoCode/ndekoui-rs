#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::portal::Portal;
use ndekoui_leptos::position::{Align, Side};
use ndekoui_leptos::time::now_ms;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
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

#[derive(Clone, Copy)]
struct ContextMenuState {
    is_open: RwSignal<bool>,
    place: RwSignal<(f64, f64)>,
    opened_at: StoredValue<f64>,
    returns_to: StoredValue<Option<HtmlElement>, LocalStorage>,
    on_open_change: Option<Callback<bool>>,
}

impl ContextMenuState {
    fn open_at(self, x: f64, y: f64) {
        let since_opening = now_ms() - self.opened_at.get_value();
        let is_repeat = self.is_open.get_untracked() && since_opening < REPEAT_GRACE_MS;
        if is_repeat {
            return;
        }
        let focused = focused_element().filter(is_outside_menu);
        if focused.is_some() {
            self.returns_to.set_value(focused);
        }
        self.is_open.set(false);
        start_timeout(
            move || {
                self.place.set((x, y));
                self.opened_at.set_value(now_ms());
                self.is_open.set(true);
                self.tell(true);
            },
            REOPEN_MS,
        );
    }

    fn open_at_focus(self) {
        let Some(focused) = focused_element() else {
            return;
        };
        let place = focused.get_bounding_client_rect();
        self.open_at(place.left(), place.bottom());
    }

    fn change(self, next: bool) {
        let since_opening = now_ms() - self.opened_at.get_value();
        let is_early = since_opening < OPENING_GRACE_MS;
        if is_early && !next {
            return;
        }
        self.is_open.set(next);
        self.tell(next);
    }

    fn tell(self, next: bool) {
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(next);
        }
    }

    fn return_focus(self) {
        let is_showing = self.is_open.get_untracked();
        if is_showing {
            return;
        }
        let target = self.returns_to.get_value();
        let target = target.filter(|target| target.is_connected());
        if let Some(target) = target {
            let _ = target.focus();
        }
    }
}

fn is_outside_menu(element: &HtmlElement) -> bool {
    let own = element.closest("[role=menu], [data-context-anchor]");
    matches!(own, Ok(None))
}

fn focused_element() -> Option<HtmlElement> {
    let focused = document().active_element()?;
    focused.dyn_into::<HtmlElement>().ok()
}

#[component]
pub fn ContextMenu(
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let menu = ContextMenuState {
        is_open: RwSignal::new(false),
        place: RwSignal::new((0.0, 0.0)),
        opened_at: StoredValue::new(0.0),
        returns_to: StoredValue::new_local(None),
        on_open_change,
    };
    view! { <Provider value=menu>{children()}</Provider> }
}

#[component]
pub fn ContextMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<ContextMenuState>();
    let press = StoredValue::new(None::<(f64, f64)>);
    let waiting = StoredValue::new(None::<Timer>);
    let end_press = move || {
        press.set_value(None);
        if let Some(timer) = waiting.get_value() {
            timer.clear();
        }
        waiting.set_value(None);
    };
    on_cleanup(move || {
        let timer = waiting.try_get_value().flatten();
        if let Some(timer) = timer {
            timer.clear();
        }
    });
    let press_right = move |event: ev::MouseEvent| {
        if disabled.get_untracked() {
            return;
        }
        event.prevent_default();
        end_press();
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let has_place = x > 0.0 || y > 0.0;
        if has_place {
            menu.open_at(x, y);
            return;
        }
        menu.open_at_focus();
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let is_menu_key = event.key() == "F10" && event.shift_key();
        if !is_menu_key || disabled.get_untracked() {
            return;
        }
        event.prevent_default();
        menu.open_at_focus();
    };
    let press_long = move |event: ev::PointerEvent| {
        let is_touch = event.pointer_type() == "touch";
        if !is_touch || disabled.get_untracked() {
            return;
        }
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        press.set_value(Some((x, y)));
        let timer = start_timeout(move || menu.open_at(x, y), LONG_PRESS_MS);
        waiting.set_value(Some(timer));
    };
    let follow_press = move |event: ev::PointerEvent| {
        let Some(start) = press.get_value() else {
            return;
        };
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        if has_left(start, x, y) {
            end_press();
        }
    };
    let shown = move || menu.is_open.get().then_some("");
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[AREA, &caller_classes])
    };
    view! {
        <div
            data-slot="context-menu-trigger"
            data-popup-open=shown
            class=classes
            on:contextmenu=press_right
            on:keydown=press_key
            on:pointerdown=press_long
            on:pointermove=follow_press
            on:pointerup=move |_| end_press()
            on:pointercancel=move |_| end_press()
        >
            {children()}
        </div>
    }
}

#[component]
pub fn ContextMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional, default = "Context menu".into())] label: String,
    children: ChildrenFn,
) -> impl IntoView {
    let menu = expect_context::<ContextMenuState>();
    let label = StoredValue::new(label);
    let children = StoredValue::new(children);
    let anchor_style = move || {
        let (x, y) = menu.place.get();
        anchor_style_of(x, y)
    };
    let change = Callback::new(move |next: bool| menu.change(next));
    view! {
        <Portal>
            <DropdownMenu open=menu.is_open on_open_change=change modal=false>
                <span
                    data-context-anchor=""
                    class=ANCHOR_PLACE
                    style=anchor_style
                    on:focusin=move |_| menu.return_focus()
                >
                    <DropdownMenuTrigger class=ANCHOR tabindex=-1>
                        <span class="sr-only">{label.get_value()}</span>
                    </DropdownMenuTrigger>
                </span>
                <DropdownMenuContent
                    class=class
                    side=Side::Bottom
                    side_offset=2.0
                    align=Align::Start
                >
                    {children.with_value(|children| children())}
                </DropdownMenuContent>
            </DropdownMenu>
        </Portal>
    }
}
