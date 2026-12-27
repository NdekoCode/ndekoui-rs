use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct DataRow {
    pub id: String,
    pub label: String,
    pub cells: Vec<String>,
}

fn text_or_nothing(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

#[component]
pub fn DataTable(
    #[prop(into)] caption: Signal<String>,
    #[prop(into)] columns: Signal<Vec<String>>,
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
        <div class="sr-only">
            <table>
                <caption>{caption}</caption>
                <thead>
                    <tr>{headings}</tr>
                </thead>
                <tbody>{body}</tbody>
            </table>
        </div>
    }
}
