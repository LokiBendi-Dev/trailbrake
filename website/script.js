// The film at the top: it plays without a sound, and stands still for whoever asked their system for less motion.
const film = document.getElementById("film");
const button = document.getElementById("stop");
if (film && button) {
  button.hidden = false;
  film.onplay = film.onpause = () => { button.textContent = film.paused ? "Play film" : "Pause film"; };
  button.onclick = () => film.paused ? film.play() : film.pause();
  if (!matchMedia("(prefers-reduced-motion: reduce)").matches) film.play().catch(() => {});
}
