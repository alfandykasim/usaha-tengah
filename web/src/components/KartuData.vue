<script setup lang="ts">
// Status memuat dan kosong yang sama untuk semua data. Isi (tabel/daftar) membawa kartunya sendiri.
defineProps<{ memuat?: boolean; kosong?: boolean; pesanKosong?: string; datax?: string }>()
</script>

<template>
  <div class="min-w-0" :aria-busy="memuat || undefined" :data-testid="datax">
    <p v-if="memuat" role="status" class="kartu p-5 text-center text-sm text-muted-foreground">Memuat…</p>
    <p v-else-if="kosong" class="kartu border-dashed p-6 text-center text-sm text-muted-foreground">{{ pesanKosong ?? 'Belum ada data pada periode atau kantor ini.' }}</p>
    <slot v-else />
  </div>
</template>
