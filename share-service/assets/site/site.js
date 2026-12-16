/* ikarita 0.1.0-alpha.2 (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */
try { if (localStorage.getItem('ikarita.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; } catch (e) {}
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
        localStorage.setItem('ikarita.ground', button.dataset.ground);
      } catch (error) {
        // A private window: the choice is not kept.
      }
      show();
    });
  }
  show();
});
