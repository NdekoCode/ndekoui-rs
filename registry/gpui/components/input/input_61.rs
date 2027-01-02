use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::TriangleAlertIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

fn line_look() -> Look {
    Look::new().flex().h_5().items_center().gap_1p5()
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LINE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LINE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LINE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

fn line_tone_of(shows_warning: bool) -> Look {
    if shows_warning {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new()
}

fn status_of(shows_warning: bool) -> &'static str {
    if shows_warning {
        return "Caps Lock is on";
    }
    ""
}

#[derive(Clone)]
struct CapsLockWatch {
    script: Script,
}

impl CapsLockWatch {
    fn start() -> Self {
        let script = watch_caps_lock_script();
        Self { script }
    }

    async fn next(&mut self) -> Option<bool> {
        let received = self.script.recv::<bool>().await;
        received.ok()
    }
}

impl Drop for CapsLockWatch {
    fn drop(&mut self) {
        let _ = self.script.send(false);
    }
}

fn hint_line_of(shows_warning: bool) -> Roots {
    if shows_warning {
        return Roots::new()
            .child(TriangleAlertIcon::new().look(Look::new().size_3p5()))
            .child(Kbd::new().child("Caps Lock"))
            .child("is on");
    }
    Roots::new().child("Use 12 or more characters")
}

pub struct Input61 {
    key: Key,
}

component!(Input61);
ndekoui_gpui::default_new!(Input61);

#[allow(dead_code)]
impl Input61 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input61 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_caps_lock_on = use_signal(window, cx, || false);
        let is_focused = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let line_motion = line_variants_of(should_reduce_motion());
        let is_on = is_caps_lock_on();
        let has_focus = is_focused();
        let shows_warning = is_on && has_focus;
        let swap = use_swap(window, cx, &shows_warning, |shows_warning: &bool| {
            *shows_warning
        });
        let rows = swap.rows();
        use_effect(window, cx, move || {
            spawn({
                let is_caps_lock_on = is_caps_lock_on.clone();
                async move {
                    let mut watch = CapsLockWatch::start();
                    while let Some(is_on) = watch.next().await {
                        is_caps_lock_on.set(is_on);
                    }
                }
            });
        });
        let mark_focused = {
            let is_focused = is_focused.clone();
            move |_| is_focused.set(true)
        };
        let mark_blurred = move |_| is_focused.set(false);
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Password"))
            .child(
                Input::new()
                    .r#type("password")
                    .placeholder("Enter your password")
                    .on_focus(mark_focused)
                    .on_blur(mark_blurred),
            )
            .child(
                FieldDescription::new()
                    .look(Look::new().relative().flex())
                    .children(rows.into_iter().map(|row| {
                        LineRow::new(row.presence, line_motion)
                            .key(row.key.to_string())
                            .shows_warning(row.item)
                    })),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .child(status_of(shows_warning)),
            )
    }
}

struct LineRow {
    key: Key,
    shows_warning: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LineRow);

impl LineRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            shows_warning: false,
            presence,
            motion,
        }
    }

    pub fn shows_warning(mut self, shows_warning: bool) -> Self {
        self.shows_warning = shows_warning;
        self
    }
}

impl RenderOnce for LineRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shows_warning,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let look = cn([line_look(), line_tone_of(shows_warning)]);
        div()
            .look(cn([look, presence.look()]))
            .children(hint_line_of(shows_warning))
            .carried(presence)
    }
}

fn watch_caps_lock_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let _ = item.send(pressed.is_caps_on);
            false
        });
        let _ = item.recv::<()>().await;
    })
}
