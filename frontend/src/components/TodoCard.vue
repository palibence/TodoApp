<script setup lang="ts">
import { Delete } from "@lucide/vue";
import { ref, watch } from "vue";
import { useRouter } from "vue-router";
import { deleteTodo, updateTodo } from "../api/todos";

const props = defineProps<{
  id: string;
  title: string;
  description: string | null;
  completed: boolean;
}>();

const emit = defineEmits<{
  changed: [id: string, completed: boolean];
  deleted: [id: string];
}>();

const router = useRouter();
const completed = ref(props.completed);
const error = ref("");
const pending = ref(false);
let queuedValue: boolean | null = null;
let suppressWatch = false;

watch(completed, (value) => {
  if (!suppressWatch)
    handleChange(value);
}, { flush: "sync" });

async function handleChange(value: boolean) {
  if (pending.value) {
    queuedValue = value;
    return;
  }

  pending.value = true;
  let nextValue = value;
  try {
    while (true) {
      await updateTodo(props.id, { completed: nextValue });
      emit("changed", props.id, nextValue);
      if (queuedValue === null)
        break;
      nextValue = queuedValue;
      queuedValue = null;
    }
  }
  catch {
    queuedValue = null;
    suppressWatch = true;
    completed.value = props.completed;
    suppressWatch = false;
    error.value = "failed to update todo";
  }
  finally {
    pending.value = false;
  }
}

async function handleDelete() {
  try {
    await deleteTodo(props.id);
    emit("deleted", props.id);
  }
  catch {
    error.value = "failed to delete todo";
  }
}
</script>

<template>
  <div class="card bg-base-100 shadow-sm w-96">
    <div class="card-body">
      <h2 class="card-title">
        <button class="link link-hover" @click="router.push(`/todos/update/${props.id}`)">
          {{ props.title }}
        </button>
      </h2>
      <textarea
        :value="props.description ?? ''"
        class="textarea w-full min-h-24 resize-y"
        rows="3"
        aria-label="Todo description"
        readonly
      />
      <label>
        Completed:
        <input
          v-model="completed"
          type="checkbox"
          class="checkbox"
          :checked="props.completed"
          :disabled="pending"
        >
      </label>
      <p v-if="error" class="text-error" role="alert">
        {{ error }}
      </p>
      <div class="card-actions justify-end">
        <button class="btn btn-error" @click="handleDelete">
          <Delete size="16" />
          Delete
        </button>
      </div>
    </div>
  </div>
</template>
