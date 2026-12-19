use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::groups::MonthGroup;
use super::session::is_pressed_on;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ITEM: &str = "h-7 rounded-md px-2.5 text-xs";

/// The strip keeps the active month in view by moving itself, never the page.
fn center_active(strip: &HtmlElement) {
    let found = strip.query_selector("[data-pressed]").ok().flatten();
    let active = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
    let Some(active) = active else {
        return;
    };
    let width = f64::from(active.offset_width());
    let half_width = width / 2.0;
    let start = f64::from(active.offset_left());
    let middle = start + half_width;
    let strip_width = f64::from(strip.client_width());
    let half_strip = strip_width / 2.0;
    let left = middle - half_strip;
    let options = ScrollToOptions::new();
    options.set_left(left);
    options.set_behavior(ScrollBehavior::Smooth);
    strip.scroll_to_with_scroll_to_options(&options);
}

fn month_id_in(groups: &[MonthGroup], value: &str) -> Option<&'static str> {
    let group = groups.iter().find(|candidate| candidate.id == value);
    group.map(|group| group.id)
}

fn month_item_of(group: MonthGroup, pressed: Signal<Option<&'static str>>) -> impl IntoView {
    let month_id = group.id;
    let class = Signal::derive(move || {
        let is_pressed = is_pressed_on(pressed.get(), "month-", month_id);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[ITEM, pressed_look])
    });
    view! {
        <ToggleGroupItem value=month_id class=class>
            {group.label}
        </ToggleGroupItem>
    }
}

/// The months on show, the one being read pressed; pressing one jumps the list to it.
#[component]
pub fn MonthNav(
    #[prop(into)] groups: Signal<Vec<MonthGroup>>,
    active_id: Signal<Option<String>>,
    pressed: Signal<Option<&'static str>>,
    on_jump: Callback<&'static str>,
) -> impl IntoView {
    let strip_ref = NodeRef::<Div>::new();
    let pressed_values = Signal::derive(move || {
        let active = active_id.get();
        vec![active.unwrap_or_default()]
    });
    // Effects run after mount, and never on the server. The strip moves once the page shows
    // the newly pressed month.
    Effect::new(move |_| {
        active_id.track();
        let Some(strip) = strip_ref.get() else {
            return;
        };
        let center = move || center_active(&strip);
        let handle = request_animation_frame_with_handle(center).ok();
        on_cleanup(move || {
            if let Some(handle) = handle {
                handle.cancel();
            }
        });
    });
    let change_month = move |next_values: Vec<String>| {
        let Some(next) = next_values.first() else {
            return;
        };
        let month_id = groups.with_untracked(|groups| month_id_in(groups, next));
        if let Some(month_id) = month_id {
            on_jump.run(month_id);
        }
    };
    view! {
        <nav aria-label="Jump to a month" class="min-w-0">
            <div
                node_ref=strip_ref
                class="relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0"
            >
                <ToggleGroup
                    attr:aria-label="Months"
                    value=pressed_values
                    on_value_change=change_month
                    travel=true
                    size=ToggleSize::Sm
                    indicator_class=THUMB
                    class="bg-foreground/[0.05] rounded-lg p-0.5"
                >
                    <For
                        each=move || groups.get()
                        key=|group| group.id
                        children=move |group| month_item_of(group, pressed)
                    />
                </ToggleGroup>
            </div>
        </nav>
    }
}
