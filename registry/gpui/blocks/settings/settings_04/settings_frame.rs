use gpui::Empty;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_entering_presence_list, use_presence,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::{INSTANT, SPRING, row_presence_of};

pub fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn error_text_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .pt_0p5()
        .text_xs()
        .line_height(rems(1.0))
}

const PUSHED: Target = Target {
    x: Some(4.0),
    ..Target::NONE
};

const IN_PLACE: Target = Target {
    x: Some(0.0),
    ..Target::NONE
};

const NUDGE: PresenceMotion = PresenceMotion {
    initial: PUSHED,
    animate: IN_PLACE,
    exit: IN_PLACE,
    transition: SPRING,
    delay: 0.0,
    exit_transition: INSTANT,
    exit_delay: 0.0,
};

const STILL: PresenceMotion = PresenceMotion {
    initial: IN_PLACE,
    animate: IN_PLACE,
    exit: IN_PLACE,
    transition: INSTANT,
    delay: 0.0,
    exit_transition: INSTANT,
    exit_delay: 0.0,
};

fn nudge_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL;
    }
    NUDGE
}

pub struct SettingsFrame {
    key: Key,
    probes: Vec<AnyElement>,
    title: &'static str,
    line: String,
    aside: AnyElement,
    children: Vec<AnyElement>,
}

component!(SettingsFrame);
ndekoui_gpui::default_new!(SettingsFrame);

#[allow(dead_code)]
impl SettingsFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            probes: Vec::new(),
            title: "",
            line: String::new(),
            aside: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    /// What measures or watches the element for its caller.
    pub fn probe(mut self, probe: impl IntoElement) -> Self {
        self.probes.push(probe.into_any_element());
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = aside.into_any_element();
        self
    }
}

impl ParentElement for SettingsFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            probes,
            title,
            line,
            aside,
            children,
            ..
        } = self;

        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_8()
                            .px_4()
                            .py_8()
                            .at_container(px(672.0), |look| look.px_6().py_10()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_start()
                                    .gap_x_3()
                                    .gap_y_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .flex_basis(rems(16.0))
                                            .flex_col()
                                            .gap_1(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(px(576.0), |look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(line),
                                    ),
                            )
                            .child(aside),
                    )
                    .children(children),
            )
            .children(probes)
    }
}

pub struct SettingsSection {
    key: Key,
    title: &'static str,
    line: AnyElement,
    action: AnyElement,
    children: Vec<AnyElement>,
}

component!(SettingsSection);
ndekoui_gpui::default_new!(SettingsSection);

#[allow(dead_code)]
impl SettingsSection {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: Empty.into_any_element(),
            action: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl IntoElement) -> Self {
        self.line = line.into_any_element();
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = action.into_any_element();
        self
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            action,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(line),
                            ),
                    )
                    .child(action),
            )
            .children(children)
    }
}

#[allow(dead_code)]
struct NudgedText {
    key: Key,
    id: String,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(NudgedText);

#[allow(dead_code)]
impl NudgedText {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for NudgedText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([error_text_look(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}

struct NudgedLine {
    key: Key,
    id: String,
    text: String,
    attempts: u32,
}

roots!(NudgedLine);

impl NudgedLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            text: String::new(),
            attempts: 0,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }
}

impl RenderRoots for NudgedLine {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            id, text, attempts, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = nudge_of(should_reduce_motion());
        let tries = [attempts];
        let lines = use_entering_presence_list(
            window,
            cx,
            &tries,
            |count: &u32| *count,
            PresenceMode::PopLayout,
        );
        let rows = lines.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            NudgedText::new(row.presence, motion)
                .key(row.key.to_string())
                .id(id.clone())
                .text(text.clone())
        }))
    }
}

pub struct ErrorLine {
    key: Key,
    id: String,
    error: Option<String>,
    attempts: u32,
}

component!(ErrorLine);
ndekoui_gpui::default_new!(ErrorLine);

#[allow(dead_code)]
impl ErrorLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            error: None,
            attempts: 0,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }
}

impl RenderOnce for ErrorLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            error,
            attempts,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let has_error = error.is_some();
        let presence = use_presence(window, cx, has_error, motion);
        let kept_error = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(text) = error {
            kept_error.set(text);
        }
        let shown_error = kept_error.cloned();
        if presence.is_mounted() {
            div()
                .look(cn([Look::new().overflow_hidden(), presence.look()]))
                .children(
                    NudgedLine::new()
                        .id(id)
                        .text(shown_error)
                        .attempts(attempts)
                        .roots(window, cx),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
