<script setup lang="ts">
import Todos from "../components/Todos.vue";
import Welcome from "../components/Welcome.vue";
</script>

<template>
  <main class="p-6 w-full h-dvh">
    <Welcome />
    <Todos class="h-full" />
  </main>
</template>
