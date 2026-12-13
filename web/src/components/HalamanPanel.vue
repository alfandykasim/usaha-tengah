<script setup lang="ts">
import { Alert } from '@idds/vue'

// Kerangka seragam setiap menu: judul + deskripsi + aksi utama, (tab), (toolbar), pesan galat/info, lalu isi.
defineProps<{ judul: string; deskripsi?: string; galat?: string; info?: string; lebar?: 'sempit' | 'normal' }>()
</script>

<template>
  <main class="mx-auto flex flex-col gap-6 px-4 py-6 lg:px-8" :class="lebar === 'sempit' ? 'max-w-3xl' : 'max-w-6xl'">
    <header class="flex flex-wrap items-start justify-between gap-3">
      <div class="min-w-0">
        <h1>{{ judul }}</h1>
        <p v-if="deskripsi" class="text-sm text-muted-foreground">{{ deskripsi }}</p>
      </div>
      <div v-if="$slots.aksi" class="action-group lg:justify-end"><slot name="aksi" /></div>
    </header>
    <slot name="tab" />
    <slot name="alat" />
    <Alert v-if="galat" role="alert" variant="critical" :message="galat" />
    <Alert v-if="info" role="status" variant="success" :message="info" />
    <slot />
  </main>
</template>
