//! A clip drawn as pictures. GPUI plays no video, but the browser around it does.

use std::sync::Arc;

use gpui::{App, RenderImage, Window};

/// A silent file of the page, and how its colours are changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footage {
    pub src: &'static str,
    /// As the `filter` of a style sheet: `none`, `saturate(0.5) contrast(0.75)`.
    pub filter: &'static str,
}

/// The picture of a clip at this moment, in milliseconds. The clip starts again after its end.
///
/// A window of the system has no decoder: nothing comes back there, nor when the file is missing,
/// and the caller draws something else.
#[track_caller]
pub fn use_footage(
    window: &mut Window,
    cx: &mut App,
    footage: Footage,
    time: f64,
) -> Option<Arc<RenderImage>> {
    platform::use_footage(window, cx, footage, time)
}

#[cfg(not(target_family = "wasm"))]
mod platform {
    use super::{App, Arc, Footage, RenderImage, Window};

    pub fn use_footage(
        _: &mut Window,
        _: &mut App,
        _: Footage,
        _: f64,
    ) -> Option<Arc<RenderImage>> {
        None
    }
}

#[cfg(target_family = "wasm")]
mod platform {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use image::{Frame, RgbaImage};
    use web_sys::wasm_bindgen::JsCast;
    use web_sys::{
        CanvasRenderingContext2d, HtmlCanvasElement, HtmlMediaElement, HtmlVideoElement,
    };

    use super::{App, Arc, Footage, RenderImage, Window};
    use crate::state::{use_drop, use_hook};
    use crate::time::now_ms;

    const MS_PER_SECOND: f64 = 1000.0;

    /// Wide enough for a player of the page, and light enough to read for each picture.
    const WIDEST: f64 = 720.0;

    /// In seconds: further than that, the clip jumps instead of catching up.
    const FURTHEST_DRIFT: f64 = 0.4;

    const FASTEST: f64 = 4.0;

    /// The clip stops when its time has not moved for that long.
    const REST_AFTER_MS: f64 = 400.0;

    const CHANNELS: usize = 4;

    #[derive(Clone, Copy)]
    struct Moment {
        time: f64,
        seen_at: f64,
    }

    struct Clip {
        video: HtmlVideoElement,
        canvas: HtmlCanvasElement,
        pen: CanvasRenderingContext2d,
        footage: Cell<Option<Footage>>,
        last: Cell<Option<Moment>>,
        /// The place in the clip of the picture that is kept.
        drawn_at: Cell<f64>,
        picture: RefCell<Option<Arc<RenderImage>>>,
    }

    impl Clip {
        fn new() -> Option<Self> {
            let document = web_sys::window()?.document()?;
            let video = document.create_element("video").ok()?;
            let video = video.dyn_into::<HtmlVideoElement>().ok()?;
            video.set_muted(true);
            video.set_loop(true);
            let _ = video.set_attribute("playsinline", "");
            video.set_preload("auto");
            let canvas = document.create_element("canvas").ok()?;
            let canvas = canvas.dyn_into::<HtmlCanvasElement>().ok()?;
            let pen = canvas.get_context("2d").ok()??;
            let pen = pen.dyn_into::<CanvasRenderingContext2d>().ok()?;
            Some(Self {
                video,
                canvas,
                pen,
                footage: Cell::new(None),
                last: Cell::new(None),
                drawn_at: Cell::new(-1.0),
                picture: RefCell::new(None),
            })
        }

        fn open(&self, footage: Footage) {
            let is_open = self.footage.get() == Some(footage);
            if is_open {
                return;
            }
            self.footage.set(Some(footage));
            self.last.set(None);
            self.drawn_at.set(-1.0);
            self.video.set_src(footage.src);
        }

        fn has_failed(&self) -> bool {
            self.video.error().is_some()
        }

        fn has_picture(&self) -> bool {
            self.video.ready_state() >= HtmlMediaElement::HAVE_CURRENT_DATA
        }

        /// Moves the clip to this moment, or lets it run beside a time that runs.
        fn follow(&self, time: f64) {
            let length = self.video.duration();
            if !length.is_finite() {
                return;
            }
            let now = now_ms();
            let last = self.last.get();
            let has_moved = last.is_none_or(|last| last.time != time);
            if !has_moved {
                let seen_at = last.map_or(now, |last| last.seen_at);
                let is_resting = now - seen_at > REST_AFTER_MS;
                if is_resting {
                    let _ = self.video.pause();
                }
                return;
            }
            let moment = Moment { time, seen_at: now };
            self.last.set(Some(moment));
            let target = (time / MS_PER_SECOND).rem_euclid(length);
            let Some(speed) = last.and_then(|last| speed_between(last, moment)) else {
                let _ = self.video.pause();
                self.video.set_current_time(target);
                return;
            };
            let gap = (self.video.current_time() - target).abs();
            let drift = gap.min(length - gap);
            if drift > FURTHEST_DRIFT {
                self.video.set_current_time(target);
            }
            self.video.set_playback_rate(speed);
            if self.video.paused() {
                let _ = self.video.play();
            }
        }

        /// Whether the picture that is kept is the one to show until the time moves.
        fn is_settled(&self) -> bool {
            let is_still = self.video.paused() && !self.video.seeking();
            let is_drawn = self.drawn_at.get() == self.video.current_time();
            is_still && is_drawn && self.has_picture()
        }

        fn read(&self, window: &mut Window) -> Option<Arc<RenderImage>> {
            let place = self.video.current_time();
            let is_new = place != self.drawn_at.get();
            let is_ready = self.has_picture() && !self.video.seeking();
            if is_new && is_ready {
                let picture = self
                    .pixels()
                    .map(|pixels| Arc::new(RenderImage::new(pixels)));
                if let Some(picture) = picture {
                    self.drawn_at.set(place);
                    let old = self.picture.replace(Some(picture));
                    drop_picture(old, window);
                }
            }
            self.picture.borrow().clone()
        }

        fn pixels(&self) -> Option<Vec<Frame>> {
            let natural_width = f64::from(self.video.video_width());
            let natural_height = f64::from(self.video.video_height());
            let scale = (WIDEST / natural_width).min(1.0);
            let width = (natural_width * scale).round();
            let height = (natural_height * scale).round();
            let has_size = width >= 1.0 && height >= 1.0;
            if !has_size {
                return None;
            }
            let is_sized = self.canvas.width() == width as u32;
            if !is_sized {
                self.canvas.set_width(width as u32);
                self.canvas.set_height(height as u32);
            }
            if let Some(footage) = self.footage.get() {
                // A canvas forgets its filter when its size changes.
                self.pen.set_filter(footage.filter);
            }
            let drawn = self.pen.draw_image_with_html_video_element_and_dw_and_dh(
                &self.video,
                0.0,
                0.0,
                width,
                height,
            );
            drawn.ok()?;
            let read = self.pen.get_image_data(0.0, 0.0, width, height).ok()?;
            let mut bytes = read.data().0;
            // The browser writes red first, GPUI reads blue first.
            for pixel in bytes.chunks_exact_mut(CHANNELS) {
                pixel.swap(0, 2);
            }
            let image = RgbaImage::from_raw(width as u32, height as u32, bytes)?;
            Some(vec![Frame::new(image)])
        }

        /// Gives the file back to the browser: a clip that is only forgotten keeps loading.
        fn close(&self) {
            let _ = self.video.pause();
            let _ = self.video.remove_attribute("src");
            self.video.load();
        }
    }

    /// How fast the time runs, when it runs forward as a player does.
    fn speed_between(earlier: Moment, now: Moment) -> Option<f64> {
        let waited = now.seen_at - earlier.seen_at;
        let has_waited = waited > 0.0;
        if !has_waited {
            return None;
        }
        let speed = (now.time - earlier.time) / waited;
        let is_forward = speed > 0.1;
        let is_steady = speed <= FASTEST;
        let is_playing = is_forward && is_steady;
        is_playing.then_some(speed)
    }

    fn drop_picture(picture: Option<Arc<RenderImage>>, window: &mut Window) {
        if let Some(picture) = picture {
            let _ = window.drop_image(picture);
        }
    }

    #[track_caller]
    pub fn use_footage(
        window: &mut Window,
        cx: &mut App,
        footage: Footage,
        time: f64,
    ) -> Option<Arc<RenderImage>> {
        let clip = use_hook(window, cx, || Clip::new().map(Rc::new));
        use_drop(window, cx, {
            let clip = clip.clone();
            move || {
                if let Some(clip) = clip {
                    clip.close();
                }
            }
        });
        let clip = clip?;
        clip.open(footage);
        if clip.has_failed() {
            return None;
        }
        clip.follow(time);
        let picture = clip.read(window);
        let is_settled = clip.is_settled();
        if !is_settled {
            window.request_animation_frame();
        }
        picture
    }
}
