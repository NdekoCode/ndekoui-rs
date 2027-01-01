use ndekoui_gpui::state::{CopyValue, use_hook};

fn sliding_month(props: MonthFrameProps) -> AnyElement {
    let sliding = SlidingMonth::new()
        .month(props.month)
        .display_index(props.display_index)
        .look(props.look)
        .child(props.children);
    sliding.into_any_element()
}

/// The month that leaves goes without its days: they are already drawn in the one that comes.
fn month_slide(
    row: PresenceItem<i64, ShownMonth>,
    live_time: i64,
    should_reduce_motion: bool,
    days: &mut Vec<AnyElement>,
) -> MonthSlide {
    let is_on_show = row.key == live_time;
    let motion = month_motion_of(row.item.direction, should_reduce_motion);
    let slide = MonthSlide::new()
        .key(row.key as u64)
        .presence(row.presence)
        .motion(motion);
    if !is_on_show {
        return slide;
    }
    slide.children(days.drain(..))
}

impl RenderOnce for SlidingMonth {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let time = self.month.days_since_epoch();
        let first = ShownMonth { time, direction: 0 };
        let held = use_hook(window, cx, || CopyValue::new(first));
        let shown = shown_after(held.get(), time);
        held.set(shown);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx)();
        let swap = use_swap(window, cx, &shown, time_of);
        let mut days = self.children;
        let rows = swap.rows();
        let slides = rows
            .into_iter()
            .map(|row| month_slide(row, time, should_reduce_motion, &mut days));
        let slides: Vec<MonthSlide> = slides.collect();
        div()
            .look(self.look)
            .child(AnimatedSize::new().children(slides))
    }
}
