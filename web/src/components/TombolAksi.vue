<script setup lang="ts">
import type { Component } from 'vue'
import { Button } from '@idds/vue'

// Tombol aksi baris tabel: ikon saja di layar laptop (teks tetap ada untuk pembaca layar, tooltip lewat `title`),
// ikon dan teks di layar kecil, tempat tombol tampil sebagai kartu.
withDefaults(defineProps<{ ikon: Component; label: string; hierarchy?: 'primary' | 'secondary' }>(), { hierarchy: 'secondary' })
</script>

<template>
  <Button size="sm" :hierarchy="hierarchy" :prefix-icon="ikon" :title="label" class="tombol-aksi"><span class="lg:sr-only">{{ label }}</span></Button>
</template>
