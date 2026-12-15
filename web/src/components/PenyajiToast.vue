<script setup lang="ts">
import { useToast } from '@idds/vue'
import { pasangToast } from '@/lib/toast'

// Dipasang sekali di dalam ToastProvider; menyalurkan toast dari lib/toast ke IDDS.
const { toast } = useToast()
pasangToast((o) => toast({ ...o, position: 'top-middle', duration: 4500 }))
</script>

<template><span hidden /></template>
