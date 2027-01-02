use dioxus::prelude::*;

const FOLLOW_LIST: &str = r#"
const listId = await dioxus.recv();
const list = document.getElementById(listId);

const storedPlace = () => {
  try {
    return window.sessionStorage.getItem(listId);
  } catch {
    return null;
  }
};
const returnToLastPlace = () => {
  const stored = storedPlace();
  if (stored === null) {
    return;
  }
  const [top, left] = stored.split(" ").map(Number);
  list.scrollTop = top;
  list.scrollLeft = left;
};
const keepPlace = () => {
  const top = Math.round(list.scrollTop);
  const left = Math.round(list.scrollLeft);
  try {
    window.sessionStorage.setItem(listId, `${top} ${left}`);
  } catch {
    // The browser refuses to store it: the next page only centres the open link.
  }
};
const isInView = (link) => {
  const listBox = list.getBoundingClientRect();
  const linkBox = link.getBoundingClientRect();
  const fitsAcross = linkBox.left >= listBox.left && linkBox.right <= listBox.right;
  const fitsDown = linkBox.top >= listBox.top && linkBox.bottom <= listBox.bottom;
  return fitsAcross && fitsDown;
};
const showOpenLink = () => {
  const link = list.querySelector("[aria-current=page]");
  if (link === null || isInView(link)) {
    return;
  }
  list.scrollTop = link.offsetTop - list.clientHeight / 2;
  list.scrollLeft = link.offsetLeft - list.clientWidth / 2;
};

if (list !== null) {
  returnToLastPlace();
  showOpenLink();
  list.addEventListener("scroll", keepPlace, { passive: true });
}
"#;

// NOTE: a link reloads the page, so the place of the list is kept under its id for the next page.
#[component]
pub fn CategoryList(
    id: &'static str,
    label: &'static str,
    class: &'static str,
    children: Element,
) -> Element {
    use_effect(move || {
        let script = document::eval(FOLLOW_LIST);
        let _ = script.send(id);
    });
    rsx! {
        nav { id, "aria-label": label, class, {children} }
    }
}
