<script setup lang="ts">
// Satu angka ringkasan. Dipakai di semua dasbor/ringkasan supaya tampilannya sama.
defineProps<{ label: string; nilai: string | number; keterangan?: string; bahaya?: boolean }>()
</script>

<template>
  <div class="kartu p-4">
    <p class="text-sm text-muted-foreground">{{ label }}</p>
    <p class="mt-1 text-2xl font-bold tabular-nums" :class="bahaya && 'text-destructive'">{{ nilai }}</p>
    <p v-if="keterangan || $slots.default" class="mt-0.5 text-sm text-muted-foreground"><slot>{{ keterangan }}</slot></p>
  </div>
</template>
