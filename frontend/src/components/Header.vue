<script setup lang="ts">
import { LogOut } from "@lucide/vue";
import { ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { getSession } from "../api/auth";
import { logout } from "../api/user";

const router = useRouter();
const route = useRoute();
const error = ref("");
const isAuthenticated = ref(getSession() !== null);

watch(
  () => route.fullPath,
  () => {
    isAuthenticated.value = getSession() !== null;
  },
);

async function handleLogout() {
  error.value = "";
  try {
    await logout();
    await router.replace("/auth/login");
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to log out";
  }
}
</script>

<template>
  <div class="navbar bg-base-100 shadow-sm">
    <RouterLink to="/" class="btn btn-ghost">
      <img src="/vite.svg" class="h-6">
      <p>TodoApp</p>
    </RouterLink>
    <div class="ml-auto flex items-center gap-3">
      <button v-if="isAuthenticated" class="btn btn-error" @click="handleLogout">
        <LogOut size="16" />
        Logout
      </button>
      <template v-else>
        <RouterLink to="/auth/login" class="btn btn-ghost">Login</RouterLink>
        <RouterLink to="/auth/register" class="btn btn-primary">Register</RouterLink>
      </template>
      <p v-if="error" class="text-error" role="alert">
        {{ error }}
      </p>
    </div>
  </div>
</template>
