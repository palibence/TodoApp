<script setup lang="ts">
import { Plus } from "@lucide/vue";
import { useRouter } from "vue-router";

const router = useRouter();
</script>

<template>
  <div class="hero h-full -translate-y-25">
    <div class="hero-content text-center h-full">
      <div class="max-w-md">
        <h1 class="text-5xl font-bold">
          You don't have todos yet.
        </h1>
        <button class="btn btn-primary mt-6" @click="router.push('/todos/add')">
          <Plus />
          Create todo
        </button>
      </div>
    </div>
  </div>
</template>
