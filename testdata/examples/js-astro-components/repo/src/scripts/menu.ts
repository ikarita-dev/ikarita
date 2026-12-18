// The menu of the small screens: it opens and closes the list of links.

document.querySelector("button.menu")?.addEventListener("click", () => {
  document.body.classList.toggle("menu-open");
});
