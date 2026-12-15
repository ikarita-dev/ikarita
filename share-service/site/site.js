// The switch of the ground on the pages of the share service (14e): the
// same choice and the same key of the browser as the view. The ground
// itself is set before the first paint by the line above this file.
document.addEventListener('DOMContentLoaded', () => {
  const root = document.documentElement;
  const buttons = [...document.querySelectorAll('#ground button')];
  const show = () => buttons.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.ground === root.dataset.ground)));
  for (const button of buttons) {
    button.addEventListener('click', () => {
      root.dataset.ground = button.dataset.ground;
      try {
        localStorage.setItem('{{NAME}}.ground', button.dataset.ground);
      } catch (error) {
        // A private window: the choice is not kept.
      }
      show();
    });
  }
  show();
});
