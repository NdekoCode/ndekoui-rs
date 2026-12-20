use std::cell::RefCell;

use dioxus::core::spawn_forever;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_core::scroll_lock::ScrollLockCount;

use crate::time::wait_ms;

const SCRIPT: &str = include_str!("scroll_lock.js");

struct Locker {
    count: ScrollLockCount,
    script: Option<Eval>,
}

thread_local! {
    static LOCKER: RefCell<Locker> = const {
        RefCell::new(Locker {
            count: ScrollLockCount::new(),
            script: None,
        })
    };
}

pub fn use_scroll_lock(enabled: bool) {
    let holds = use_hook(|| CopyValue::new(false));
    let follow = use_reactive((&enabled,), move |(enabled,)| {
        hold(holds, enabled);
    });
    use_effect(follow);
    use_drop(move || hold(holds, false));
}

fn hold(mut holds: CopyValue<bool>, wanted: bool) {
    let Ok(mut held) = holds.try_write() else {
        return;
    };
    let current = *held;
    if current == wanted {
        return;
    }
    *held = wanted;
    if wanted {
        acquire();
        return;
    }
    release();
}

fn acquire() {
    let schedules = LOCKER.with_borrow_mut(|locker| locker.count.acquire());
    if schedules {
        spawn_forever(lock_after_task());
    }
}

fn release() {
    let schedules = LOCKER.with_borrow_mut(|locker| locker.count.release());
    if schedules {
        spawn_forever(unlock_after_task());
    }
}

async fn lock_after_task() {
    wait_ms(0).await;
    let should_lock = LOCKER.with_borrow(|locker| locker.count.should_lock());
    if !should_lock {
        return;
    }
    let script = document::eval(SCRIPT);
    LOCKER.with_borrow_mut(|locker| {
        locker.count.locked();
        locker.script = Some(script);
    });
}

async fn unlock_after_task() {
    wait_ms(0).await;
    let script = LOCKER.with_borrow_mut(|locker| {
        let should_unlock = locker.count.should_unlock();
        if !should_unlock {
            return None;
        }
        locker.count.unlocked();
        locker.script.take()
    });
    let Some(script) = script else {
        return;
    };
    let _ = script.send(true);
}
