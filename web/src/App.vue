<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'

const status = ref('memeriksa…')

async function cekServer() {
  try {
    status.value = (await fetch('/health')).ok
      ? 'server aktif'
      : 'server bermasalah'
  } catch {
    status.value = 'server tidak terjangkau'
  }
}

onMounted(cekServer)
</script>

<template>
  <main class="mx-auto flex min-h-screen max-w-md flex-col items-center justify-center gap-4">
    <h1 class="text-2xl font-semibold">UsahaCentrall</h1>
    <p data-testid="status">{{ status }}</p>
    <Button @click="cekServer">Periksa lagi</Button>
  </main>
</template>
