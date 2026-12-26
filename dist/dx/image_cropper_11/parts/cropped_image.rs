use dioxus::prelude::*;
use ndekoui_dioxus::cropper::CropArea;

const CROP_IMAGE: &str = r#"
const [url, x, y, width, height] = await dioxus.recv();
const loadImage = () => new Promise((resolve, reject) => {
  const image = new Image();
  image.addEventListener("load", () => resolve(image));
  image.addEventListener("error", reject);
  image.crossOrigin = "anonymous";
  image.src = url;
});
const cropImage = async () => {
  const image = await loadImage();
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  if (!context) {
    return null;
  }
  context.drawImage(image, x, y, width, height, 0, 0, width, height);
  return new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
};
let blob = null;
try {
  blob = await cropImage();
} catch {
  blob = null;
}
if (!blob) {
  dioxus.send(null);
} else {
  dioxus.send(URL.createObjectURL(blob));
}
"#;

const REVOKE_URL: &str = r#"
const url = await dioxus.recv();
URL.revokeObjectURL(url);
"#;

pub async fn cropped_url_of(url: String, area: CropArea) -> Option<String> {
    let mut script = document::eval(CROP_IMAGE);
    let message = (url, area.x, area.y, area.width, area.height);
    script.send(message).ok()?;
    let made = script.recv::<Option<String>>().await;
    made.ok().flatten()
}

fn revoke(url: String) {
    let script = document::eval(REVOKE_URL);
    let _ = script.send(url);
}

pub fn replace_cropped_url(mut cropped_url: Signal<Option<String>>, next: Option<String>) {
    let previous = cropped_url.replace(next);
    if let Some(previous) = previous {
        revoke(previous);
    }
}

pub fn use_cropped_url() -> Signal<Option<String>> {
    let cropped_url = use_signal(|| None::<String>);
    use_drop(move || {
        let kept = cropped_url.try_peek().map(|url| url.clone());
        if let Ok(Some(url)) = kept {
            revoke(url);
        }
    });
    cropped_url
}
