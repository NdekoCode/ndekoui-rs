//! `app/docs/text-3d-flip/text-3d-flip-checklist.tsx` of ndekoui.

use crate::components::core::text_3d_flip::{
    Text3DFlip, Text3DFlipDirection, Text3DFlipStaggerFrom,
};
use crate::components::ui::checkbox::Checkbox;
use dioxus::prelude::*;

/// Each task's id and label.
const TASKS: [(&str, &str); 3] = [
    ("brief", "Draft the launch brief"),
    ("pricing", "Review the pricing copy"),
    ("notes", "Send the release notes"),
];

#[component]
pub fn Text3DFlipChecklist() -> Element {
    let mut done_ids = use_signal(|| vec!["pricing"]);
    let mut rows = Vec::new();
    for (id, label) in TASKS {
        let is_done = done_ids.read().contains(&id);
        rows.push((id, label, is_done));
    }
    let mut toggle = move |id: &'static str, is_checked: bool| {
        let mut done = done_ids.write();
        done.retain(|done_id| *done_id != id);
        if is_checked {
            done.push(id);
        }
    };

    rsx! {
        ul { class: "flex flex-col gap-3",
            for (id, label, is_done) in rows {
                li { key: "{id}",
                    label { class: "flex cursor-pointer items-center gap-2.5 text-[13px]",
                        Checkbox {
                            checked: is_done,
                            on_checked_change: move |is_checked: bool| toggle(id, is_checked),
                        }
                        Text3DFlip {
                            text: label,
                            flipped: is_done,
                            direction: Text3DFlipDirection::Down,
                            stagger_from: Text3DFlipStaggerFrom::Random,
                            stagger: 0.012,
                            duration: 0.4,
                            text_class: "text-foreground",
                            back_class: "text-muted-foreground",
                        }
                    }
                }
            }
        }
    }
}
