<script setup lang="ts">
import * as v from "valibot";
import { ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { findTodoById, updateTodo } from "../api/todos";
import { UpdateTodoSchema } from "../validation/todos";

const router = useRouter();
const route = useRoute();
const title = ref("");
const description = ref("");
const error = ref("");
const validationErrors = ref<Array<string>>([]);
const submitting = ref(false);

watch(() => route.params.id, getInfo, { immediate: true });

async function getInfo() {
  error.value = "";
  const id = Array.isArray(route.params.id)
    ? route.params.id[0]
    : route.params.id;

  if (!id) {
    error.value = "Todo not found";
    return;
  }

  try {
    const todo = await findTodoById(id);
    title.value = todo.title;
    description.value = todo.description ?? "";
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to get todo";
  }
}

async function handleUpdate() {
  error.value = "";
  validationErrors.value = [];
  const result = v.safeParse(UpdateTodoSchema, {
    title: title.value,
    description: description.value ? description.value : null,
  });
  if (!result.success) {
    validationErrors.value = result.issues.map(issue => issue.message);
    return;
  }

  const id = Array.isArray(route.params.id)
    ? route.params.id[0]
    : route.params.id;
  if (!id) {
    error.value = "Todo not found";
    return;
  }

  submitting.value = true;
  try {
    await updateTodo(id, result.output);
    await router.replace("/");
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to update todo";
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
        Update todo
      </legend>

      <form class="grid gap-3" @submit.prevent="handleUpdate">
        <label class="label grid">
          Title:
          <input v-model="title" type="text" class="input w-full" required>
        </label>
        <label class="label grid">
          Description:
          <textarea
            v-model="description"
            class="textarea w-full min-h-32 resize-y"
            rows="4"
            placeholder="Add details (optional)"
          />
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
          {{ submitting ? "Updating..." : "Update todo" }}
        </button>
      </form>
      <p class="mt-3">
        <RouterLink to="/" class="link flex place-items-center">
          Back to Homepage
        </RouterLink>
      </p>
    </fieldset>
  </main>
</template>
