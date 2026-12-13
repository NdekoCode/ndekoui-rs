use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct DataRow {
    pub id: String,
    /// The heading of the row: a day, a category, a step.
    pub label: String,
    pub cells: Vec<String>,
}

/// No text at all for an empty one: Leptos writes an empty text as a space
/// on the server, React writes nothing.
fn text_or_nothing(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// The numbers a chart draws, as a table for screen readers. It is taken out of the flow, so the
/// piece it sits in has to be positioned.
#[component]
pub fn DataTable(
    #[prop(into)] caption: Signal<String>,
    /// The heading of the label column first, then one per cell.
    #[prop(into)]
    columns: Signal<Vec<String>>,
    #[prop(into)] rows: Signal<Vec<DataRow>>,
) -> impl IntoView {
    let headings = move || {
        columns
            .get()
            .into_iter()
            .map(|column| view! { <th scope="col">{column}</th> })
            .collect_view()
    };
    let body = move || {
        rows.get()
            .into_iter()
            .map(|row| {
                let cells = row
                    .cells
                    .into_iter()
                    .map(|cell| view! { <td>{text_or_nothing(cell)}</td> })
                    .collect_view();
                view! {
                    <tr>
                        <th scope="row">{row.label}</th>
                        {cells}
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <table class="sr-only">
            <caption>{caption}</caption>
            <thead>
                <tr>{headings}</tr>
            </thead>
            <tbody>{body}</tbody>
        </table>
    }
}
