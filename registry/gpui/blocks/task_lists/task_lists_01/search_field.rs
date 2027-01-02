use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{SearchIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{html, page};

use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::motion_parts::Swap;

fn clear_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

type MountedInput = CopyValue<Option<FocusHandle>>;

fn set_input_focus(input: MountedInput, focus: bool) {
    let node = input.cloned();
    let Some(node) = node else {
        return;
    };
    spawn(async move {
        page::set_focus(&node, focus);
    });
}

fn follow_slash(script: CopyValue<Option<Script>>, input: MountedInput) {
    let running = follow_slash_script();
    script.set(Some(running));
    spawn(focus_on_slash(running, input));
}

async fn focus_on_slash(script: Script, input: MountedInput) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        set_input_focus(input, true);
    }
}

fn stop_slash(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

pub struct SearchField {
    key: Key,
    value: String,
    on_change: EventHandler<String>,
    placeholder: &'static str,
    look: Look,
}

component!(SearchField);
ndekoui_gpui::default_new!(SearchField);

#[allow(dead_code)]
impl SearchField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_change: Callback::new(|_| {}),
            placeholder: "",
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_change,
            placeholder,
            look,
            ..
        } = self;

        let input = use_hook(window, cx, || CopyValue::new(None::<FocusHandle>));
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let input = input.clone();
            let script = script.clone();
            move || follow_slash(script, input)
        });
        use_drop(window, cx, move || stop_slash(script));
        let has_value = !value.is_empty();
        let handle_key_down = {
            let has_value = has_value.clone();
            let input = input.clone();
            let on_change = on_change.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                if has_value {
                    on_change.call(String::new());
                    return;
                }
                set_input_focus(input, false);
            }
        };
        let clear = {
            let input = input.clone();
            let on_change = on_change.clone();
            move |_| {
                on_change.call(String::new());
                set_input_focus(input, true);
            }
        };
        let looks = cn([Look::new().relative(), look]);
        div()
            .look(looks)
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_2p5()
                        .top_1_2()
                        .size_4()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().pl_8().pr_9())
                    .r#type("search")
                    .value(value)
                    .on_value_change(move |event| on_change.call(event))
                    .on_key_down(handle_key_down)
                    .on_mounted(move |event: FocusHandle| input.set(Some(event)))
                    .placeholder(placeholder)
                    .aria_label(placeholder),
            )
            .child(
                Swap::new()
                    .look(
                        Look::new()
                            .absolute()
                            .right_1p5()
                            .top_1_2()
                            .translate_y(relative(-0.5)),
                    )
                    .swap_key(has_value.to_string())
                    .content(move || {
                        Roots::new()
                            .when(has_value, |parent| {
                                parent.child(
                                    html::button()
                                        .look(clear_button_look())
                                        .on_click(clear.clone())
                                        .aria_label("Clear search")
                                        .child(XIcon::new().look(Look::new().size_3p5())),
                                )
                            })
                            .when(!has_value, |parent| {
                                parent.child(Kbd::new().look(Look::new().mr_0p5()).child("/"))
                            })
                    }),
            )
    }
}

pub(super) fn follow_slash_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_slash = pressed.is_bare() && pressed.is_letter("/");
            let is_wanted = is_slash && !pressed.is_typing;
            if is_wanted {
                let _ = item.send(true);
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
