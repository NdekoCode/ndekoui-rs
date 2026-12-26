pub mod data;
pub mod product_view;
pub mod tilt_frame;

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::HERO;
use self::product_view::ProductView;
use self::tilt_frame::TiltFrame;

const MARK_SLOT: &str = "__MARK__";

const CLOSE: &str = "close";

const FOLLOW_SCROLL: &str = r#"
const section = document.querySelector(`[data-ndekoui-scroll="__MARK__"]`);
if (!section) {
  return;
}
function measure() {
  const top = section.getBoundingClientRect().top;
  const scrolled = -top / 240;
  const above = Math.max(scrolled, 0);
  const progress = Math.min(above, 1);
  dioxus.send(progress);
}
measure();
window.addEventListener("scroll", measure, { passive: true });
while (true) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
}
window.removeEventListener("scroll", measure);
"#;

fn scroll_mark_of(has_mounted: bool, mark: &str) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(mark.to_string())
}

fn close(script: CopyValue<Option<Eval>>) {
    let stored = script.try_peek();
    let Ok(stored) = stored else {
        return;
    };
    let Some(opened) = *stored else {
        return;
    };
    let _ = opened.send(CLOSE);
}

async fn listen(progress: Signal<f64>, mut script: Eval) {
    let mut progress = progress;
    loop {
        let received = script.recv::<f64>().await;
        match received {
            Ok(next) => {
                let _ = progress.try_write().map(|mut current| *current = next);
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

#[component]
pub fn Heroes05() -> Element {
    let id = use_id();
    let mark = use_signal(|| id);
    let mut is_mounted = use_signal(|| false);
    let progress = use_signal(|| 0.0_f64);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let is_open = script.peek().is_some();
        if is_open {
            return;
        }
        let current = mark.peek().clone();
        let source = FOLLOW_SCROLL.replace(MARK_SLOT, &current);
        let opened = document::eval(&source);
        let mut stored = script;
        stored.set(Some(opened));
        spawn(listen(progress, opened));
    });
    use_drop(move || close(script));
    let scroll_mark = scroll_mark_of(is_mounted(), &mark.read());
    rsx! {
        section {
            "data-ndekoui-scroll": scroll_mark,
            onmounted: move |_| is_mounted.set(true),
            class: "@container overflow-x-clip",
            div { class: "mx-auto flex max-w-6xl flex-col items-center px-4 py-16 @2xl:px-6 @2xl:py-24",
                div { class: "flex max-w-3xl flex-col items-center gap-5 text-center",
                    p { class: "text-primary-ink text-sm font-medium", "{HERO.eyebrow}" }
                    h1 { class: "text-4xl font-semibold text-balance @2xl:text-5xl",
                        "{HERO.title}"
                    }
                    p { class: "text-muted-foreground max-w-xl text-base text-pretty",
                        "{HERO.description}"
                    }
                    div { class: "flex flex-wrap justify-center gap-2 pt-1",
                        Button { size: ButtonSize::Lg, href: "#",
                            "{HERO.primary_action}"
                            ArrowRightIcon {}
                        }
                        Button {
                            size: ButtonSize::Lg,
                            variant: ButtonVariant::Outline,
                            href: "#",
                            "{HERO.secondary_action}"
                        }
                    }
                }
                div { class: "mt-12 w-full max-w-5xl @2xl:mt-16",
                    TiltFrame { progress, ProductView {} }
                }
            }
        }
    }
}
