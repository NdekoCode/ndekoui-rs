use dioxus::document::Eval;
use dioxus::prelude::*;

/// Follows the months of the block's frame and sends the one under the top of the frame: the
/// first section, in the order of the page, crossing the top 30% of the frame, or the last one
/// once the frame cannot scroll further (2px of slack). It takes the block's autoplay mark, reads
/// the sections once the page has drawn them, and stops at its next message.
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

/// Names the month at each id the script sends.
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

/// Tells the script to stop following the months.
fn stop_following(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// The month under the top of the frame, followed as it scrolls. `months_key` changes when the
/// months on show do, so the sections are watched again.
pub fn use_month_spy(mark: Option<String>, months_key: String) -> Option<String> {
    let active_id = use_signal(|| None::<String>);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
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
