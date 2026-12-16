<script setup lang="ts">
import { aturBahasa, aturTema, bahasa, type Bahasa, t, type Tema, tema } from '@/lib/tampilan'

// Pilihan tema dan bahasa. `ringkas`: dua pilihan sebaris tanpa judul (bilah atas halaman Masuk).
defineProps<{ ringkas?: boolean }>()
</script>

<template>
  <div :class="ringkas ? 'flex items-center gap-2' : 'flex flex-col gap-3 sm:flex-row'">
    <label :class="ringkas ? '' : 'flex flex-1 flex-col gap-1 text-sm font-medium'">
      <span :class="ringkas && 'sr-only'">{{ t('Tema') }}</span>
      <select class="isian" :class="ringkas && 'w-auto min-h-10 py-1.5'" data-testid="pilih-tema" :value="tema" @change="aturTema(($event.target as HTMLSelectElement).value as Tema)">
        <option value="terang">{{ t('Terang') }}</option>
        <option value="gelap">{{ t('Gelap') }}</option>
        <option value="sistem">{{ t('Ikuti sistem') }}</option>
      </select>
    </label>
    <label :class="ringkas ? '' : 'flex flex-1 flex-col gap-1 text-sm font-medium'">
      <span :class="ringkas && 'sr-only'">{{ t('Bahasa') }}</span>
      <select class="isian" :class="ringkas && 'w-auto min-h-10 py-1.5'" data-testid="pilih-bahasa" :value="bahasa" @change="aturBahasa(($event.target as HTMLSelectElement).value as Bahasa)">
        <option value="id">Indonesia</option>
        <option value="en">English</option>
      </select>
    </label>
  </div>
</template>
