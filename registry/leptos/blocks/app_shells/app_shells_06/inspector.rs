use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowDownIcon, ArrowUpIcon, MousePointerClickIcon, Trash2Icon};
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::field::Field;
use crate::components::ui::label::Label;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{Sidebar, SidebarContent, SidebarHeader, SidebarSide};
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::model::{ALIGNS, Editor, Layer, SCALES, align_named, scale_named};

fn scale_segments() -> Vec<Segment> {
    let scales = SCALES.iter();
    let segments = scales.map(|scale| Segment::new(scale.label(), scale.label()));
    segments.collect()
}

fn align_segments() -> Vec<Segment> {
    let aligns = ALIGNS.iter();
    let segments = aligns.map(|align| Segment::new(align.label(), align.label()));
    segments.collect()
}

fn text_of(layer: Option<Layer>) -> String {
    layer.map(|layer| layer.text).unwrap_or_default()
}

fn scale_of(layer: Option<Layer>) -> String {
    let label = layer.map(|layer| layer.scale.label());
    label.unwrap_or_default().to_string()
}

fn align_of(layer: Option<Layer>) -> String {
    let label = layer.map(|layer| layer.align.label());
    label.unwrap_or_default().to_string()
}

#[component]
fn LayerForm(layer: Memo<Option<Layer>>, editor: RwSignal<Editor>) -> impl IntoView {
    let switch_id = use_id();
    let words_id = use_id();
    let words_label_for = words_id.clone();
    let text = Signal::derive(move || text_of(layer.get()));
    let scale = Signal::derive(move || scale_of(layer.get()));
    let align = Signal::derive(move || align_of(layer.get()));
    let is_visible =
        Signal::derive(move || layer.with(|layer| layer.as_ref().is_some_and(|it| it.is_visible)));
    let cannot_move_up = Signal::derive(move || !editor.with(Editor::can_move_up));
    let cannot_move_down = Signal::derive(move || !editor.with(Editor::can_move_down));
    let scales = Signal::derive(scale_segments);
    let aligns = Signal::derive(align_segments);
    let change_scale = move |label: String| {
        editor.update(|editor| editor.change_scale(scale_named(&label)));
    };
    let change_align = move |label: String| {
        editor.update(|editor| editor.change_align(align_named(&label)));
    };
    let toggle_visible = move |_: bool| {
        let Some(layer) = layer.get_untracked() else {
            return;
        };
        editor.update(|editor| editor.toggle_visible(layer.id));
    };
    view! {
        <div class="flex flex-col gap-5 px-4 pb-4">
            <Field class="gap-0">
                <Label class="mb-1.5" attr:r#for=words_label_for>"Words on screen"</Label>
                <Textarea
                    value=text
                    attr:id=words_id
                    attr:rows="3"
                    on_value_change=move |text: String| {
                        editor.update(|editor| editor.change_text(text));
                    }
                />
            </Field>
            <div class="flex flex-col gap-1.5">
                <p class="text-[13px] font-medium">"Size"</p>
                <Segments label="Size" value=scale segments=scales on_value_change=change_scale />
            </div>
            <div class="flex flex-col gap-1.5">
                <p class="text-[13px] font-medium">"Alignment"</p>
                <Segments
                    label="Alignment"
                    value=align
                    segments=aligns
                    on_value_change=change_align
                />
            </div>
            <div class="flex items-center justify-between gap-3">
                <label for=switch_id.clone() class="text-[13px] font-medium">
                    "Shown on screen"
                </label>
                <Switch id=switch_id checked=is_visible on_checked_change=toggle_visible />
            </div>
            <div class="flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    disabled=cannot_move_up
                    attr:aria-label="Move the layer up"
                    on_click=move |_| editor.update(Editor::move_up)
                >
                    <ArrowUpIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    disabled=cannot_move_down
                    attr:aria-label="Move the layer down"
                    on_click=move |_| editor.update(Editor::move_down)
                >
                    <ArrowDownIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="text-destructive-ink ml-auto"
                    on_click=move |_| editor.update(Editor::remove)
                >
                    <Trash2Icon />
                    "Remove layer"
                </Button>
            </div>
        </div>
    }
}

#[component]
pub fn Inspector(editor: RwSignal<Editor>) -> impl IntoView {
    let layer = Memo::new(move |_| editor.with(Editor::layer));
    let has_layer = Memo::new(move |_| layer.with(Option::is_some));
    let empty = move || {
        view! {
            <EmptyState
                icon=|| view! { <MousePointerClickIcon /> }
                title="No layer selected"
                description="Pick a layer on the screen to change it here."
            />
        }
    };
    view! {
        <Sidebar side=SidebarSide::Right label="Inspector" width="17rem">
            <SidebarHeader>
                <p class="flex h-8 items-center px-2 text-sm font-semibold">"Inspector"</p>
            </SidebarHeader>
            <SidebarContent>
                <Show when=move || has_layer.get() fallback=empty>
                    <LayerForm layer=layer editor=editor />
                </Show>
            </SidebarContent>
        </Sidebar>
    }
}
