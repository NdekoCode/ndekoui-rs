use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::GoogleBrandIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

const BRAND_STYLE: &str = "--gem:var(--primary)";

const LINK: &str = concat!(
    "text-primary-ink rounded-sm text-[13px] font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

const OR_DIVIDER: &str = "text-muted-foreground flex items-center gap-3 text-xs before:h-(--hairline) before:flex-1 before:bg-border after:h-(--hairline) after:flex-1 after:bg-border";

#[component]
fn AcmeMark() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            style=BRAND_STYLE
            class="gem-plate flex size-10 shrink-0 items-center justify-center rounded-xl"
        >
            <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2.25"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="size-5"
            >
                <path d="M12 4.5 20 19H4l8-14.5Z" />
                <path d="M8.75 14h6.5" />
            </svg>
        </span>
    }
}

/// Email and password with remember me and a reset link.
#[component]
pub fn Dialog14() -> impl IntoView {
    let id = use_id();
    let email_id = format!("{id}-email");
    let password_id = format!("{id}-password");
    let remember_id = format!("{id}-remember");
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <Dialog>
            <DialogTrigger class=class>"Sign in"</DialogTrigger>
            <DialogContent class="max-w-md">
                <div class="flex flex-col items-center gap-4">
                    <AcmeMark />
                    <DialogHeader class="px-8 text-center">
                        <DialogTitle>"Welcome back"</DialogTitle>
                        <DialogDescription>
                            "Sign in with the email and password of your Acme account."
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <form class="flex flex-col gap-5">
                    <div class="flex flex-col gap-4">
                        <div class="grid gap-2">
                            <Label attr:r#for=email_id.clone()>"Email"</Label>
                            <Input
                                id=email_id.clone()
                                attr:r#type="email"
                                attr:autocomplete="email"
                                attr:placeholder="amara@example.com"
                                attr:required=true
                            />
                        </div>
                        <div class="grid gap-2">
                            <Label attr:r#for=password_id.clone()>"Password"</Label>
                            <Input
                                id=password_id.clone()
                                attr:r#type="password"
                                attr:autocomplete="current-password"
                                attr:placeholder="Your password"
                                attr:required=true
                            />
                        </div>
                    </div>
                    <div class="flex items-center justify-between gap-2">
                        <div class="flex items-center gap-2">
                            <Checkbox id=remember_id.clone() />
                            <Label
                                attr:r#for=remember_id.clone()
                                class="text-muted-foreground font-normal"
                            >
                                "Remember me"
                            </Label>
                        </div>
                        <a href="#" class=LINK>"Forgot password?"</a>
                    </div>
                    <Button r#type="button" size=ButtonSize::Lg class="w-full">"Sign in"</Button>
                </form>
                <div class=OR_DIVIDER>"or"</div>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg>
                    <GoogleBrandIcon />
                    "Sign in with Google"
                </Button>
            </DialogContent>
        </Dialog>
    }
}
