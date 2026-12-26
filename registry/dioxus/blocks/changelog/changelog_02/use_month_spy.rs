use dioxus::document::Eval;
use dioxus::prelude::*;

const FOLLOW_MONTHS: &str = r#"
const mark = await dioxus.recv();
await new Promise(requestAnimationFrame);
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > [role="region"]`);
if (!frame) {
  await dioxus.recv();
  return;
}
const sections = Array.from(frame.querySelectorAll("[data-month]"));
const inBand = new Set();
const settle = () => {
  const first = sections.find((section) => inBand.has(section.dataset.month ?? ""));
  if (first?.dataset.month) {
    dioxus.send(first.dataset.month);
  }
};
const observer = new IntersectionObserver(
  (entries) => {
    for (const entry of entries) {
      const id = entry.target.getAttribute("data-month") ?? "";
      if (entry.isIntersecting) {
        inBand.add(id);
      } else {
        inBand.delete(id);
      }
    }
    settle();
  },
  { root: frame, rootMargin: "0px 0px -70% 0px", threshold: 0 },
);
sections.forEach((section) => observer.observe(section));
const markEnd = () => {
  const monthId = sections.at(-1)?.dataset.month;
  const reach = frame.scrollTop + frame.clientHeight;
  const isAtBottom = reach >= frame.scrollHeight - 2;
  if (monthId && isAtBottom) {
    dioxus.send(monthId);
  }
};
frame.addEventListener("scroll", markEnd, { passive: true });
await dioxus.recv();
observer.disconnect();
frame.removeEventListener("scroll", markEnd);
"#;

async fn name_active_month(mut script: Eval, mut active_id: Signal<Option<String>>) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(month_id) = received else {
            return;
        };
        active_id.set(Some(month_id));
    }
}

fn follow_months(mark: String, active_id: Signal<Option<String>>) -> Eval {
    let running = document::eval(FOLLOW_MONTHS);
    let _ = running.send(mark);
    spawn(name_active_month(running, active_id));
    running
}

fn stop_following(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

pub fn use_month_spy(mark: Option<String>, months_key: String) -> Option<String> {
    let active_id = use_signal(|| None::<String>);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let follow = use_reactive((&mark, &months_key), move |(mark, _months_key)| {
        stop_following(script);
        let Some(mark) = mark else {
            return;
        };
        let running = follow_months(mark, active_id);
        script.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_following(script));
    active_id()
}
