use dioxus::prelude::*;
use serde::Deserialize;

const PRESENTATION: &str = "presentation";
const PRESENT: &str = "";
const STYLE: &str = "position:fixed;inset:0;user-select:none;-webkit-user-select:none";

const MEASURE: &str = r#"
const id = await dioxus.recv();
const element = document.getElementById(id);
if (element) {
  const rect = element.getBoundingClientRect();
  dioxus.send({ left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom });
} else {
  dioxus.send(null);
}
"#;

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
struct CutoutBox {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

#[component]
pub fn InternalBackdrop(
    inert: bool,
    #[props(into)] cutout_id: Option<String>,
    #[props(into)] id: Option<String>,
) -> Element {
    let mut cutout = use_signal(|| None::<CutoutBox>);
    let measure = use_reactive((&inert, &cutout_id), move |(_inert, cutout_id)| {
        let Some(cutout_id) = cutout_id else {
            cutout.set(None);
            return;
        };
        spawn(async move {
            let mut script = document::eval(MEASURE);
            let _ = script.send(cutout_id);
            let measured = script.recv::<Option<CutoutBox>>().await;
            let Ok(measured) = measured else {
                return;
            };
            cutout.set(measured);
        });
    });
    use_effect(measure);
    let inert_value = inert.then_some(PRESENT);
    let measured = cutout();
    let style = backdrop_style(measured);
    rsx! {
        div {
            id,
            role: PRESENTATION,
            "data-base-ui-inert": PRESENT,
            "inert": inert_value,
            style,
        }
    }
}

fn backdrop_style(cutout: Option<CutoutBox>) -> String {
    let Some(cutout) = cutout else {
        return STYLE.to_string();
    };
    let left = pixels(cutout.left);
    let top = pixels(cutout.top);
    let right = pixels(cutout.right);
    let bottom = pixels(cutout.bottom);
    let viewport = "0% 0%,100% 0%,100% 100%,0% 100%,0% 0%";
    let hole = format!("{left} {top},{left} {bottom},{right} {bottom},{right} {top},{left} {top}");
    format!("{STYLE};clip-path:polygon({viewport},{hole})")
}

fn pixels(value: f64) -> String {
    let unsigned_zero = value + 0.0;
    format!("{unsigned_zero}px")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_the_viewport_without_a_cutout() {
        let style = backdrop_style(None);
        assert_eq!(style, STYLE);
    }

    #[test]
    fn cuts_the_trigger_out() {
        let cutout = CutoutBox {
            left: 10.0,
            top: 20.5,
            right: 46.0,
            bottom: 56.5,
        };
        let style = backdrop_style(Some(cutout));
        let expected = "position:fixed;inset:0;user-select:none;-webkit-user-select:none;clip-path:polygon(0% 0%,100% 0%,100% 100%,0% 100%,0% 0%,10px 20.5px,10px 56.5px,46px 56.5px,46px 20.5px,10px 20.5px)";
        assert_eq!(style, expected);
    }
}
