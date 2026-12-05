use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

struct Member {
    value: &'static str,
    name: &'static str,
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
fn draw_member_label(value: String) -> AnyView {
    let found = MEMBERS.iter().find(|member| member.value == value);
    let Some(member) = found else {
        return value.into_any();
    };
    view! { <MemberName member=member /> }.into_any()
}

fn member_of(member: &'static Member) -> impl IntoView + use<> {
    let value = member.value;
    let label = member.name;
    view! {
        <SelectItem value=value label=label>
            <MemberName member=member />
        </SelectItem>
    }
}

#[component]
fn MemberName(member: &'static Member) -> impl IntoView {
    let seed = member.name;
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Avatar attr:aria-hidden="true" class="size-5" seed=seed />
            <span class="truncate">{member.name}</span>
        </span>
    }
}

/// Team members with their avatar, in the list and in the trigger.
#[component]
pub fn Select38() -> impl IntoView {
    let members = move || {
        let members = MEMBERS.iter().map(member_of);
        members.collect_view()
    };
    let label_view = Callback::new(draw_member_label);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Assignee"</FieldLabel>
            <Select label_view=label_view default_value="jenny">
                <SelectTrigger class="ps-1.5">
                    <SelectValue placeholder="Pick a team member" />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        <SelectLabel>"Team members"</SelectLabel>
                        {members}
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
