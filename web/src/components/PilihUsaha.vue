<script setup lang="ts">
import { SelectDropdown } from '@idds/vue'
import Bidang from '../Bidang.vue'
import BilahAlat from './BilahAlat.vue'

// Pemilih usaha untuk akun yang memegang beberapa usaha (menu Pengguna dan Pengaturan usaha). Satu usaha: tidak tampil.
defineProps<{ usaha: { id: string; nama: string }[] }>()
const dipilih = defineModel<string>({ default: '' })
</script>

<template>
  <BilahAlat v-if="usaha.length > 1">
    <template #cari>
      <Bidang label="Usaha" class="min-w-0 flex-1">
        <SelectDropdown v-model="dipilih" :options="usaha.map((u, i) => ({ value: i === 0 ? '' : u.id, label: u.nama }))" searchable mandatory-selected placeholder="Pilih usaha" aria-label="Usaha" />
      </Bidang>
    </template>
  </BilahAlat>
</template>
