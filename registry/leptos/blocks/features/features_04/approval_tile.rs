use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleDashedIcon, XIcon};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::wash::Wash;

use super::data::{APPROVAL, TILES};
use super::session::Approval;
use super::tile::Tile;

fn layer_class_of(is_active: bool) -> &'static str {
    if is_active {
        return "opacity-100 transition-opacity delay-100 duration-200 ease-(--ease-out-strong)";
    }
    "pointer-events-none opacity-0 transition-opacity duration-150"
}

#[component]
pub fn ApprovalTile(
    approval: Signal<Approval>,
    is_approve_pressed: Signal<bool>,
    #[prop(into)] on_approve: Callback<()>,
    #[prop(into)] on_decline: Callback<()>,
) -> impl IntoView {
    let is_none = move || approval.get() == Approval::None;
    let is_waiting = move || approval.get() == Approval::Waiting;
    let is_approved = move || approval.get() == Approval::Approved;
    let is_declined = move || approval.get() == Approval::Declined;
    let copy = &TILES.approval;
    let is_shown = Signal::derive(is_waiting);
    let class = Signal::derive(move || pressed_solid_of(is_approve_pressed.get()).to_string());
    let drawn_check = move || {
        is_approved().then(|| {
            view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
        })
    };
    view! {
        <Tile copy=copy>
            <Wash color="var(--warning)" is_shown=is_shown />
            <div class="grid *:col-start-1 *:row-start-1">
                <p
                    inert=move || !is_none()
                    aria-hidden=move || (!is_none()).to_string()
                    class=move || cn(&["text-muted-foreground flex items-center gap-2 text-[13px]", layer_class_of(is_none())])
                >
                    <CircleDashedIcon class="size-4 shrink-0" />
                    "Nothing is waiting for you"
                </p>
                <div
                    inert=move || !is_waiting()
                    aria-hidden=move || (!is_waiting()).to_string()
                    class=move || cn(&["bg-card dark:bg-foreground/[0.06] flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]", layer_class_of(is_waiting())])
                >
                    <div class="flex flex-col gap-1">
                        <p class="text-[13px] font-medium">{APPROVAL.title}</p>
                        <p class="text-muted-foreground text-xs text-pretty">{APPROVAL.detail}</p>
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <Button
                            size=ButtonSize::Sm
                            on_click=move |_| on_approve.run(())
                            class=class
                        >
                            "Approve"
                        </Button>
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            on_click=move |_| on_decline.run(())
                        >
                            "Decline"
                        </Button>
                    </div>
                </div>
                <p
                    inert=move || !is_approved()
                    aria-hidden=move || (!is_approved()).to_string()
                    class=move || cn(&["flex items-center gap-2 text-[13px]", layer_class_of(is_approved())])
                >
                    {drawn_check}
                    "Approved, 38 matches posted"
                </p>
                <p
                    inert=move || !is_declined()
                    aria-hidden=move || (!is_declined()).to_string()
                    class=move || cn(&["text-muted-foreground flex items-center gap-2 text-[13px]", layer_class_of(is_declined())])
                >
                    <XIcon class="size-4 shrink-0" />
                    "Declined, the step was skipped"
                </p>
            </div>
        </Tile>
    }
}
