<script setup lang="ts">
import { Store } from '@lucide/vue'
import { aplikasi } from '@/lib/aplikasi'

// Logo dan nama aplikasi (dari Pengaturan sistem → Aplikasi). `ikonKotak`: kotak berlatar di belakang ikon bawaan.
defineProps<{ tanpaNama?: boolean; kotak?: 'primer' | 'aksen' }>()
</script>

<template>
  <span class="inline-flex items-center gap-2" data-testid="merek">
    <img v-if="aplikasi.logoUrl" :src="aplikasi.logoUrl" :alt="tanpaNama ? aplikasi.nama : ''" class="size-8 shrink-0 rounded-lg object-contain" />
    <span v-else-if="kotak" class="grid size-8 shrink-0 place-items-center rounded-lg" :class="kotak === 'primer' ? 'bg-primary text-primary-foreground' : 'bg-accent text-accent-foreground'"><Store :size="18" aria-hidden="true" /></span>
    <Store v-else :size="20" class="text-primary" aria-hidden="true" />
    <span v-if="!tanpaNama" class="min-w-0 truncate"><slot>{{ aplikasi.nama }}</slot></span>
  </span>
</template>
