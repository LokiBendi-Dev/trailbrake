// The film at the top: it plays without a sound, and stands still for whoever asked their system for less motion.
const film = document.getElementById("film");
const button = document.getElementById("stop");
if (film && button) {
  button.hidden = false;
  film.onplay = film.onpause = () => { button.textContent = film.paused ? "Play film" : "Pause film"; };
  button.onclick = () => film.paused ? film.play() : film.pause();
  if (!matchMedia("(prefers-reduced-motion: reduce)").matches) film.play().catch(() => {});
}

// A picture with a film in it turns into the film.
const small = (source, label) => {
  const made = document.createElement("video");
  Object.assign(made, {src: source, muted: true, loop: true, playsInline: true, controls: true});
  made.setAttribute("aria-label", label);
  return made;
};
for (const link of document.querySelectorAll("a.film")) {
  link.onclick = event => {
    event.preventDefault();
    const made = small(link.getAttribute("href"), link.querySelector("img").alt);
    link.replaceWith(made);
    made.focus();
    made.play().catch(() => {});
  };
}

// The screen beside the features plays the one that is chosen. On a narrow page it moves below that one.
const stage = document.getElementById("stage");
if (stage) {
  const home = stage.parentNode, screen = stage.querySelector("video");
  const links = [...home.querySelectorAll("li a")];
  const narrow = matchMedia("(max-width: 939px)");
  const place = () => {
    const chosen = links.find(link => link.getAttribute("aria-current"));
    if (narrow.matches && chosen) chosen.parentNode.append(stage); else home.prepend(stage);
  };
  narrow.onchange = place;
  for (const link of links) {
    link.onclick = event => {
      event.preventDefault();
      for (const other of links) other.removeAttribute("aria-current");
      link.setAttribute("aria-current", "true");
      place();
      screen.src = link.getAttribute("href");
      screen.setAttribute("aria-label", link.querySelector("b").textContent);
      screen.play().catch(() => {});
    };
  }
}
