// Resolve the stored preference before first paint. Only an explicit choice
// writes this product's setting. No changes to the avatar, camera or clock.
(() => {
  const query = new URLSearchParams(location.search);
  if (query.has("dev") || query.get("classic") === "1") return;
  const key = "uam.appearance.v1";
  const legacy = "lunar-eclipse";
  const allowed = [legacy, "annular-eclipse", "midnight-sun", "system"];
  // As in UNUIT web/theme-system, observe only while explicitly following
  // the system. Neither or both matching has no reliable interpretation.
  let unwatch = () => {};
  // 1.1 never stores a resolved system colour or replaces an unreadable preference.
  let preference = legacy, lastDaily = "annular-eclipse", writable = false;
  try {
    const saved = localStorage.getItem(key);
    writable = saved === null || allowed.includes(saved);
    if (writable) preference = saved ?? "system";
  } catch { /* Session-only display. */ }
  const apply = () => {
    unwatch();
    unwatch = () => {};
    const root = document.documentElement;
    if (preference !== "system" || typeof matchMedia !== "function") {
      if (preference !== legacy && preference !== "system") lastDaily = preference;
      root.dataset.unTheme = preference === legacy ? legacy : lastDaily;
      return;
    }
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const light = matchMedia("(prefers-color-scheme: light)");
    const refresh = () => {
      const theme = dark.matches === light.matches ? lastDaily :
        dark.matches ? "annular-eclipse" : "midnight-sun";
      lastDaily = theme;
      if (root.dataset.unTheme !== theme) root.dataset.unTheme = theme;
    };
    refresh();
    for (const media of [dark, light]) media.addEventListener("change", refresh);
    unwatch = () => {
      for (const media of [dark, light]) media.removeEventListener("change", refresh);
    };
  };
  apply();
  document.addEventListener("DOMContentLoaded", () => {
    const selector = document.getElementById("appearance");
    if (preference === legacy) selector.add(new Option("月蝕（従来）", legacy));
    selector.value = preference;
    const note = document.getElementById("appearanceWarning");
    note.hidden = writable;
    selector.onchange = () => {
      preference = selector.value;
      apply();
      if (!writable) return;
      try {
        localStorage.setItem(key, preference);
        selector.querySelector('option[value="lunar-eclipse"]')?.remove();
        note.hidden = true;
      } catch { note.hidden = false; }
    };
  });
})();
