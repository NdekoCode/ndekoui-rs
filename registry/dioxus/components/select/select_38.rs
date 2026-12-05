use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

struct Member {
    value: &'static str,
    name: &'static str,
}

impl PartialEq for Member {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

const MEMBERS: &[Member] = &[
    Member {
        value: "jenny",
        name: "Jenny Hamilton",
    },
    Member {
        value: "paul",
        name: "Paul Smith",
    },
    Member {
        value: "luna",
        name: "Luna Wyen",
    },
];

/// The label the trigger shows for a value of `MEMBERS`, or the value
/// itself when no row holds it.
fn draw_member_label(value: String) -> Element {
    let found = MEMBERS.iter().find(|member| member.value == value);
    let Some(member) = found else {
        return rsx! { "{value}" };
    };
    rsx! {
        MemberName { member }
    }
}

#[component]
fn MemberName(member: &'static Member) -> Element {
    rsx! {
        span { class: "flex min-w-0 items-center gap-2",
            Avatar { aria_hidden: "true", class: "size-5", seed: "{member.name}" }
            span { class: "truncate", "{member.name}" }
        }
    }
}

/// Team members with their avatar, in the list and in the trigger.
#[component]
pub fn Select38() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Assignee" }
            Select { label_view: draw_member_label, default_value: "jenny",
                SelectTrigger { class: "ps-1.5",
                    SelectValue { placeholder: "Pick a team member" }
                }
                SelectContent {
                    SelectGroup {
                        SelectLabel { "Team members" }
                        for member in MEMBERS.iter() {
                            SelectItem {
                                key: "{member.value}",
                                value: "{member.value}",
                                label: "{member.name}",
                                MemberName { member }
                            }
                        }
                    }
                }
            }
        }
    }
}
