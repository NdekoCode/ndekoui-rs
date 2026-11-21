//! Base UI's page scroll lock for Dioxus: while a modal popup is open, the
//! page behind it does not scroll. All the popups open at once share one
//! lock, taken a task after the first asks and released a task after the
//! last lets go, so a popup that replaces another keeps the page still.
//!
//! ```ignore
//! use_scroll_lock(is_open && is_modal);
//! ```
//!
//! `ndekoui_core::scroll_lock` counts the popups; a script locks the page,
//! since Dioxus desktop and mobile run Rust outside the webview. With
//! scrollbars that float over the page, the lock hides the overflow of the
//! element that scrolls the page. With scrollbars that take room, it keeps
//! their gutter, so the page does not shift, and gives `<html>` the
//! `data-base-ui-scroll-locked` attribute. A page whose scroll is already
//! locked is left alone until that lock goes.

use std::cell::RefCell;

use dioxus::core::spawn_forever;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_core::scroll_lock::ScrollLockCount;

use crate::time::wait_ms;

/// The script that locks the page as it starts and frees it on any message.
const SCRIPT: &str = include_str!("scroll_lock.js");

/// The lock of the page, shared by every popup.
struct Locker {
    count: ScrollLockCount,
    /// The script that holds the page, while it is locked.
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

/// Locks the page's scroll while `enabled`, and lets it go when the
/// component goes away.
pub fn use_scroll_lock(enabled: bool) {
    let holds = use_hook(|| CopyValue::new(false));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&enabled,), move |(enabled,)| {
        hold(holds, enabled);
    });
    use_effect(follow);
    use_drop(move || hold(holds, false));
}

/// Takes or lets go of this popup's share of the lock.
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
    // Any message frees the page.
    let _ = script.send(true);
}
