//! The demos of the layout group, as `app/kit/_demos/layout-demos.tsx`
//! draws them in ndekoui.

use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};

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
