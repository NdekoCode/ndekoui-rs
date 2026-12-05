use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const CHOICE_CARD: &str = concat!(
    "relative flex w-full items-start gap-2 rounded-xl bg-card p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

const MARK_TILE: &str =
    "keycap-3d text-foreground inline-flex size-8 shrink-0 items-center justify-center rounded-lg";

struct Provider {
    value: &'static str,
    label: &'static str,
    note: &'static str,
    description: &'static str,
    mark: fn() -> AnyView,
}

const PROVIDERS: [Provider; 2] = [
    Provider {
        value: "supabase",
        label: "Supabase",
        note: "Hosted",
        description: "Postgres with auth and storage, managed for you.",
        mark: supabase_mark_view,
    },
    Provider {
        value: "prisma",
        label: "Prisma",
        note: "Bring your database",
        description: "A typed client on top of the database you already run.",
        mark: prisma_mark_view,
    },
];

fn supabase_mark_view() -> AnyView {
    view! { <SupabaseMark /> }.into_any()
}

fn prisma_mark_view() -> AnyView {
    view! { <PrismaMark /> }.into_any()
}

fn provider_of(provider: &'static Provider, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", provider.value);
    let description_id = format!("{item_id}-description");
    let value = provider.value;
    let text = provider.label;
    let text_2 = provider.note;
    view! {
        <div class=CHOICE_CARD>
            <RadioGroupItem
                value=value
                id=item_id.clone()
                attr:aria-describedby=description_id.clone()
                class="order-1 after:absolute after:inset-0"
            />
            <div class="flex grow items-center gap-3">
                {(provider.mark)()}
                <div class="grid grow gap-1.5">
                    <Label attr:r#for=item_id.clone()>
                        {text}
                        {" "}
                        <span class="text-muted-foreground text-xs leading-[inherit] font-normal">
                            "("
                            {text_2}
                            ")"
                        </span>
                    </Label>
                    <p id=description_id.clone() class="text-muted-foreground text-xs">
                        {provider.description}
                    </p>
                </div>
            </div>
        </div>
    }
}

#[component]
fn SupabaseMark() -> impl IntoView {
    view! {
        <span aria-hidden="true" class=MARK_TILE>
            <svg width=18 height=18 viewBox="6 6 20 20" fill="currentColor">
                <path
                    fill-opacity="0.55"
                    d="M17.63 25.52c-.506.637-1.533.287-1.545-.526l-.178-11.903h8.003c1.45 0 2.259 1.674 1.357 2.81l-7.637 9.618Z"
                />
                <path
                    d="M14.375 6.367c.506-.638 1.532-.289 1.544.525l.078 11.903H8.094c-1.45 0-2.258-1.674-1.357-2.81l7.638-9.618Z"
                />
            </svg>
        </span>
    }
}

#[component]
fn PrismaMark() -> impl IntoView {
    view! {
        <span aria-hidden="true" class=MARK_TILE>
            <svg width=18 height=18 viewBox="6 6 20 20" fill="currentColor">
                <path
                    fill-rule="evenodd"
                    clip-rule="evenodd"
                    d="M8.004 19.728a.996.996 0 0 1-.008-1.054l7.478-12.199a.996.996 0 0 1 1.753.104l6.832 14.82a.996.996 0 0 1-.618 1.37l-10.627 3.189a.996.996 0 0 1-1.128-.42l-3.682-5.81Zm8.333-9.686a.373.373 0 0 1 .709-.074l4.712 10.904a.374.374 0 0 1-.236.506L14.18 23.57a.373.373 0 0 1-.473-.431l2.63-13.097Z"
                />
            </svg>
        </span>
    }
}

/// Radio cards for database providers, each led by its logo on a key cap.
#[component]
pub fn Radio10() -> impl IntoView {
    let id = use_id();
    let providers = {
        let id = StoredValue::new(id.clone());
        move || {
            let providers = PROVIDERS
                .iter()
                .map(|entry| provider_of(entry, id.get_value()));
            providers.collect_view()
        }
    };
    view! {
        <RadioGroup
            default_value="supabase"
            attr:aria-label="Database provider"
            class="w-full gap-2"
        >
            {providers}
        </RadioGroup>
    }
}
