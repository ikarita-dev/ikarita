try { if (localStorage.getItem('{{NAME}}.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; } catch (e) {}

// A frame of this name has its own bar around it (12b).
if (window.self !== window.top && window.name === 'bare-map') document.documentElement.classList.add('bare-map');
