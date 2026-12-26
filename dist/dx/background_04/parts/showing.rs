pub const SHOWING_JS: &str = r#"
function watchShowing(element, onChange) {
  let isOnScreen = false;
  let wasShowing = false;
  function report() {
    const isTabShown = document.visibilityState === "visible";
    const isShowing = isOnScreen && isTabShown;
    if (isShowing === wasShowing) {
      return;
    }
    wasShowing = isShowing;
    onChange(isShowing);
  }
  function onCrossing(entries) {
    const latest = entries.at(-1);
    if (!latest) {
      return;
    }
    isOnScreen = latest.isIntersecting;
    report();
  }
  const observer = new IntersectionObserver(onCrossing);
  observer.observe(element);
  document.addEventListener("visibilitychange", report);
  return () => {
    observer.disconnect();
    document.removeEventListener("visibilitychange", report);
  };
}
"#;
