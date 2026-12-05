use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::GoogleBrandIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

const BRAND_STYLE: &str = "--gem:var(--primary)";

const LINK: &str = concat!(
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline ",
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

/// Name, email and password, with Google as the other way in.
#[component]
pub fn Dialog13() -> impl IntoView {
    let id = use_id();
    let name_id = format!("{id}-name");
    let email_id = format!("{id}-email");
    let password_id = format!("{id}-password");
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <Dialog>
            <DialogTrigger class=class>"Sign up"</DialogTrigger>
            <DialogContent class="max-w-md">
                <div class="flex flex-col items-center gap-4">
                    <AcmeMark />
                    <DialogHeader class="px-8 text-center">
                        <DialogTitle>"Create your Acme account"</DialogTitle>
                        <DialogDescription>
                            "We only need a few details to get you started."
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <form class="flex flex-col gap-5">
                    <div class="flex flex-col gap-4">
                        <div class="grid gap-2">
                            <Label attr:r#for=name_id.clone()>"Full name"</Label>
                            <Input
                                id=name_id.clone()
                                attr:autocomplete="name"
                                attr:placeholder="Amara Okafor"
                                attr:required=true
                            />
                        </div>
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
                                attr:autocomplete="new-password"
                                attr:placeholder="At least 8 characters"
                                attr:required=true
                            />
                        </div>
                    </div>
                    <Button r#type="button" size=ButtonSize::Lg class="w-full">
                        "Create account"
                    </Button>
                </form>
                <div class=OR_DIVIDER>"or"</div>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg>
                    <GoogleBrandIcon />
                    "Continue with Google"
                </Button>
                <p class="text-muted-foreground text-center text-xs">
                    "By signing up you agree to our"
                    {" "}
                    <a href="#" class=LINK>"Terms"</a>
                    "."
                </p>
            </DialogContent>
        </Dialog>
    }
}
