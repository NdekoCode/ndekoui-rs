use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EyeIcon, PencilIcon, ShieldCheckIcon, UserIcon, UserPenIcon};
use ndekoui_leptos::position::Align;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

/// The glyph on a role's tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleGlyph {
    User,
    UserPen,
    ShieldCheck,
    Eye,
    Pencil,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoleOption {
    pub value: &'static str,
    pub label: &'static str,
    pub line: &'static str,
    pub color: &'static str,
    pub glyph: RoleGlyph,
}

pub const TEAM_ROLES: [RoleOption; 3] = [
    RoleOption {
        value: "member",
        label: "Member",
        line: "Tracks time and works on tasks",
        color: "var(--info)",
        glyph: RoleGlyph::User,
    },
    RoleOption {
        value: "manager",
        label: "Manager",
        line: "Manages the team, its members and its tasks",
        color: "var(--success)",
        glyph: RoleGlyph::UserPen,
    },
    RoleOption {
        value: "admin",
        label: "Admin",
        line: "Manages the workspace and its settings",
        color: "var(--warning)",
        glyph: RoleGlyph::ShieldCheck,
    },
];

pub const ACCESS_LEVELS: [RoleOption; 3] = [
    RoleOption {
        value: "view",
        label: "Can view",
        line: "Reads tasks, files and comments",
        color: "var(--muted-foreground)",
        glyph: RoleGlyph::Eye,
    },
    RoleOption {
        value: "edit",
        label: "Can edit",
        line: "Also creates and changes tasks",
        color: "var(--info)",
        glyph: RoleGlyph::Pencil,
    },
    RoleOption {
        value: "manage",
        label: "Can manage",
        line: "Also shares the project and changes its settings",
        color: "var(--primary)",
        glyph: RoleGlyph::ShieldCheck,
    },
];

const TRIGGER: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground data-popup-open:bg-foreground/5 w-auto min-w-0 shrink-0 gap-1 border-transparent bg-transparent px-2 shadow-none ring-0 dark:bg-transparent";

const GLYPH: &str = "size-3.5 text-current";

fn item_label_of(option: &RoleOption) -> ItemLabel {
    ItemLabel::new(option.value, option.label)
}

fn item_labels_of(options: &[RoleOption]) -> Vec<ItemLabel> {
    let labels = options.iter().map(item_label_of);
    labels.collect()
}

/// The option whose value the select picked, if it is one of `options`.
fn option_of(options: &[RoleOption], next_value: Option<String>) -> Option<RoleOption> {
    let picked = next_value?;
    let mut candidates = options.iter();
    let found = candidates.find(|candidate| candidate.value == picked);
    found.copied()
}

fn glyph_of(glyph: RoleGlyph) -> AnyView {
    match glyph {
        RoleGlyph::User => view! { <UserIcon class=GLYPH /> }.into_any(),
        RoleGlyph::UserPen => view! { <UserPenIcon class=GLYPH /> }.into_any(),
        RoleGlyph::ShieldCheck => view! { <ShieldCheckIcon class=GLYPH /> }.into_any(),
        RoleGlyph::Eye => view! { <EyeIcon class=GLYPH /> }.into_any(),
        RoleGlyph::Pencil => view! { <PencilIcon class=GLYPH /> }.into_any(),
    }
}

fn role_item_of(option: RoleOption) -> impl IntoView {
    let tile_style = format!("--chip:{}", option.color);
    view! {
        <SelectItem value=option.value class="h-auto py-1.5">
            <span
                style=tile_style
                class="chip-3d flex size-7 shrink-0 items-center justify-center rounded-md"
            >
                {glyph_of(option.glyph)}
            </span>
            <span class="flex min-w-0 flex-col">
                <span class="text-foreground text-[13px] font-medium">{option.label}</span>
                <span class="text-muted-foreground truncate text-xs leading-snug">
                    {option.line}
                </span>
            </span>
        </SelectItem>
    }
}

/// A compact role picker that fits in a field or at the end of a row; its
/// menu says what each role can do.
#[component]
pub fn RoleSelect(
    #[prop(into)] value: Signal<&'static str>,
    #[prop(into)] options: Vec<RoleOption>,
    #[prop(into)] on_value_change: Callback<&'static str>,
    /// Names the select for screen readers, since its trigger shows the
    /// value only.
    #[prop(into)]
    label: String,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let items = item_labels_of(&options);
    let picked = Signal::derive(move || {
        let current = value.get().to_string();
        Some(Some(current))
    });
    let choices = options.clone();
    let change_value = move |next_value: Option<String>| {
        let option = option_of(&choices, next_value);
        if let Some(option) = option {
            on_value_change.run(option.value);
        }
    };
    let trigger_classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TRIGGER, &caller_classes])
    };
    let trigger_class = Signal::derive(trigger_classes);
    let rows = StoredValue::new(options);
    let listed = move || rows.get_value();
    view! {
        <Select items=items value=picked disabled=disabled on_value_change=change_value>
            <SelectTrigger size=ControlSize::Sm attr:aria-label=label class=trigger_class>
                <SelectValue />
            </SelectTrigger>
            <SelectContent align=Align::End class="w-72">
                <For each=listed key=|option| option.value let:option>
                    {role_item_of(option)}
                </For>
            </SelectContent>
        </Select>
    }
}
