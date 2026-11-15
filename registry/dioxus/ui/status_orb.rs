use dioxus::dioxus_core::AttributeValue;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, InfoIcon, LoaderIcon, TriangleAlertIcon, XIcon};

const BEZEL: &str = "bg-popover dark:bg-foreground/[0.06] inline-flex shrink-0 rounded-full";

const DISC: &str = "flex size-full animate-orb-arrive items-center justify-center rounded-full text-[color-mix(in_oklab,var(--orb)_12%,white)] bg-[radial-gradient(circle_at_50%_18%,color-mix(in_oklab,var(--orb)_62%,white),var(--orb)_58%,color-mix(in_oklab,var(--orb)_82%,black))] shadow-[inset_0_1px_0_rgb(255_255_255/0.35),inset_0_-1px_1px_rgb(0_0_0/0.12)]";

/// The name of the inline style attribute.
const STYLE: &str = "style";

/// The kind of message an orb marks, which gives it its colour and its
/// glyph.
#[allow(dead_code, reason = "an app uses only some of the tones")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
fn default_glyph_of(tone: StatusOrbTone) -> Element {
    match tone {
        StatusOrbTone::Success => rsx! {
            CheckIcon { stroke_width: 2.5 }
        },
        StatusOrbTone::Error => rsx! {
            XIcon { stroke_width: 2.5 }
        },
        StatusOrbTone::Warning => rsx! {
            TriangleAlertIcon { stroke_width: 2.25 }
        },
        StatusOrbTone::Loading => rsx! {
            LoaderIcon { stroke_width: 2.25, class: "animate-spin" }
        },
        StatusOrbTone::Info | StatusOrbTone::Neutral | StatusOrbTone::Brand => rsx! {
            InfoIcon { stroke_width: 2.25 }
        },
    }
}

/// The caller's glyph, or the tone's own.
fn content_of(glyph: Option<Element>, tone: StatusOrbTone) -> Element {
    let Some(glyph) = glyph else {
        return default_glyph_of(tone);
    };
    glyph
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

/// Whether the attribute is the inline `style` itself, not one CSS
/// property.
fn is_inline_style(attribute: &Attribute) -> bool {
    let is_named_style = attribute.name == STYLE;
    let has_no_namespace = attribute.namespace.is_none();
    is_named_style && has_no_namespace
}

/// The caller's inline style, taken out of the other attributes.
fn split_style(attributes: Vec<Attribute>) -> (Option<String>, Vec<Attribute>) {
    let mut style = None;
    let mut others = Vec::new();
    for attribute in attributes {
        let is_style = is_inline_style(&attribute);
        if !is_style {
            others.push(attribute);
            continue;
        }
        if let AttributeValue::Text(text) = attribute.value {
            style = Some(text);
        }
    }
    (style, others)
}

/// The mark of a message's kind, in toasts, notices and confirmations. It
/// arrives out of focus and settles when it mounts, and again when its tone
/// changes. Its other attributes reach the outer `<span>` through
/// `attributes`, and its `style` comes after `--orb`, so it can override it.
#[component]
pub fn StatusOrb(
    tone: StatusOrbTone,
    /// The glyph to draw in place of the tone's own, such as
    /// `glyph: rsx! { Trash2Icon { stroke_width: 2.25 } }`.
    glyph: Option<Element>,
    #[props(default)] size: StatusOrbSize,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let (caller_style, others) = split_style(attributes);
    let orb_style = orb_style_of(tone, caller_style);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[BEZEL, size.bezel_class(), &caller_classes]);
    let disc_classes = cn(&[DISC, size.glyph_class()]);
    let content = content_of(glyph, tone);

    rsx! {
        span {
            "data-slot": "status-orb",
            "aria-hidden": "true",
            style: orb_style,
            class: classes,
            ..others,
            // The disc is keyed by its tone: a new tone draws a new disc, so its
            // arrival plays again, as the disc's `key` makes it in ndekoui.
            for disc_tone in [tone] {
                span { key: "{disc_tone:?}", class: disc_classes.clone(), {content.clone()} }
            }
        }
    }
}
