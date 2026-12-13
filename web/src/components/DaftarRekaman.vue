<script setup lang="ts">
import TampilanData from './TampilanData.vue'

defineOptions({ inheritAttrs: false })
defineProps<{ resource: string; label: string }>()
</script>

<template>
  <TampilanData :resource="resource" :label="label">
    <template #toolbar><slot name="toolbar" /></template>
    <template #default="{ mode, desktop }">
      <ul v-bind="$attrs" class="daftar-rekaman" :class="{ 'daftar-rekaman-kartu': mode === 'kartu', 'daftar-rekaman-lebar': desktop }">
        <slot />
      </ul>
    </template>
  </TampilanData>
</template>

<style scoped>
.daftar-rekaman {
  display: grid;
  row-gap: .5rem;
}

.daftar-rekaman-kartu {
  gap: .875rem;
}

.daftar-rekaman-kartu.daftar-rekaman-lebar {
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr));
}

.daftar-rekaman > :slotted(li) {
  min-width: 0;
  overflow-wrap: anywhere;
}

.daftar-rekaman-kartu > :slotted(li) {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  justify-content: flex-start;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--card);
  padding: 1rem;
  gap: .75rem;
}
</style>
