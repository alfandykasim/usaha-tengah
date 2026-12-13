<script setup lang="ts">
import { onMounted, ref } from 'vue'
import Laporan from './Laporan.vue'
import Login from './Login.vue'
import { api } from '@/lib/api'

// null = belum tahu; tanpa sesi → tampilkan login.
const masuk = ref<boolean | null>(null)

onMounted(async () => {
  masuk.value = await api('/auth/saya').then(() => true, () => false)
})
</script>

<template>
  <Laporan v-if="masuk" @keluar="masuk = false" />
  <Login v-else-if="masuk === false" @masuk="masuk = true" />
</template>
