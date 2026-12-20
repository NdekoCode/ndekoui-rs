use leptos::prelude::*;

pub fn use_entrance() -> Signal<bool> {
    let has_entered = RwSignal::new(false);
    Effect::new(move |_| {
        let enter = move || {
            has_entered.try_set(true);
        };
        request_animation_frame(move || request_animation_frame(enter));
    });
    has_entered.into()
}
