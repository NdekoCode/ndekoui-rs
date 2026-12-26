use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::number_field::NumberField;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "group flex h-9 items-center gap-3 text-[13px] has-data-checked:opacity-50 transition-opacity duration-150";

const FIRST_LOAVES: f64 = 2.0;

const GRAMS_PER_LOAF: f64 = 820.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ingredient {
    name: &'static str,
    amount: f64,
    unit: &'static str,
}

const INGREDIENTS: [Ingredient; 5] = [
    Ingredient {
        name: "Strong white flour",
        amount: 450.0,
        unit: "g",
    },
    Ingredient {
        name: "Rye flour",
        amount: 50.0,
        unit: "g",
    },
    Ingredient {
        name: "Water at 28 degrees",
        amount: 350.0,
        unit: "ml",
    },
    Ingredient {
        name: "Sourdough starter",
        amount: 100.0,
        unit: "g",
    },
    Ingredient {
        name: "Sea salt",
        amount: 9.5,
        unit: "g",
    },
];

fn amount_text_of(ingredient: Ingredient, loaves: f64) -> String {
    let amount = ingredient.amount * loaves;
    let unit = ingredient.unit;
    if amount >= 1000.0 {
        return large_amount_of(amount, unit);
    }
    let rounded = (amount * 2.0).round() / 2.0;
    format!("{rounded} {unit}")
}

fn large_amount_of(amount: f64, unit: &str) -> String {
    let thousands = amount / 1000.0;
    match unit {
        "ml" => format!("{thousands:.2} l"),
        _ => format!("{thousands:.2} kg"),
    }
}

fn oven_text_of(loaves: f64) -> String {
    let rounds = (loaves / 4.0).ceil();
    let kilos = loaves * GRAMS_PER_LOAF / 1000.0;
    if rounds <= 1.0 {
        return format!("{kilos:.1} kg of bread, all in one oven round.");
    }
    format!("{kilos:.1} kg of bread, {rounds} oven rounds of four loaves.")
}

#[component]
pub fn NumberField02() -> impl IntoView {
    let loaves = RwSignal::new(Some(FIRST_LOAVES));
    let weighed = RwSignal::new(Vec::<&'static str>::new());
    let count = Memo::new(move |_| loaves.get().unwrap_or(1.0));
    let is_ready = Memo::new(move |_| weighed.with(Vec::len) == INGREDIENTS.len());
    let change = move |next: Option<f64>| {
        loaves.set(next);
        weighed.set(Vec::new());
    };
    let check = move |name: &'static str, is_checked: bool| {
        weighed.update(|weighed| {
            weighed.retain(|listed| *listed != name);
            if is_checked {
                weighed.push(name);
            }
        });
    };
    let status = move || {
        if is_ready.get() {
            return "Everything is weighed, start mixing.".to_string();
        }
        oven_text_of(count.get())
    };
    let rows = INGREDIENTS.into_iter().map(move |ingredient| {
        let name = ingredient.name;
        let is_weighed =
            MaybeProp::derive(move || Some(weighed.with(|weighed| weighed.contains(&name))));
        view! {
            <li>
                <label class=ROW>
                    <Checkbox
                        checked=is_weighed
                        on_checked_change=move |next: bool| check(name, next)
                    />
                    <span class="min-w-0 flex-1 truncate">{name}</span>
                    <span class="font-medium tabular-nums">
                        {move || amount_text_of(ingredient, count.get())}
                    </span>
                </label>
            </li>
        }
    });
    view! {
        <section aria-label="Recipe" class=CARD>
            <div class="flex items-end justify-between gap-4">
                <div class="min-w-0">
                    <h3 class="text-sm font-medium">"Country loaf"</h3>
                    <p class="text-muted-foreground text-xs">"Ferment 5 hours, bake 45 minutes"</p>
                </div>
                <NumberField
                    label="Loaves"
                    class="w-28 shrink-0"
                    value=MaybeProp::derive(move || Some(count.get()))
                    min=1.0
                    max=24.0
                    on_value_change=change
                />
            </div>
            <ul class="flex flex-col">{rows.collect_view()}</ul>
            <div class="flex items-center justify-between gap-3">
                <p
                    aria-live="polite"
                    class="text-muted-foreground text-xs tabular-nums text-pretty"
                >
                    {status}
                </p>
                <Show when=move || is_ready.get()>
                    <Button
                        variant=ButtonVariant::Outline
                        on_click=move |_: ev::MouseEvent| weighed.set(Vec::new())
                    >
                        "Weigh again"
                    </Button>
                </Show>
            </div>
        </section>
    }
}
