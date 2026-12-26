/* ikarita 0.1.0-alpha.41 (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */
try { if (localStorage.getItem('ikarita.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; } catch (e) {}

// A frame of this name has its own bar around it (12b).
if (window.self !== window.top && window.name === 'bare-map') document.documentElement.classList.add('bare-map');
