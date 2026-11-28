use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    DescriptionElement, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger,
};

struct FaqItem {
    question: &'static str,
    answer: &'static str,
}

const FAQ_ITEMS: [FaqItem; 9] = [
    FaqItem {
        question: "Creating an account",
        answer: "Sign up with your work email and open the link we send you. You can also join with Google if your company uses it.",
    },
    FaqItem {
        question: "Resetting your password",
        answer: "Choose Forgot password on the sign-in page and follow the link in the email. The link works for 30 minutes.",
    },
    FaqItem {
        question: "Plans and billing",
        answer: "The Free plan covers up to 3 projects. The Team plan adds unlimited projects, guests and version history, billed per member each month.",
    },
    FaqItem {
        question: "Getting help",
        answer: "Write to support from the help menu at any time. We answer within one business day.",
    },
    FaqItem {
        question: "Keeping your data safe",
        answer: "Data is encrypted in transit and at rest. Admins can require single sign-on and see a log of every sign-in.",
    },
    FaqItem {
        question: "Supported devices",
        answer: "The web app runs in any current browser. Desktop apps exist for macOS and Windows, mobile apps for iOS and Android.",
    },
    FaqItem {
        question: "Cancelling a subscription",
        answer: "Cancel from Settings, then Billing. Your workspace stays on the paid plan until the end of the period you paid for.",
    },
    FaqItem {
        question: "Payment methods",
        answer: "We accept major credit cards, and bank transfers for yearly plans. Invoices go to the billing email every month.",
    },
    FaqItem {
        question: "Exporting your work",
        answer: "Export any project as CSV or JSON from its settings. Exports include tasks, comments and links to attachments.",
    },
];

const SCROLL_BODY: &str = "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-6 pt-6 pb-5 outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25 focus-visible:ring-inset [mask-image:linear-gradient(to_bottom,transparent,black_1.25rem,black_calc(100%_-_1.25rem),transparent)]";

fn item_of(item: &'static FaqItem) -> impl IntoView + use<> {
    view! {
        <section class="flex flex-col gap-1">
            <h3 class="text-foreground font-medium">{item.question}</h3>
            <p>{item.answer}</p>
        </section>
    }
}

/// The actions stay at the bottom while the questions scroll.
#[component]
pub fn Dialog06() -> impl IntoView {
    let faq_items = move || {
        let faq_items = FAQ_ITEMS.iter().map(item_of);
        faq_items.collect_view()
    };
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let class_2 = StoredValue::new(cn(&[&button_variants(
        ButtonVariant::Default,
        ButtonSize::Lg,
    )]));
    view! {
        <Dialog>
            <DialogTrigger class=class>"Open FAQ"</DialogTrigger>
            <DialogContent
                show_close_button=false
                animate_size=false
                class="h-[min(640px,80dvh)] overflow-hidden p-0"
                content_class="h-full gap-0"
            >
                <div tabindex=0 class=SCROLL_BODY>
                    <DialogHeader class="pr-0">
                        <DialogTitle>"Frequently asked questions"</DialogTitle>
                    </DialogHeader>
                    <DialogDescription
                        element=DescriptionElement::Div
                        class="flex flex-col gap-4 leading-relaxed"
                    >
                        {faq_items}
                    </DialogDescription>
                </div>
                <DialogFooter class="px-6 pt-4 pb-6">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Lg href="#">
                        "Contact support"
                    </Button>
                    <DialogClose class=class_2.get_value()>"Close"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
