<script setup lang="ts">
import * as v from "valibot";
import { ref } from "vue";
import { useRouter } from "vue-router";
import { createTodo } from "../api/todos";
import { CreateTodoSchema } from "../validation/todos";

const router = useRouter();
const title = ref("");
const description = ref("");
const error = ref("");
const validationErrors = ref<Array<string>>([]);
const submitting = ref(false);

async function handleAdd() {
  error.value = "";
  validationErrors.value = [];
  const result = v.safeParse(CreateTodoSchema, {
    title: title.value,
    description: description.value,
  });
  if (!result.success) {
    validationErrors.value = result.issues.map(issue => issue.message);
    return;
  }

  submitting.value = true;
  try {
    await createTodo(result.output);
    await router.replace("/");
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to add todo";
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
        Add todo
      </legend>

      <form class="grid gap-3" @submit.prevent="handleAdd">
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
          {{ submitting ? "Adding..." : "Add todo" }}
        </button>
      </form>
      <p class="mt-3">
        <RouterLink to="/" class="link">Back to Homepage</RouterLink>
      </p>
    </fieldset>
  </main>
</template>
