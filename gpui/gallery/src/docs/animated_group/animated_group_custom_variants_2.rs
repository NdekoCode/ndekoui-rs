use ndekoui_gpui::motion::Transition;
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_group::{
    AnimatedGroup, AnimatedGroupLook, AnimatedGroupVariant, AnimatedGroupVariants,
};

#[derive(Clone)]
struct Wordmark {
    name: &'static str,
    mark: fn() -> Look,
    is_doubled: bool,
}

const WORDMARKS: [Wordmark; 4] = [
    Wordmark {
        name: "Halden",
        mark: || {
            Look::new()
                .size_4()
                .rounded_full()
                .using(|look, vars| look.bg(vars.current()))
        },
        is_doubled: false,
    },
    Wordmark {
        name: "Quillstone",
        mark: || {
            Look::new()
                .size_4()
                .rounded(px(3.0))
                .using(|look, vars| look.bg(vars.current()))
        },
        is_doubled: false,
    },
    Wordmark {
        name: "Tidewell",
        mark: || {
            Look::new()
                .h_4()
                .w(px(3.0))
                .rounded_full()
                .using(|look, vars| look.bg(vars.current()))
        },
        is_doubled: true,
    },
    Wordmark {
        name: "Ashgrove",
        mark: || {
            Look::new()
                .size_4()
                .rounded_full()
                .using(|look, vars| look.ring(theme().hairline, vars.current()))
        },
        is_doubled: false,
    },
];

const FALL: AnimatedGroupVariants = AnimatedGroupVariants {
    container: Some(AnimatedGroupVariant::NONE),
    item: Some(AnimatedGroupVariant {
        hidden: AnimatedGroupLook {
            opacity: Some(0.0),
            blur: Some(12.0),
            y: Some(-60.0),
            rotate_x: Some(90.0),
            ..AnimatedGroupLook::NONE
        },
        visible: AnimatedGroupLook {
            opacity: Some(1.0),
            blur: Some(0.0),
            y: Some(0.0),
            rotate_x: Some(0.0),
            ..AnimatedGroupLook::NONE
        },
        transition: Some(Transition::spring(1.0, 0.3)),
    }),
    stagger_children: Some(0.05),
};

fn wordmark_view(wordmark: &Wordmark) -> AnyElement {
    let mark = (wordmark.mark)();
    div()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .flex()
                .items_center()
                .justify_center()
                .gap_2(),
        )
        .child(
            div()
                .look(Look::new().flex().items_center().gap(px(3.0)))
                .child(div().look(mark.clone()))
                .when(wordmark.is_doubled, |parent| parent.child(div().look(mark))),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_lg()
                        .line_height(rems(1.75))
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(wordmark.name),
        )
        .into_any_element()
}

pub struct AnimatedGroupCustomVariants2 {
    key: Key,
}

component!(AnimatedGroupCustomVariants2);
ndekoui_gpui::default_new!(AnimatedGroupCustomVariants2);

#[allow(dead_code)]
impl AnimatedGroupCustomVariants2 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedGroupCustomVariants2 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let wordmarks: Vec<AnyElement> = WORDMARKS.iter().map(wordmark_view).collect();
        AnimatedGroup::new()
            .look(
                Look::new()
                    .grid()
                    .h_full()
                    .grid_cols(2)
                    .gap_8()
                    .p_12()
                    .md(|look| look.grid_cols(3))
                    .lg(|look| look.grid_cols(4)),
            )
            .variants(FALL)
            .items(wordmarks)
    }
}
