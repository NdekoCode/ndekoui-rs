use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, InfoIcon, LoaderIcon, TriangleAlertIcon, XIcon};

const BEZEL: &str = "bg-popover dark:bg-foreground/[0.06] inline-flex shrink-0 rounded-full";

const DISC: &str = "flex size-full animate-orb-arrive items-center justify-center rounded-full text-[color-mix(in_oklab,var(--orb)_12%,white)] bg-[radial-gradient(circle_at_50%_18%,color-mix(in_oklab,var(--orb)_62%,white),var(--orb)_58%,color-mix(in_oklab,var(--orb)_82%,black))] shadow-[inset_0_1px_0_rgb(255_255_255/0.35),inset_0_-1px_1px_rgb(0_0_0/0.12)]";

/// The kind of message an orb marks, which gives it its colour and its
/// glyph.
#[allow(dead_code, reason = "an app uses only some of the tones")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusOrbTone {
    Success,
    Error,
    Warning,
    Info,
    Loading,
    Neutral,
    Brand,
}

impl StatusOrbTone {
    /// The colour of the tone, as the value of `--orb`.
    pub fn color(self) -> &'static str {
        match self {
            Self::Success => "var(--success)",
            Self::Error => "var(--destructive)",
            Self::Warning => "var(--warning)",
            Self::Info => "var(--info)",
            Self::Loading => "var(--primary)",
            Self::Neutral => "var(--muted-foreground)",
            Self::Brand => "var(--primary)",
        }
    }
}

/// The size of an orb: `Md` for a notice or a confirmation, `Sm` for a
/// toast or a row.
#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusOrbSize {
    #[default]
    Md,
    Sm,
}

impl StatusOrbSize {
    /// The classes of the bezel: its square, its padding and its rings.
    pub fn bezel_class(self) -> &'static str {
        match self {
            Self::Md => {
                "size-8 p-[3px] shadow-[0_0_0_var(--hairline)_var(--border),0_0_0_4px_color-mix(in_oklab,var(--orb)_10%,transparent),0_0_0_8px_color-mix(in_oklab,var(--orb)_5%,transparent),0_1px_2px_rgb(0_0_0/0.08),0_3px_8px_-2px_color-mix(in_oklab,var(--orb)_45%,transparent)]"
            }
            Self::Sm => {
                "size-6 p-0.5 shadow-[0_0_0_var(--hairline)_var(--border),0_1px_2px_rgb(0_0_0/0.08),0_3px_8px_-2px_color-mix(in_oklab,var(--orb)_45%,transparent)]"
            }
        }
    }

    /// The classes that size the glyph.
    pub fn glyph_class(self) -> &'static str {
        match self {
            Self::Md => "[&_svg]:size-3.5",
            Self::Sm => "[&_svg]:size-3",
        }
    }
}

/// The glyph a tone draws when the caller gives none.
fn default_glyph_of(tone: StatusOrbTone) -> AnyView {
    match tone {
        StatusOrbTone::Success => view! { <CheckIcon stroke_width=2.5 /> }.into_any(),
        StatusOrbTone::Error => view! { <XIcon stroke_width=2.5 /> }.into_any(),
        StatusOrbTone::Warning => view! { <TriangleAlertIcon stroke_width=2.25 /> }.into_any(),
        StatusOrbTone::Loading => {
            view! { <LoaderIcon stroke_width=2.25 class="animate-spin" /> }.into_any()
        }
        StatusOrbTone::Info | StatusOrbTone::Neutral | StatusOrbTone::Brand => {
            view! { <InfoIcon stroke_width=2.25 /> }.into_any()
        }
    }
}

/// The caller's glyph, or the tone's own.
fn content_of(glyph: Option<&ViewFn>, tone: StatusOrbTone) -> AnyView {
    let Some(glyph) = glyph else {
        return default_glyph_of(tone);
    };
    glyph.run()
}

/// The colour of the tone, then the caller's own style, which can still
/// override it.
fn orb_style_of(tone: StatusOrbTone, style: Option<String>) -> String {
    let color = tone.color();
    let Some(style) = style else {
        return format!("--orb:{color}");
    };
    format!("--orb:{color};{style}")
}

/// The mark of a message's kind, in toasts, notices and confirmations. It
/// arrives out of focus and settles when it mounts, and again when its tone
/// changes. Its other attributes reach the outer `<span>` through `attr:`.
#[component]
pub fn StatusOrb(
    #[prop(into)] tone: Signal<StatusOrbTone>,
    /// The glyph to draw in place of the tone's own, such as
    /// `glyph=|| view! { <Trash2Icon stroke_width=2.25 /> }`.
    #[prop(into, optional)]
    glyph: Option<ViewFn>,
    #[prop(into, optional)] size: Signal<StatusOrbSize>,
    /// Your own inline style, written after `--orb`, so it can override it.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let orb_style = move || {
        let chosen_tone = tone.get();
        let caller_style = style.get();
        orb_style_of(chosen_tone, caller_style)
    };
    let classes = move || {
        let chosen_size = size.get();
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[BEZEL, chosen_size.bezel_class(), &caller_classes])
    };
    let disc_classes = move || {
        let chosen_size = size.get();
        cn(&[DISC, chosen_size.glyph_class()])
    };
    let disc_of = move |disc_tone: StatusOrbTone| {
        let content = content_of(glyph.as_ref(), disc_tone);
        view! { <span class=disc_classes>{content}</span> }
    };

    // The disc is keyed by its tone: a new tone draws a new disc, so its
    // arrival plays again, as the disc's `key` makes it in ndekoui.
    view! {
        <span data-slot="status-orb" aria-hidden="true" style=orb_style class=classes>
            <For each=move || [tone.get()] key=|disc_tone| *disc_tone children=disc_of />
        </span>
    }
}
