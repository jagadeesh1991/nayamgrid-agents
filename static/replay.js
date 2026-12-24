// Lets a visitor step through a replay. Without this script, all steps are shown.
for (const replay of document.querySelectorAll("[data-replay]")) {
  const steps = [...replay.querySelectorAll(".step")];
  const controls = replay.querySelector(".controls");
  const status = controls.querySelector("[role=status]");
  const button = (name) => controls.querySelector(`[data-go=${name}]`);
  let shown = steps.length;
  let stepping = false;

  function show(count) {
    shown = Math.max(1, Math.min(steps.length, count));
    steps.forEach((step, i) => {
      step.hidden = stepping && i >= shown;
      step.classList.toggle("current", stepping && i === shown - 1);
    });
    button("start").hidden = stepping;
    for (const name of ["back", "next", "all"]) button(name).hidden = !stepping;
    // Not `disabled`, which would drop the keyboard focus at either end.
    button("back").setAttribute("aria-disabled", shown === 1);
    button("next").setAttribute("aria-disabled", shown === steps.length);
    status.textContent = stepping ? `Step ${shown} of ${steps.length}` : "";
    if (stepping) steps[shown - 1].scrollIntoView({ block: "nearest" });
  }

  const actions = {
    start() { stepping = true; show(1); button("next").focus(); },
    back() { show(shown - 1); },
    next() { show(shown + 1); },
    all() { stepping = false; show(steps.length); button("start").focus(); },
  };
  controls.addEventListener("click", (event) => {
    const name = event.target.closest("[data-go]")?.dataset.go;
    if (name) actions[name]();
  });
  document.addEventListener("keydown", (event) => {
    // Inside a code box, the arrow keys scroll it.
    if (!stepping || event.altKey || event.ctrlKey || event.metaKey || event.target.closest("pre")) return;
    if (event.key === "ArrowRight") actions.next();
    else if (event.key === "ArrowLeft") actions.back();
    else return;
    event.preventDefault();
  });
  controls.hidden = false;
  show(steps.length);
}
