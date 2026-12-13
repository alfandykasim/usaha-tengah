<script setup lang="ts">
// Toolbar data seragam: filter di kiri (slot bawaan), ekspor di kanan.
</script>

<template>
  <div class="flex flex-wrap items-start justify-between gap-3">
    <div class="flex min-w-0 flex-wrap gap-3"><slot /></div>
    <div v-if="$slots.ekspor" class="shrink-0"><slot name="ekspor" /></div>
  </div>
</template>
