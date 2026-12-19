use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::groups::MonthGroup;
use super::session::is_pressed_on;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ITEM: &str = "h-7 rounded-md px-2.5 text-xs";

/// The strip keeps the active month in view by moving itself, never the page. It takes the
/// block's autoplay mark and centres the pressed month once the page shows it.
const CENTER_ACTIVE: &str = r#"
const mark = await dioxus.recv();
requestAnimationFrame(() => {
  const strip = document.querySelector(
    `[data-ndekoui-autoplay="${mark}"] nav[aria-label="Jump to a month"] > div`,
  );
  const active = strip?.querySelector("[data-pressed]");
  if (!strip || !active) {
    return;
  }
  const middle = active.offsetLeft + active.offsetWidth / 2;
  const left = middle - strip.clientWidth / 2;
  strip.scrollTo({ left, behavior: "smooth" });
});
"#;

fn month_id_in(groups: &[MonthGroup], value: &str) -> Option<&'static str> {
    let group = groups.iter().find(|candidate| candidate.id == value);
    group.map(|group| group.id)
}

fn item_class_of(month_id: &str, pressed: Option<&str>) -> String {
    let is_pressed = is_pressed_on(pressed, "month-", month_id);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&[ITEM, pressed_look])
}

/// The months on show, the one being read pressed; pressing one jumps the list to it. `mark` is
/// the block's autoplay mark, which finds the strip.
#[component]
pub fn MonthNav(
    groups: Vec<MonthGroup>,
    active_id: Option<String>,
    pressed: Option<&'static str>,
    on_jump: EventHandler<&'static str>,
    mark: Option<String>,
) -> Element {
    let active = active_id.clone();
    let pressed_values = vec![active.unwrap_or_default()];
    // Effects run once the page has the render, and never on the server.
    let center = use_reactive((&active_id, &mark), move |(_active_id, mark)| {
        let Some(mark) = mark else {
            return;
        };
        let script = document::eval(CENTER_ACTIVE);
        let _ = script.send(mark);
    });
    use_effect(center);
    let shown_groups = groups.clone();
    let change_month = move |next_values: Vec<String>| {
        let Some(next) = next_values.first() else {
            return;
        };
        let month_id = month_id_in(&shown_groups, next);
        if let Some(month_id) = month_id {
            on_jump.call(month_id);
        }
    };
    rsx! {
        nav { aria_label: "Jump to a month", class: "min-w-0",
            div { class: "relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0",
                ToggleGroup {
                    aria_label: "Months",
                    value: pressed_values,
                    on_value_change: change_month,
                    travel: true,
                    size: ToggleSize::Sm,
                    indicator_class: THUMB,
                    class: "bg-foreground/[0.05] rounded-lg p-0.5",
                    for group in groups {
                        ToggleGroupItem {
                            key: "{group.id}",
                            value: group.id,
                            class: item_class_of(group.id, pressed),
                            "{group.label}"
                        }
                    }
                }
            }
        }
    }
}
