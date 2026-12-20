use dioxus::core::spawn_forever;
use dioxus::prelude::*;

const FOLLOW_VISIBILITY: &str = r#"
const send = () => {
  dioxus.send(document.visibilityState === "visible");
};
send();
document.addEventListener("visibilitychange", send);
await dioxus.recv();
"#;

static PAGE_VISIBILITY: GlobalSignal<bool> = Signal::global(|| true);
static IS_FOLLOWED: GlobalSignal<bool> = Signal::global(|| false);

pub fn use_document_visible() -> ReadSignal<bool> {
    use_effect(follow_once);
    use_hook(read_visibility)
}

fn read_visibility() -> ReadSignal<bool> {
    let visibility = PAGE_VISIBILITY.signal();
    ReadSignal::new(visibility)
}

fn follow_once() {
    let is_followed = *IS_FOLLOWED.peek();
    if is_followed {
        return;
    }
    *IS_FOLLOWED.write() = true;
    spawn_forever(follow_visibility());
}

async fn follow_visibility() {
    let mut script = document::eval(FOLLOW_VISIBILITY);
    loop {
        let received = script.recv::<bool>().await;
        let Ok(is_shown) = received else {
            return;
        };
        let is_same = *PAGE_VISIBILITY.peek() == is_shown;
        if is_same {
            continue;
        }
        *PAGE_VISIBILITY.write() = is_shown;
    }
}
