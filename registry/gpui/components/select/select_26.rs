use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator,
    SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Technology {
    value: &'static str,
    label: &'static str,
}

struct Group {
    label: &'static str,
    items: &'static [Technology],
}

const GROUPS: &[Group] = &[
    Group {
        label: "Frontend",
        items: &[
            Technology {
                value: "react",
                label: "React",
            },
            Technology {
                value: "vue",
                label: "Vue",
            },
            Technology {
                value: "angular",
                label: "Angular",
            },
        ],
    },
    Group {
        label: "Backend",
        items: &[
            Technology {
                value: "nodejs",
                label: "Node.js",
            },
            Technology {
                value: "python",
                label: "Python",
            },
            Technology {
                value: "java",
                label: "Java",
            },
        ],
    },
];

fn technology_item_label(row: &Technology) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn groups_item_labels() -> Vec<ItemLabel> {
    let rows = GROUPS.iter().flat_map(|group| group.items.iter());
    rows.map(technology_item_label).collect()
}

pub struct Select26 {
    key: Key,
}

component!(Select26);
ndekoui_gpui::default_new!(Select26);

#[allow(dead_code)]
impl Select26 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select26 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = groups_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Technology"))
            .child(
                Select::new()
                    .items(items)
                    .default_value("react")
                    .child(
                        SelectTrigger::new()
                            .child(SelectValue::new().placeholder("Pick a technology")),
                    )
                    .child(
                        SelectContent::new().children(GROUPS.iter().enumerate().flat_map(
                            |(index, group)| {
                                Roots::new()
                                    .when(index > 0, |parent| parent.child(SelectSeparator::new()))
                                    .child(
                                        SelectGroup::new()
                                            .key(group.label)
                                            .child(SelectLabel::new().child(group.label))
                                            .children(group.items.iter().map(|technology| {
                                                SelectItem::new()
                                                    .key(technology.value)
                                                    .value(technology.value)
                                                    .child(technology.label)
                                            })),
                                    )
                            },
                        )),
                    ),
            )
    }
}
