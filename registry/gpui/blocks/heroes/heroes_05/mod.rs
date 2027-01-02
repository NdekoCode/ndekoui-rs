pub mod data;
pub mod product_view;
pub mod tilt_frame;

use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{html, page};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::HERO;
use self::product_view::ProductView;
use self::tilt_frame::TiltFrame;

const CLOSE: &str = "close";

fn scroll_mark_of(has_mounted: bool, mark: &str) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(mark.to_string())
}

fn close(script: CopyValue<Option<Script>>) {
    let stored = script.try_peek();
    let Ok(stored) = stored else {
        return;
    };
    let Some(opened) = *stored else {
        return;
    };
    let _ = opened.send(CLOSE);
}

async fn listen(progress: Signal<f64>, script: Script) {
    let progress = progress;
    loop {
        let received = script.recv::<f64>().await;
        let Ok(next) = received else {
            return;
        };
        let _ = progress.try_write().map(|mut current| *current = next);
    }
}

pub struct Heroes05 {
    key: Key,
}

component!(Heroes05);
ndekoui_gpui::default_new!(Heroes05);

#[allow(dead_code)]
impl Heroes05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let mark = use_signal(window, cx, || id);
        let is_mounted = use_signal(window, cx, || false);
        let progress = use_signal(window, cx, || 0.0_f64);
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let is_mounted = is_mounted.clone();
            let mark = mark.clone();
            let progress = progress.clone();
            let script = script.clone();
            move || {
                let has_mounted = is_mounted();
                if !has_mounted {
                    return;
                }
                let is_open = script.peek().is_some();
                if is_open {
                    return;
                }
                let current = mark.peek().clone();
                let opened = follow_scroll_script(&current);
                let stored = script;
                stored.set(Some(opened));
                spawn(listen(progress, opened));
            }
        });
        use_drop(window, cx, move || close(script));
        let scroll_mark = scroll_mark_of(is_mounted(), &mark.read());
        html::tag()
            .look(Look::new().container().overflow_x_clip())
            .when_some(scroll_mark, |parent, mark| {
                parent.data(format!("ndekoui-scroll={}", mark), true)
            })
            .on_mounted(move |_| is_mounted.set(true))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .items_center()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .max_w(rems(48.0))
                                    .flex_col()
                                    .items_center()
                                    .gap_5()
                                    .text_center(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(HERO.eyebrow),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(rems(2.25))
                                            .line_height(rems(2.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_size(rems(3.0)).line_height(relative(1.0))
                                            }),
                                    )
                                    .child(HERO.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .max_w(rems(36.0))
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(HERO.description),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .justify_center()
                                            .gap_2()
                                            .pt_1(),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Lg)
                                            .href("#")
                                            .child(HERO.primary_action)
                                            .child(ArrowRightIcon::new()),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Lg)
                                            .variant(ButtonVariant::Outline)
                                            .href("#")
                                            .child(HERO.secondary_action),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_12()
                                    .w_full()
                                    .max_w(rems(64.0))
                                    .at_container(px(672.0), |look| look.mt_16()),
                            )
                            .child(TiltFrame::new(progress).child(ProductView::new())),
                    ),
            )
    }
}

const FULL_AFTER_PX: f64 = 240.0;

fn follow_scroll_script(mark: &str) -> Script {
    let name = format!("ndekoui-scroll={mark}");
    Script::run(|item| async move {
        let _following = page::follow_place(&name, move |place| {
            let scrolled = -f64::from(place.top()) / FULL_AFTER_PX;
            let _ = item.send(scrolled.clamp(0.0, 1.0));
        });
        let _ = item.recv::<String>().await;
    })
}
