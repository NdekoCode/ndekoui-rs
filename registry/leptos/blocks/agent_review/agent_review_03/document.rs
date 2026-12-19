use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::data::{FIELDS, FieldId, LINE_ITEMS, LineItem, field_of};

const BOX: &str = "hairline-ring focus-visible:ring-ring -mx-1 cursor-pointer rounded-sm px-1 text-start font-medium transition-[background-color,box-shadow] duration-200 outline-none focus-visible:ring-2";

/// What every value on the page shares: the pointed field, how many fields
/// were read so far (their boxes are marked on the page), and the
/// pointer's moves.
#[derive(Clone, Copy)]
pub struct PointHandlers {
    pub active_id: Signal<Option<FieldId>>,
    pub shown: Signal<usize>,
    pub on_point: Callback<Option<FieldId>>,
    pub on_pick: Callback<FieldId>,
}

fn box_tone_of(is_active: bool, is_read: bool) -> &'static str {
    if is_active {
        return "bg-primary/15 ring-primary/60";
    }
    if is_read {
        return "bg-primary/[0.06] ring-primary/25";
    }
    "ring-transparent"
}

fn is_read_of(id: FieldId, shown: usize) -> bool {
    let mut read = FIELDS.iter().take(shown);
    read.any(|field| field.id == id)
}

/// A value on the page. It lights with its row in the list, whichever of
/// the two is pointed at.
#[component]
fn ValueBox(
    id: FieldId,
    handlers: PointHandlers,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let field = field_of(id);
    let label = format!("{}: {}", field.label, field.printed);
    let on_point = handlers.on_point;
    let on_pick = handlers.on_pick;
    let classes = move || {
        let is_active = handlers.active_id.get() == Some(id);
        let is_read = is_read_of(id, handlers.shown.get());
        let tone = box_tone_of(is_active, is_read);
        cn(&[BOX, tone, class])
    };

    view! {
        <button
            type="button"
            data-box=id.key()
            aria-label=label
            on:mouseenter=move |_| on_point.run(Some(id))
            on:mouseleave=move |_| on_point.run(None)
            on:focus=move |_| on_point.run(Some(id))
            on:blur=move |_| on_point.run(None)
            on:click=move |_| on_pick.run(id)
            class=classes
        >
            {field.printed}
        </button>
    }
}

/// The small label under a value on the scanned page.
#[component]
fn Caption(text: &'static str) -> impl IntoView {
    view! { <span class="text-muted-foreground">{text}</span> }
}

/// The order's first page: its number and date, the parties and the lines.
#[component]
fn FirstPage(handlers: PointHandlers) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-5">
            <div class="flex items-start justify-between gap-3">
                <div class="flex flex-col">
                    <span class="text-base font-semibold">"Purchase order"</span>
                    <Caption text="Tallis Studio" />
                </div>
                <div class="flex flex-col items-end">
                    <Caption text="Number" />
                    <ValueBox id=FieldId::PoNumber handlers=handlers />
                </div>
            </div>
            <div class="flex flex-col">
                <Caption text="Order date" />
                <span>
                    <ValueBox id=FieldId::OrderDate handlers=handlers />
                </span>
            </div>
            <div class="grid grid-cols-2 gap-4">
                <div class="flex flex-col">
                    <Caption text="Supplier" />
                    <span>
                        <ValueBox id=FieldId::Supplier handlers=handlers />
                    </span>
                    <span>"22 Dock Road, Rotterdam"</span>
                </div>
                <div class="flex flex-col">
                    <Caption text="Bill to" />
                    <span>
                        <ValueBox id=FieldId::BillTo handlers=handlers />
                    </span>
                    <span>"Lisbon"</span>
                </div>
            </div>
            <div class="flex flex-col">
                <Caption text="Ship to" />
                <span>"Warehouse 3, same address"</span>
            </div>
        </div>
    }
}

fn line_item_row(item: &'static LineItem) -> impl IntoView {
    view! {
        <tr class="hairline-t border-border">
            <td class="py-1.5 pe-2">{item.name}</td>
            <td class="py-1.5 text-end tabular-nums">{item.quantity}</td>
            <td class="py-1.5 text-end tabular-nums">{item.amount}</td>
        </tr>
    }
}

/// The order's second page: the total, the payment terms and the delivery date.
#[component]
fn SecondPage(handlers: PointHandlers) -> impl IntoView {
    let rows = LINE_ITEMS.iter().map(line_item_row).collect_view();

    view! {
        <div class="flex flex-col gap-5">
            <table class="w-full text-start">
                <thead>
                    <tr class="text-muted-foreground">
                        <th class="pb-1 text-start font-normal">"Item"</th>
                        <th class="w-10 pb-1 text-end font-normal">"Qty"</th>
                        <th class="w-20 pb-1 text-end font-normal">"Amount"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
            <div class="flex items-center justify-end gap-3">
                <Caption text="Total" />
                <ValueBox id=FieldId::Currency handlers=handlers />
                <ValueBox id=FieldId::Total handlers=handlers class="text-sm tabular-nums" />
            </div>
            <div class="grid grid-cols-2 gap-4">
                <div class="relative flex flex-col">
                    <Caption text="Payment terms" />
                    <span>
                        <ValueBox id=FieldId::PaymentTerms handlers=handlers />
                    </span>
                    <span
                        aria-label="Handwritten note: Net 45"
                        class="text-info-foreground absolute start-14 top-7 -rotate-6 font-medium"
                    >
                        "Net 45?"
                    </span>
                </div>
                <div class="relative flex flex-col">
                    <Caption text="Delivery date" />
                    <span>
                        <ValueBox id=FieldId::DeliveryDate handlers=handlers />
                    </span>
                    <span
                        aria-label="Stamp: Received"
                        class="text-destructive-ink/70 border-destructive-ink/50 absolute start-12 top-3 rotate-[-8deg] rounded-sm border px-1.5 py-0.5 font-semibold"
                    >
                        "Received"
                    </span>
                </div>
            </div>
        </div>
    }
}

/// The page of the purchase order the viewer shows.
#[component]
pub fn DocumentPage(page: Signal<u8>, handlers: PointHandlers) -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] min-h-[19rem] rounded-lg p-5 text-xs leading-relaxed shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <Show when=move || page.get() == 1>
                <FirstPage handlers=handlers />
            </Show>
            <Show when=move || page.get() == 2>
                <SecondPage handlers=handlers />
            </Show>
        </div>
    }
}
