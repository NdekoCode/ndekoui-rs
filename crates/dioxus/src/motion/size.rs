use dioxus::prelude::*;
use ndekoui_core::motion::MeasuredSize;

#[derive(Clone, Copy, PartialEq)]
pub struct MeasuredElement {
    size: Signal<Option<MeasuredSize>>,
}

impl MeasuredElement {
    pub fn size(&self) -> Option<MeasuredSize> {
        let size = self.size;
        size()
    }

    pub fn measure(&self, event: ResizeEvent) {
        let measured = border_box_of(&event);
        let Some(measured) = measured else {
            return;
        };
        let mut size = self.size;
        size.set(Some(measured));
    }
}

pub fn use_measured_size() -> MeasuredElement {
    let size = use_signal(|| None);
    MeasuredElement { size }
}

fn border_box_of(event: &ResizeEvent) -> Option<MeasuredSize> {
    let border_box = event.get_border_box_size().ok()?;
    let measured = MeasuredSize {
        width: border_box.width,
        height: border_box.height,
    };
    Some(measured)
}
