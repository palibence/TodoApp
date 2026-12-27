<script setup lang="ts">
import { LogIn } from "@lucide/vue";
import * as v from "valibot";
import { ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { register } from "../api/user";
import { RegisterSchema } from "../validation/auth";

const router = useRouter();
const route = useRoute();
const username = ref("");
const name = ref("");
const password = ref("");
const error = ref("");
const validationErrors = ref<Array<string>>([]);
const submitting = ref(false);

async function handleRegister() {
  error.value = "";
  validationErrors.value = [];
  const result = v.safeParse(RegisterSchema, {
    username: username.value,
    name: name.value,
    password: password.value,
  });
  if (!result.success) {
    validationErrors.value = result.issues.map(issue => issue.message);
    return;
  }

  submitting.value = true;
  try {
    await register(result.output);
    await router.replace(route.query.redirect
      ? `/auth/login?redirect=${encodeURIComponent(`${route.query.redirect}`)}`
      : `/auth/login`);
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to register";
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
        Register
      </legend>

      <form class="grid gap-3" @submit.prevent="handleRegister">
        <label class="label grid">
          Username:
          <input v-model="username" type="text" class="input w-full" autocomplete="username" required>
        </label>
        <label class="label grid">
          Name:
          <input v-model="name" type="text" class="input w-full" autocomplete="name" required>
        </label>
        <label class="label grid">
          Password:
          <input v-model="password" type="password" class="input w-full" autocomplete="new-password" minlength="8" required>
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
          {{ submitting ? "Registering..." : "Register" }}
        </button>
      </form>
      <p class="mt-3">
        Already have an account?
        <RouterLink to="/auth/login" class="link">Login</RouterLink>
      </p>
    </fieldset>
  </main>
</template>
