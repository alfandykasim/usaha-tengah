<script setup lang="ts">
// Wadah seragam untuk tabel/daftar: judul opsional, status memuat dan kosong yang sama di semua menu.
defineProps<{ judul?: string; memuat?: boolean; kosong?: boolean; pesanKosong?: string; datax?: string }>()
</script>

<template>
  <section class="kartu overflow-x-auto p-4" :aria-busy="memuat || undefined" :data-testid="datax">
    <h2 v-if="judul" class="mb-3 font-semibold">{{ judul }}</h2>
    <p v-if="memuat" role="status" class="text-sm text-muted-foreground">Memuat…</p>
    <p v-else-if="kosong" class="text-sm text-muted-foreground">{{ pesanKosong ?? 'Belum ada data pada periode atau kantor ini.' }}</p>
    <slot v-else />
  </section>
</template>
