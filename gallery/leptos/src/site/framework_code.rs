//! The code of an item or of a docs file, in Leptos or in Dioxus. It comes
//! from the site when it is first shown, as ndekoui's `code-dialog.tsx`
//! loads it: a skeleton stands in for it, and a failure offers to try again.

use leptos::either::EitherOf3;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

use super::code_files::{CodeFile, CodeSource};
use super::framework_switch::{DRAWN_WITH, FrameworkTabs};
use super::frameworks::Framework;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;

const SKELETON_LINES: [&str; 6] = [
    "h-3 bg-white/10 w-2/3",
    "h-3 bg-white/10 w-1/2",
    "h-3 bg-white/10 w-5/6",
    "h-3 bg-white/10 w-1/3",
    "h-3 bg-white/10 w-3/4",
    "h-3 bg-white/10 w-2/5",
];

/// The text at `address`, or `None` when the site does not give it.
async fn text_at(address: &str) -> Option<String> {
    let answer = JsFuture::from(window().fetch_with_str(address)).await;
    let answer = answer.ok()?;
    let response = answer.dyn_into::<Response>().ok()?;
    if !response.ok() {
        return None;
    }
    let text = response.text().ok()?;
    let text = JsFuture::from(text).await.ok()?;
    text.as_string()
}

async fn files_at(source: CodeSource, framework: Framework) -> Option<Vec<CodeFile>> {
    let address = source.address(framework);
    let answer = text_at(&address).await?;
    source.files_in(answer)
}

#[component]
fn CodeLoading() -> impl IntoView {
    let line_of = |class: &'static str| view! { <Skeleton class /> };
    view! {
        <div class="flex flex-col gap-2.5 p-4" aria-busy="true" aria-label="Loading the code">
            {SKELETON_LINES.into_iter().map(line_of).collect_view()}
        </div>
    }
}

#[component]
fn CodeError(on_retry: Callback<()>) -> impl IntoView {
    view! {
        <div role="alert" class="flex flex-col items-start gap-3 p-4 text-[13px] text-white/80">
            <p>"The code could not load. Check your connection, then try again."</p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_| on_retry.run(())
            >
                "Try again"
            </Button>
        </div>
    }
}

/// The code in one framework: its skeleton, its files, or its error.
#[component]
fn LoadedCode(
    source: CodeSource,
    framework: Framework,
    draw: fn(Vec<CodeFile>) -> AnyView,
    on_retry: Callback<()>,
) -> impl IntoView {
    let files = LocalResource::new(move || files_at(source, framework));
    move || match files.get() {
        None => EitherOf3::A(view! { <CodeLoading /> }),
        Some(Some(files)) => EitherOf3::B(draw(files)),
        Some(None) => EitherOf3::C(view! { <CodeError on_retry /> }),
    }
}

/// The tabs that choose a framework, over the code in it.
#[component]
pub fn FrameworkCode(
    source: CodeSource,
    /// Draws the files on their surface.
    draw: fn(Vec<CodeFile>) -> AnyView,
    /// The surface the code sits on.
    surface: &'static str,
) -> impl IntoView {
    let chosen = RwSignal::new(DRAWN_WITH);
    let attempt = RwSignal::new(0_u32);
    let retry = Callback::new(move |()| attempt.update(|count| *count += 1));
    let choose = move |framework: Framework| chosen.set(framework);
    // A choice or a new try starts over, so no late answer lands in its place.
    let code = move || {
        attempt.track();
        let framework = chosen.get();
        view! { <LoadedCode source framework draw on_retry=retry /> }
    };
    view! {
        <div class="flex min-w-0 flex-col gap-2">
            <FrameworkTabs chosen on_choose=choose label="Framework of the code" />
            <div class=surface>{code}</div>
        </div>
    }
}
