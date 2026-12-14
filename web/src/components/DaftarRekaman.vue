<script setup lang="ts">
import TampilanData from './TampilanData.vue'

// Daftar baris seragam. Mode Daftar: satu kartu berisi baris bersekat; mode Kartu: tiap baris jadi kartu.
// Isi `<li>` cukup tata letak (nama di kiri, aksi di kanan); batas, jarak, dan latar diatur di sini.
defineOptions({ inheritAttrs: false })
defineProps<{ resource: string; label: string; judul?: string; jumlah?: number }>()
</script>

<template>
  <TampilanData :resource="resource" :label="label" :judul="judul" :jumlah="jumlah">
    <template #default="{ mode, desktop }">
      <ul v-bind="$attrs" class="daftar-rekaman" :class="mode === 'kartu' ? ['daftar-rekaman-kartu', desktop && 'daftar-rekaman-lebar'] : 'daftar-rekaman-daftar'">
        <slot />
      </ul>
    </template>
  </TampilanData>
</template>

<style scoped>
.daftar-rekaman { display: grid; min-width: 0; }
.daftar-rekaman > :slotted(li) { min-width: 0; overflow-wrap: anywhere; }

.daftar-rekaman-daftar {
  border: 1px solid var(--border);
  border-radius: var(--radius-xl);
  background: var(--card);
  overflow: hidden;
}
.daftar-rekaman-daftar > :slotted(li) { padding: .875rem 1.25rem; }
.daftar-rekaman-daftar > :slotted(li:not(:first-child)) { border-top: 1px solid var(--border); }

.daftar-rekaman-kartu { gap: .875rem; }
.daftar-rekaman-kartu.daftar-rekaman-lebar { grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr)); }
.daftar-rekaman-kartu > :slotted(li) {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  justify-content: flex-start;
  border: 1px solid var(--border);
  border-radius: var(--radius-xl);
  background: var(--card);
  padding: 1.25rem;
  gap: .75rem;
}
</style>
