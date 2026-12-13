<script setup lang="ts">
// Isian dengan label yang selalu terlihat (placeholder hilang saat mengetik) dan petunjuk singkat.
defineProps<{ label: string; hint?: string }>()
</script>

<template>
  <label class="flex flex-col gap-1.5 text-sm">
    <span class="font-medium">{{ label }}</span>
    <slot />
    <span v-if="hint" class="text-xs text-muted-foreground">{{ hint }}</span>
  </label>
</template>
