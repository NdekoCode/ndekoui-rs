//! The demos of the layout group, as `app/kit/_demos/layout-demos.tsx`
//! draws them in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::Orientation;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};
use crate::components::ui::separator::Separator;

const SETTINGS_SECTIONS: [&str; 3] = ["Members", "Billing", "Security"];

fn section_of((index, section): (usize, &&'static str)) -> impl IntoView + use<> {
    let has_separator_before = index > 0;
    let name = *section;
    let separator =
        has_separator_before.then(|| view! { <Separator orientation=Orientation::Vertical /> });
    view! {
        <div class="flex h-full items-center gap-3">
            {separator}
            <span>{name}</span>
        </div>
    }
}

/// A project card with its status, a line about it and a way in.
#[component]
pub fn CardDemo() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Website redesign"</CardTitle>
                <CardDescription>"Updated this morning by Lena"</CardDescription>
                <CardAction>
                    <Badge variant=BadgeVariant::Info>"In review"</Badge>
                </CardAction>
            </CardHeader>
            <CardContent class="text-muted-foreground text-[13px]">
                "New pages for pricing, docs and the changelog."
            </CardContent>
            <CardFooter>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                    "Open project"
                </Button>
            </CardFooter>
        </Card>
    }
}

/// A workspace name above a line, then the settings sections, each apart.
#[component]
pub fn SeparatorDemo() -> impl IntoView {
    let sections = SETTINGS_SECTIONS.iter().enumerate().map(section_of);
    let sections = sections.collect_view();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3 text-[13px]">
            <div class="flex flex-col gap-0.5">
                <p class="font-medium">"Atlas Studio"</p>
                <p class="text-muted-foreground text-xs">"Workspace on the Team plan"</p>
            </div>
            <Separator />
            <div class="text-muted-foreground flex h-4 items-center gap-3">{sections}</div>
        </div>
    }
}
