<script setup lang="ts">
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
        <select v-model="dipilih" aria-label="Usaha" class="isian">
          <option v-for="(u, i) in usaha" :key="u.id" :value="i === 0 ? '' : u.id">{{ u.nama }}</option>
        </select>
      </Bidang>
    </template>
  </BilahAlat>
</template>
