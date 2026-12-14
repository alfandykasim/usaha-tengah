<script setup lang="ts">
// Satu angka ringkasan, sama di semua dasbor dan laporan: ikon + label, angka besar, keterangan.
defineProps<{ label: string; nilai: string | number; keterangan?: string; bahaya?: boolean; ikon?: unknown }>()
</script>

<template>
  <div class="kartu flex flex-col gap-2 p-5">
    <p class="flex items-center gap-2.5 text-sm text-muted-foreground">
      <span v-if="ikon" class="grid size-9 shrink-0 place-items-center rounded-lg bg-accent text-accent-foreground"><component :is="ikon" :size="18" aria-hidden="true" /></span>
      {{ label }}
    </p>
    <p class="text-lg font-bold tabular-nums sm:text-2xl" :class="bahaya && 'text-destructive'">{{ nilai }}</p>
    <p v-if="keterangan || $slots.default" class="text-sm text-muted-foreground"><slot>{{ keterangan }}</slot></p>
  </div>
</template>
