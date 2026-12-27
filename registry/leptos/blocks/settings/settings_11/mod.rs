pub mod grid;
pub mod model;

use leptos::prelude::*;
use ndekoui_leptos::toast::{self, ToastOptions};
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

use self::grid::MatrixGrid;
use self::model::{Matrix, PRESETS, Preset};

fn preset_segments() -> Vec<Segment> {
    let presets = PRESETS.into_iter();
    let segments = presets.map(|preset| Segment::new(preset.label(), preset.label()));
    segments.collect()
}

fn body_look_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "opacity-50 transition-opacity duration-200";
    }
    "transition-opacity duration-200"
}

#[component]
fn SaveBar(matrix: RwSignal<Matrix>) -> impl IntoView {
    let save = move |_| {
        matrix.update(Matrix::save);
        toast::success("Notifications saved", ToastOptions::new());
    };
    view! {
        <div class="bg-popover hairline-ring ring-border sticky bottom-4 flex items-center gap-2 rounded-xl py-2 pr-2 pl-4 shadow-lg transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:transition-none">
            <p class="min-w-0 flex-1 truncate text-[13px] font-medium">"Changes not saved"</p>
            <Button
                variant=ButtonVariant::Ghost
                on_click=move |_| matrix.update(Matrix::discard)
            >
                "Discard"
            </Button>
            <Button on_click=save>"Save"</Button>
        </div>
    }
}

#[component]
pub fn Settings11() -> impl IntoView {
    let matrix = RwSignal::new(Matrix::new());
    let pause_id = use_id();
    let is_paused = Signal::derive(move || matrix.with(|matrix| matrix.is_paused));
    let is_changed = Memo::new(move |_| matrix.with(Matrix::is_changed));
    let preset = Signal::derive(move || matrix.with(Matrix::preset));
    let reach = move || matrix.with(Matrix::reach_text);
    let message = Signal::derive(move || matrix.with(|matrix| matrix.spoken.clone()));
    let segments = Signal::derive(preset_segments);
    let apply = move |label: String| {
        if let Some(preset) = Preset::named(&label) {
            matrix.update(|matrix| matrix.apply(preset));
        }
    };
    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full px-4 py-8">
            <div class="mx-auto flex max-w-3xl flex-col gap-5">
                <header class="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <h1 class="text-xl font-semibold">"Notifications"</h1>
                        <p class="text-muted-foreground text-[13px]">{reach}</p>
                    </div>
                    <div class="flex items-center gap-2">
                        <label for=pause_id.clone() class="text-[13px] font-medium">
                            "Pause everything"
                        </label>
                        <Switch
                            id=pause_id
                            checked=is_paused
                            on_checked_change=move |next: bool| {
                                matrix.update(|matrix| matrix.is_paused = next);
                            }
                        />
                    </div>
                </header>
                <section class="bg-card hairline-ring ring-border flex flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <Segments
                        label="Ready made choices"
                        value=preset
                        segments=segments
                        on_value_change=apply
                        class="max-w-full self-start overflow-x-auto"
                    />
                    <div class=move || body_look_of(is_paused.get())>
                        <MatrixGrid matrix=matrix />
                    </div>
                </section>
                <Show when=move || is_changed.get()>
                    <SaveBar matrix=matrix />
                </Show>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
