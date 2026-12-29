// The loader of the layout for a narrow screen (12h). It is in the head of the
// page of the local server and of the view of the share service, never in a
// page in a file: that one has no address to load from. A page in a frame
// keeps the layout of a computer.
if (window.self === window.top) {
  const narrow = matchMedia('(max-width: 1023px)');
  const root = document.documentElement;
  // The page (`main.js` gives it) and the code of `phone.js`.
  let [page, phone] = [];
  const start = () => page && phone && phone.start(page, narrow);
  const load = () => {
    if (!narrow.matches || phone !== undefined) return;
    phone = null;
    const style = document.createElement('link');
    Object.assign(style, { rel: 'stylesheet', media: narrow.media, href: '{{PHONE}}phone.css' });
    // Nothing shows before its style: else the page jumps.
    if (document.readyState === 'loading') root.style.visibility = 'hidden';
    const show = () => { root.style.visibility = ''; };
    const styled = new Promise((done, failed) => Object.assign(style, { onload: done, onerror: failed })).then(show);
    // After the head: its rules then win over each style of the page.
    root.append(style);
    // With one of the two missing, the page keeps the layout of a computer.
    Promise.all([import('{{PHONE}}phone.js'), styled]).then(([code]) => {
      phone = code;
      start();
    }).catch(() => {
      style.remove();
      show();
    });
  };
  globalThis.{{NAME}}Narrow = (given) => {
    page = given;
    start();
  };
  narrow.addEventListener('change', load);
  load();
}
