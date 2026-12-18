// The routes of the shop: each path and its view.

import { createRouter, createWebHistory } from "vue-router";

export const router = createRouter({
  history: createWebHistory(),
  routes: [{ path: "/", component: () => import("../views/Home.vue") }],
});
