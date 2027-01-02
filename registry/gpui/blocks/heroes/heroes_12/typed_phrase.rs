use ndekoui_gpui::html;
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::prelude::*;

use super::data::PHRASES;

fn caret_look(is_live: bool) -> Look {
    let caret = Look::new()
        .absolute()
        .left_0()
        .rounded_full()
        .using(|look, vars| {
            let ink = theme().primary_ink;
            look.bg(ink)
                .top(vars.em(0.14))
                .h(vars.em(0.9))
                .w(vars.em(0.06))
        });
    if is_live {
        return caret.animate(Animation::Pulse);
    }
    caret
}

/// A place without width: what is written after it does not move.
fn caret(is_live: bool) -> impl IntoElement {
    div()
        .look(Look::new().relative().w_0().h_full())
        .child(div().look(caret_look(is_live)))
}

/// The phrase takes all its room from the first letter, so that no line jumps while it is typed.
fn phrase_line(phrase: &str, typed_length: usize, caret_state: Option<bool>) -> Boxed {
    let mut line = html::inline();
    let mut start = 0;
    let length = phrase.len();
    for word in phrase.split_inclusive(' ') {
        let end = start + word.len();
        let shown_end = typed_length.clamp(start, end);
        let (shown, hidden) = word.split_at(shown_end - start);
        let is_last = end == length;
        let is_within = typed_length >= start && typed_length < end;
        let is_at_end = is_last && typed_length >= end;
        let has_caret = is_within || is_at_end;
        let own_caret = caret_state.filter(|_| has_caret);
        line = line.child(
            div()
                .look(Look::new().relative().flex())
                .child(div().child(shown.to_string()))
                .children(own_caret.map(caret))
                .child(
                    div()
                        .look(Look::new().invisible())
                        .child(hidden.to_string()),
                ),
        );
        start = end;
    }
    line
}

pub struct TypedPhrase {
    key: Key,
    phrase: &'static str,
    typed: String,
    has_caret: bool,
    is_live: bool,
}

component!(TypedPhrase);

impl TypedPhrase {
    #[track_caller]
    pub fn new(phrase: &'static str, typed: String) -> Self {
        Self {
            key: Key::here(),
            phrase,
            typed,
            has_caret: false,
            is_live: false,
        }
    }

    pub fn has_caret(mut self, has_caret: bool) -> Self {
        self.has_caret = has_caret;
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }
}

impl RenderOnce for TypedPhrase {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let cell = Look::new().col_start(1).row_start(1);
        let caret_state = self.has_caret.then_some(self.is_live);
        let candidates = PHRASES.map(|candidate| {
            div()
                .id(candidate)
                .look(cell.clone())
                .child(phrase_line(candidate, 0, None))
        });
        let shown = phrase_line(self.phrase, self.typed.len(), caret_state);
        let grid = Look::new()
            .text_color(theme().primary_ink)
            .grid()
            .grid_cols(1);
        div()
            .look(grid)
            .data("aria-hidden", true)
            .children(candidates)
            .child(div().look(cell).child(shown))
    }
}
