// The service worker of the app: it shows a call that comes in.
self.addEventListener("push", (event) => {
  event.waitUntil(self.registration.showNotification("A call comes in"));
});
