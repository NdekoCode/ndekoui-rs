use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

use super::code_files::{CodeFile, CodeSource};
use super::framework_switch::{FrameworkTabs, use_chosen_framework};
use super::frameworks::{Framework, NOT_IN_GPUI};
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
    source.files_in(framework, answer)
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

#[component]
fn NotWritten() -> impl IntoView {
    view! { <p class="p-4 text-[13px] text-pretty text-white/80">{NOT_IN_GPUI}</p> }
}

#[component]
fn LoadedCode(
    source: CodeSource,
    framework: Framework,
    draw: fn(Vec<CodeFile>) -> AnyView,
    on_retry: Callback<()>,
) -> impl IntoView {
    if let Some(files) = source.files_read(framework) {
        return Either::Left(draw(files));
    }
    let files = LocalResource::new(move || files_at(source, framework));
    Either::Right(move || match files.get() {
        None => EitherOf3::A(view! { <CodeLoading /> }),
        Some(Some(files)) => EitherOf3::B(draw(files)),
        Some(None) => EitherOf3::C(view! { <CodeError on_retry /> }),
    })
}

#[component]
pub fn FrameworkCode(
    source: CodeSource,
    draw: fn(Vec<CodeFile>) -> AnyView,
    surface: &'static str,
) -> impl IntoView {
    let site_choice = use_chosen_framework();
    let picked = RwSignal::new(None::<Framework>);
    let chosen = Memo::new(move |_| picked.get().unwrap_or(site_choice.get()));
    let attempt = RwSignal::new(0_u32);
    let retry = Callback::new(move |()| attempt.update(|count| *count += 1));
    let choose = move |framework: Framework| picked.set(Some(framework));
    let code = move || {
        attempt.track();
        let framework = chosen.get();
        let Some(source) = source.written_for(framework) else {
            return Either::Left(view! { <NotWritten /> });
        };
        Either::Right(view! { <LoadedCode source framework draw on_retry=retry /> })
    };
    view! {
        <div class="flex min-w-0 flex-col gap-2">
            <FrameworkTabs chosen on_choose=choose label="Framework of the code" />
            <div class=surface>{code}</div>
        </div>
    }
}
