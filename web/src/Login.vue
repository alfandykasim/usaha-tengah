<script setup lang="ts">
import { ref } from 'vue'
import { Button } from '@/components/ui/button'
import { api } from '@/lib/api'

const emit = defineEmits<{ masuk: [] }>()
const email = ref('')
const kataSandi = ref('')
const galat = ref('')

async function masuk() {
  galat.value = ''
  try {
    await api('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email: email.value, kata_sandi: kataSandi.value }),
    })
    emit('masuk')
  } catch (e) {
    galat.value = (e as Error).message
  }
}
</script>

<template>
  <form class="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-3 px-4" @submit.prevent="masuk">
    <h1 class="text-2xl font-semibold">Masuk</h1>
    <input v-model="email" type="email" required placeholder="Email" class="rounded border px-3 py-2" />
    <input v-model="kataSandi" type="password" required placeholder="Kata sandi" class="rounded border px-3 py-2" />
    <p v-if="galat" role="alert" class="text-sm text-red-600">{{ galat }}</p>
    <Button type="submit">Masuk</Button>
  </form>
</template>
