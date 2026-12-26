use leptos::prelude::*;
use ndekoui_leptos::icons::FilterIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle, SheetTrigger,
};

struct Filter {
    label: &'static str,
    is_checked: bool,
}

const FILTERS: [Filter; 3] = [
    Filter {
        label: "Assigned to me",
        is_checked: true,
    },
    Filter {
        label: "Has a due date",
        is_checked: false,
    },
    Filter {
        label: "Blocked",
        is_checked: false,
    },
];

#[component]
pub fn SheetDemo() -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <Sheet>
            <SheetTrigger class=trigger_class>
                <FilterIcon />
                "Filters"
            </SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Filters"</SheetTitle>
                    <SheetDescription>"Applied as soon as you pick them."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-col gap-3">
                    {FILTERS
                        .iter()
                        .map(|filter| {
                            view! {
                                <Label>
                                    <Checkbox default_checked=filter.is_checked />
                                    {filter.label}
                                </Label>
                            }
                        })
                        .collect_view()}
                </div>
                <SheetFooter>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Lg>
                        "Clear filters"
                    </Button>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}

pub fn render() -> AnyView {
    view! { <SheetDemo /> }.into_any()
}
