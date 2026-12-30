/* ikarita 0.1.0-alpha.60 (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */
try { if (localStorage.getItem('ikarita.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; } catch (e) {}

// A frame of this name has its own bar around it (12b).
if (window.self !== window.top && window.name === 'bare-map') document.documentElement.classList.add('bare-map');
if (window.self === window.top) {
  const narrow = matchMedia('(max-width: 1023px)');
  const root = document.documentElement;
  let [page, phone] = [];
  const start = () => page && phone && phone.start(page, narrow);
  const load = () => {
    if (!narrow.matches || phone !== undefined) return;
    phone = null;
    const style = document.createElement('link');
    Object.assign(style, { rel: 'stylesheet', media: narrow.media, href: '/v/0.1.0-alpha.60/phone.css' });
    if (document.readyState === 'loading') root.style.visibility = 'hidden';
    const show = () => { root.style.visibility = ''; };
    const styled = new Promise((done, failed) => Object.assign(style, { onload: done, onerror: failed })).then(show);
    root.append(style);
    Promise.all([import('/v/0.1.0-alpha.60/phone.js'), styled]).then(([code]) => {
      phone = code;
      start();
    }).catch(() => {
      style.remove();
      show();
    });
  };
  globalThis.ikaritaNarrow = (given) => {
    page = given;
    start();
  };
  narrow.addEventListener('change', load);
  load();
}
