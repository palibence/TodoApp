<script setup lang="ts">
import { LogIn } from "@lucide/vue";
import * as v from "valibot";
import { ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { setSession } from "../api/auth";
import { login } from "../api/user";
import { LoginSchema } from "../validation/auth";

const router = useRouter();
const route = useRoute();
const username = ref("");
const password = ref("");
const error = ref("");
const validationErrors = ref<Array<string>>([]);
const submitting = ref(false);

async function handleLogin() {
  error.value = "";
  validationErrors.value = [];
  const result = v.safeParse(LoginSchema, {
    username: username.value,
    password: password.value,
  });
  if (!result.success) {
    validationErrors.value = result.issues.map(issue => issue.message);
    return;
  }

  submitting.value = true;
  try {
    const response = await login(result.output);
    setSession({ token: response.token });
    await router.replace(route.query.redirect
      ? `${route.query.redirect}`
      : "/");
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to log in";
  }
  finally {
    submitting.value = false;
  }
}
</script>

<template>
  <main class="w-full min-h-dvh grid place-items-center">
    <fieldset class="fieldset bg-base-200 border-base-300 w-full max-w-xl h-fit p-4 rounded-lg">
      <legend class="fieldset-legend">
        Login
      </legend>

      <form class="grid gap-3" @submit.prevent="handleLogin">
        <label class="label grid">
          Username:
          <input v-model="username" type="text" class="input w-full" autocomplete="username" required>
        </label>
        <label class="label grid">
          Password:
          <input v-model="password" type="password" class="input w-full" autocomplete="current-password" required>
        </label>
        <ul v-if="validationErrors.length" class="text-error" role="alert">
          <li v-for="(message, index) in validationErrors" :key="`${index}-${message}`">
            {{ message }}
          </li>
        </ul>
        <p v-if="error" class="text-error" role="alert">
          {{ error }}
        </p>
        <button type="submit" class="btn btn-primary" :disabled="submitting">
          <LogIn size="16" />
          {{ submitting ? "Logging in..." : "Login" }}
        </button>
      </form>
      <p class="mt-3">
        Don't have an account?
        <RouterLink to="/auth/register" class="link">Register</RouterLink>
      </p>
    </fieldset>
  </main>
</template>
