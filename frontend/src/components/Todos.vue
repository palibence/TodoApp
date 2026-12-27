<script setup lang="ts">
import type { Todo } from "../api/todos";
import { Plus } from "@lucide/vue";
import { onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { listTodos } from "../api/todos";
import Empty from "./Empty.vue";
import TodoCard from "./TodoCard.vue";

const todos = ref<Array<Todo>>([]);
const error = ref("");

const router = useRouter();

function handleChanged(id: string, completed: boolean) {
  const todo = todos.value.find(item => item.id === id);
  if (todo) {
    todo.completed = completed;
  }
}

function handleDeleted(id: string) {
  todos.value = todos.value.filter(todo => todo.id !== id);
}

onMounted(async () => {
  try {
    todos.value = await listTodos();
  }
  catch (err) {
    error.value = err instanceof Error
      ? err.message
      : "Unable to get todos";
  }
});
</script>

<template>
  <div class="grid grid-rows-[auto_1fr]">
    <p class="text-error">
      {{ error }}
    </p>
    <div v-if="todos.length > 0">
      <button class="btn btn-primary my-4 w-fit" @click="router.push('/todos/add')">
        <Plus size="16" />
        Add todo
      </button>
      <div>
        <h2 class="font-bold text-lg">
          Remaining
        </h2>
        <div class="flex flex-wrap space-x-3 space-y-2 justify-center">
          <div v-for="todo in todos" :key="todo.id">
            <div v-if="!todo.completed">
              <TodoCard
                :id="todo.id"
                :title="todo.title"
                :description="todo.description"
                :completed="todo.completed"
                @changed="handleChanged"
                @deleted="handleDeleted"
              />
            </div>
          </div>
        </div>
      </div>
      <div>
        <h2 class="font-bold text-lg">
          Completed
        </h2>
        <div class="flex flex-wrap space-x-3 space-y-2 justify-center">
          <div v-for="todo in todos" :key="todo.id">
            <div v-if="todo.completed">
              <TodoCard
                :id="todo.id"
                :title="todo.title"
                :description="todo.description"
                :completed="todo.completed"
                @changed="handleChanged"
                @deleted="handleDeleted"
              />
            </div>
          </div>
        </div>
      </div>
    </div>
    <div v-else class="h-full">
      <Empty />
    </div>
  </div>
</template>
