<script setup lang="ts">
import type { User } from "../api/user";
import { onMounted, ref } from "vue";
import { current_user } from "../api/user";

const user = ref<User | null>(null);
const error = ref("");

onMounted(async () => {
  try {
    user.value = await current_user();
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to load your account";
  }
});
</script>

<template>
  <h1 class="text-2xl">
    Welcome{{ user ? `, ${user.name}` : "" }}
  </h1>
  <p v-if="user">
    Signed in as {{ user.username }}.
  </p>
  <p v-if="error" class="text-error" role="alert">
    {{ error }}
  </p>
</template>
