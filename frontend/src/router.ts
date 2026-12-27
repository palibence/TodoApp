import { createRouter, createWebHistory } from "vue-router";
import { getSession } from "./api/auth";
import { setUnauthorizedHandler } from "./api/http";

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: "/auth/register",
      component: () => import("./pages/register.vue"),
      meta: { publicOnly: true },
    },
    {
      path: "/auth/login",
      component: () => import("./pages/login.vue"),
      meta: { publicOnly: true },
    },
    {
      path: "/",
      component: () => import("./pages/index.vue"),
      meta: { requiresAuth: true },
    },
    {
      path: "/todos/add",
      component: () => import("./pages/add-todo.vue"),
      meta: { requiresAuth: true },
    },
    {
      path: "/todos/update/:id",
      component: () => import("./pages/update-todo.vue"),
      meta: { requiresAuth: true },
    },
  ],
});

router.beforeEach((to) => {
  if (to.meta.requiresAuth && !getSession()) {
    return {
      path: "/auth/login",
      query: { redirect: to.fullPath },
    };
  }
  else if (to.meta.publicOnly && getSession()) {
    return {
      path: "/",
    };
  }
});

setUnauthorizedHandler(() => {
  const redirect = router.currentRoute.value.fullPath;
  if (redirect.startsWith("/auth/login")) {
    void router.replace("/auth/login");
  }
  else {
    void router.replace({
      path: "/auth/login",
      query: { redirect },
    });
  }
});

export default router;
