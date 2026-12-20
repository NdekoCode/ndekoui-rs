use leptos::prelude::*;
use leptos::svg;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::hooks::use_agent_run::use_document_visible;

use super::data::HERO;
use super::use_gaze::use_gaze;

/// The stroke weight of the icon module, kept at the same width however
/// large the drawing is shown.
const STROKE_WIDTH: f64 = 1.75;

/// The eyes move once three tenths of the face are on screen.
const IN_VIEW_SHARE: f64 = 0.3;

const OUTLINE: &str = "stroke-foreground/70";

const PLATE: &str = "fill-card stroke-foreground/70";

const VISOR: &str = "fill-muted stroke-foreground/70";

const EYE: &str = "fill-foreground origin-center [transform-box:fill-box]";

const EYES_FOLLOW_GAZE: &str = "transition-transform duration-150 ease-out [transform:translate(calc(var(--gaze-x,0)*1px),calc(var(--gaze-y,0)*1px))]";

/// The assistant's face: a small robot whose eyes follow the pointer,
/// glance about and blink while it is on screen in a shown tab, and rest
/// under reduced motion.
#[component]
pub fn AgentFace() -> impl IntoView {
    let face = NodeRef::<svg::Svg>::new();
    let is_in_view = use_in_view(face, IN_VIEW_SHARE);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_active = Signal::derive(move || {
        let is_on_screen = is_in_view.get();
        let is_tab_shown = is_visible.get();
        let is_still = should_reduce_motion.get();
        let is_shown = is_on_screen && is_tab_shown;
        is_shown && !is_still
    });
    use_gaze(face, is_active);
    view! {
        <div class="flex flex-col items-start gap-3">
            <div class="bg-foreground/[0.04] size-32 rounded-2xl p-4 @3xl:size-40">
                <svg
                    node_ref=face
                    viewBox="0 0 96 96"
                    fill="none"
                    stroke-width=STROKE_WIDTH
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                    class="size-full **:[vector-effect:non-scaling-stroke]"
                >
                    <path d="M48 20V12" class=OUTLINE />
                    <circle cx="48" cy="9" r="3.5" class="fill-primary stroke-primary" />
                    <rect x="7" y="41" width="7" height="18" rx="3.5" class=PLATE />
                    <rect x="82" y="41" width="7" height="18" rx="3.5" class=PLATE />
                    <rect x="14" y="20" width="68" height="58" rx="20" class=PLATE />
                    <rect x="24" y="36" width="48" height="24" rx="12" class=VISOR />
                    <g class=EYES_FOLLOW_GAZE>
                        <rect data-eye="" x="38" y="42" width="6" height="12" rx="3" class=EYE />
                        <rect data-eye="" x="52" y="42" width="6" height="12" rx="3" class=EYE />
                    </g>
                    <path d="M41 68q7 4.5 14 0" class=OUTLINE />
                </svg>
            </div>
            <div class="flex flex-col">
                <p class="text-[13px] font-medium">{HERO.agent_name}</p>
                <p class="text-muted-foreground text-xs">{HERO.agent_role}</p>
            </div>
        </div>
    }
}
