<script setup lang="ts">
import { useConfirmation } from '@idds/vue'
import { onBeforeUnmount } from 'vue'
import { pasangKonfirmasi } from '@/lib/konfirmasi'

// Dipasang sekali di dalam ConfirmationProvider; menyalurkan konfirmasi dari lib/konfirmasi ke dialog IDDS.
const { confirm } = useConfirmation()
pasangKonfirmasi((o) =>
  confirm({
    title: o.judul,
    message: o.pesan,
    confirmText: o.ok ?? 'Ya, lanjutkan',
    cancelText: o.batal ?? 'Batal',
    confirmClassName: o.bahaya ? 'bg-red-600 hover:bg-red-600/90 text-white' : undefined,
  }),
)
onBeforeUnmount(() => pasangKonfirmasi(null))
</script>

<template><span hidden /></template>
