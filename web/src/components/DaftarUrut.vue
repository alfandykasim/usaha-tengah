<script setup lang="ts" generic="T">
import { ArrowDown, ArrowUp, GripVertical } from '@lucide/vue'
import { ref } from 'vue'

// Daftar yang urutannya bisa disusun (pola admin-hierarchy-builder): pegangan seret ⠿ + panah naik/turun sebagai alternatif.
// Susunan hanya mengubah draf di memori; tidak ada request. Disimpan bersama tombol simpan form induknya.
// Daftar dengan `grup` sama bisa saling menerima baris (mis. isi paket dipindah antarpaket, seluruh isinya ikut).
// shortcut: seret memakai HTML5 drag-drop (tanpa dependensi), tidak jalan di layar sentuh; di ponsel pakai panah.
const props = defineProps<{ items: T[]; grup?: string; label: string }>()
let asal: { grup?: string; items: unknown[]; dari: number } | null = null
const sasaran = ref(-1)

function geser(dari: number, ke: number) {
  if (ke < 0 || ke >= props.items.length) return
  props.items.splice(ke, 0, ...props.items.splice(dari, 1))
}
function mulai(e: DragEvent, dari: number) {
  asal = { grup: props.grup, items: props.items, dari }
  e.dataTransfer?.setData('text/plain', String(dari))
  if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move'
}
function boleh() {
  return !!asal && (asal.items === props.items || (!!props.grup && asal.grup === props.grup))
}
function lepas(ke: number) {
  sasaran.value = -1
  if (!boleh() || !asal) return
  const [baris] = asal.items.splice(asal.dari, 1)
  const tujuan = asal.items === props.items && asal.dari < ke ? ke - 1 : ke
  props.items.splice(Math.min(Math.max(tujuan, 0), props.items.length), 0, baris as T)
  asal = null
}
</script>

<template>
  <ul class="flex flex-col gap-2" role="list" :aria-label="label" @dragover.prevent="boleh() && items.length === 0 && (sasaran = 0)" @drop.prevent="items.length === 0 && lepas(0)">
    <li
      v-for="(item, i) in items"
      :key="i"
      class="flex items-start gap-2 rounded-lg border bg-card p-2 transition-colors"
      :class="sasaran === i && 'border-primary bg-accent/40'"
      @dragover.prevent="boleh() && (sasaran = i)"
      @dragleave="sasaran === i && (sasaran = -1)"
      @drop.prevent.stop="lepas(i)"
    >
      <span class="mt-1 flex shrink-0 flex-col items-center gap-0.5">
        <span
          draggable="true"
          class="grid size-8 cursor-grab place-items-center rounded text-muted-foreground hover:bg-accent active:cursor-grabbing"
          :aria-label="`Seret untuk memindahkan ${label} ${i + 1}`"
          title="Seret untuk mengubah urutan"
          @dragstart="mulai($event, i)"
          @dragend="sasaran = -1"
        ><GripVertical :size="18" aria-hidden="true" /></span>
      </span>
      <div class="min-w-0 flex-1"><slot :item="item" :i="i" /></div>
      <span class="flex shrink-0 gap-0.5">
        <button type="button" class="grid size-8 place-items-center rounded hover:bg-accent disabled:opacity-30" :disabled="i === 0" :aria-label="`Naikkan ${label} ${i + 1}`" @click="geser(i, i - 1)"><ArrowUp :size="16" aria-hidden="true" /></button>
        <button type="button" class="grid size-8 place-items-center rounded hover:bg-accent disabled:opacity-30" :disabled="i === items.length - 1" :aria-label="`Turunkan ${label} ${i + 1}`" @click="geser(i, i + 1)"><ArrowDown :size="16" aria-hidden="true" /></button>
      </span>
    </li>
  </ul>
</template>
