use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::letter_tile::{LetterTile, LetterTileSize};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{EDITORS, Editor, EditorId};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

/// A choice of an `OptionSwitch`: its value and its label.
pub type Choice = (&'static str, &'static str);

/// The editor a change presses: the first of `next_values`, when it is one
/// of the editors.
fn picked_editor_of(next_values: &[String]) -> Option<EditorId> {
    let next_value = next_values.first()?;
    let editor = EDITORS
        .iter()
        .find(|candidate| candidate.id.value() == next_value.as_str())?;
    Some(editor.id)
}

/// The choice a change presses: the first of `next_values`, when it is one
/// of `choices`.
fn picked_choice_of(choices: &[Choice], next_values: &[String]) -> Option<&'static str> {
    let next_value = next_values.first()?;
    let choice = choices
        .iter()
        .find(|candidate| candidate.0 == next_value.as_str())?;
    Some(choice.0)
}

/// The editor's mark, or its initial on a tile when the mark set has none.
#[component]
fn EditorMark(editor: Editor) -> Element {
    if let Some(brand) = editor.brand {
        return rsx! {
            BrandTile { brand, size: BrandTileSize::Lg }
        };
    }
    rsx! {
        LetterTile { initial: editor.initial, size: LetterTileSize::Lg }
    }
}

/// The editors as tiles, the raised thumb travelling to the one picked.
#[component]
pub fn EditorTiles(value: EditorId, on_value_change: EventHandler<EditorId>) -> Element {
    let pressed_values = vec![value.value().to_string()];
    let change_value = move |next_values: Vec<String>| {
        let Some(picked) = picked_editor_of(&next_values) else {
            return;
        };
        on_value_change.call(picked);
    };

    rsx! {
        ToggleGroup {
            aria_label: "Editor",
            value: pressed_values,
            on_value_change: change_value,
            travel: true,
            indicator_class: THUMB,
            class: "bg-foreground/[0.04] grid w-full grid-cols-3 gap-1 rounded-xl p-1 @xl:grid-cols-6",
            for editor in EDITORS.iter().copied() {
                ToggleGroupItem {
                    key: "{editor.name}",
                    value: editor.id.value(),
                    class: "h-auto min-w-0 flex-col gap-1.5 rounded-lg px-1 py-2.5 text-xs",
                    EditorMark { editor }
                    span { class: "max-w-full truncate", "{editor.name}" }
                }
            }
        }
    }
}

/// A segmented switch that can be locked when the editor leaves no choice.
#[component]
pub fn OptionSwitch(
    label: &'static str,
    value: &'static str,
    options: &'static [Choice],
    #[props(default)] is_disabled: bool,
    on_value_change: EventHandler<&'static str>,
    class: &'static str,
) -> Element {
    let pressed_values = vec![value.to_string()];
    let change_value = move |next_values: Vec<String>| {
        let Some(picked) = picked_choice_of(options, &next_values) else {
            return;
        };
        on_value_change.call(picked);
    };
    let classes = cn(&["bg-foreground/[0.05] rounded-lg p-0.5", class]);

    rsx! {
        ToggleGroup {
            aria_label: label,
            value: pressed_values,
            on_value_change: change_value,
            disabled: is_disabled,
            travel: true,
            size: ToggleSize::Sm,
            indicator_class: THUMB,
            class: classes,
            for (option_value, option_label) in options.iter().copied() {
                ToggleGroupItem {
                    key: "{option_value}",
                    value: option_value,
                    class: "h-6 flex-1 rounded-md px-2.5 text-xs",
                    "{option_label}"
                }
            }
        }
    }
}
