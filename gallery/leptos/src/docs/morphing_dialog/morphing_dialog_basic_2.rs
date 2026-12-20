//! A book's row that grows into its long description.

use leptos::prelude::*;
use ndekoui_leptos::motion::{SpringOptions, Transition};

use crate::components::core::morphing_dialog::{
    MorphingDialog, MorphingDialogClose, MorphingDialogContainer, MorphingDialogContent,
    MorphingDialogImage, MorphingDialogSubtitle, MorphingDialogTitle, MorphingDialogTrigger,
};
use crate::components::ui::scroll_area::ScrollArea;

const COVER_ALT: &str =
    "Cover of The Quiet Mile: a round sun above two title bars, in flat shapes.";

/// The cover, as an encoded SVG.
const COVER_IMAGE: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D'http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg'%20viewBox%3D'0%200%20200%20300'%3E%3Crect%20width%3D'200'%20height%3D'300'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.14'%2F%3E%3Ccircle%20cx%3D'100'%20cy%3D'118'%20r%3D'42'%20fill%3D'hsl(239%2084%25%2067%25)'%2F%3E%3Crect%20x%3D'40'%20y%3D'206'%20width%3D'120'%20height%3D'12'%20rx%3D'6'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.8'%2F%3E%3Crect%20x%3D'60'%20y%3D'230'%20width%3D'80'%20height%3D'8'%20rx%3D'4'%20fill%3D'hsl(239%2084%25%2067%25)'%20fill-opacity%3D'0.5'%2F%3E%3C%2Fsvg%3E";

const TRANSITION: Transition = Transition::Spring(SpringOptions::physical(200.0, 24.0, 1.0));

#[component]
pub fn MorphingDialogBasicTwo() -> impl IntoView {
    view! {
        <MorphingDialog transition=Signal::stored(TRANSITION)>
            <MorphingDialogTrigger
                style="border-radius:10px"
                class="hairline-ring ring-border bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <div class="flex items-center space-x-3 p-3">
                    <MorphingDialogImage
                        src=COVER_IMAGE
                        alt=COVER_ALT
                        class="h-8 w-8 object-cover object-top"
                        style="border-radius:6px"
                    />
                    <div class="flex flex-col items-start justify-center space-y-0">
                        <MorphingDialogTitle class="text-foreground text-[10px] font-medium sm:text-xs">
                            "The Quiet Mile"
                        </MorphingDialogTitle>
                        <MorphingDialogSubtitle class="text-muted-foreground text-[10px] sm:text-xs">
                            "Ama Mensah"
                        </MorphingDialogSubtitle>
                    </div>
                </div>
            </MorphingDialogTrigger>
            <MorphingDialogContainer>
                <MorphingDialogContent
                    style="border-radius:18px"
                    class="hairline-ring ring-border bg-card relative h-auto w-[500px] shadow-xl shadow-black/8"
                >
                    <ScrollArea class="h-[90vh]">
                        <Story />
                    </ScrollArea>
                    <MorphingDialogClose class="text-muted-foreground" />
                </MorphingDialogContent>
            </MorphingDialogContainer>
        </MorphingDialog>
    }
}

#[component]
fn Story() -> impl IntoView {
    view! {
        <div class="relative p-6">
            <div class="flex justify-center py-10">
                <MorphingDialogImage src=COVER_IMAGE alt=COVER_ALT class="h-auto w-[200px]" />
            </div>
            <div>
                <MorphingDialogTitle class="text-foreground">"The Quiet Mile"</MorphingDialogTitle>
                <MorphingDialogSubtitle class="text-muted-foreground font-light">
                    "Ama Mensah"
                </MorphingDialogSubtitle>
                <div class="text-muted-foreground mt-4 space-y-3 text-sm">
                    <p>
                        "Ama Mensah started running at thirty-four, the week she closed the bakery she had kept for nine years. She wanted one hour a day that belonged to nobody else, and a pair of shoes was the cheapest way to get it."
                    </p>
                    <p>
                        "The Quiet Mile follows the eighteen months between that first lap of the park and her first marathon in Accra. It is part training log, part notebook: the routes she kept, the injuries she ignored, the friends who joined her at six in the morning and the ones who stopped answering."
                    </p>
                    <p>
                        "It is a short, plain book about patience. Readers who have never run will find a story about starting over; runners will recognise every blister."
                    </p>
                </div>
            </div>
        </div>
    }
}
