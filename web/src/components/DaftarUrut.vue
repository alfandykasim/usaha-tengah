<script lang="ts">
// Keadaan seret dipakai bersama semua DaftarUrut supaya baris bisa pindah antardaftar yang `grup`-nya sama.
interface Asal { grup?: string; items: unknown[]; dari: number }
interface Penerima { items: unknown[]; grup?: string; terima: (ke: number) => void; sorot: (i: number) => void }
const bersama: { asal: Asal | null } = { asal: null }
const penerima = new WeakMap<HTMLElement, Penerima>()
</script>

<script setup lang="ts" generic="T">
import { ArrowDown, ArrowUp, GripVertical } from '@lucide/vue'
import { onMounted, onUnmounted, ref, watch } from 'vue'

// Daftar yang urutannya bisa disusun (pola admin-hierarchy-builder): pegangan seret ⠿ + panah naik/turun sebagai alternatif.
// Susunan hanya mengubah draf di memori; tidak ada request. Disimpan bersama tombol simpan form induknya.
// Daftar dengan `grup` sama bisa saling menerima baris (mis. isi paket dipindah antarpaket, seluruh isinya ikut).
// Seret: mouse memakai HTML5 drag-drop; layar sentuh memakai pointer events pada pegangan (tanpa dependensi). Panah tetap tersedia.
const props = defineProps<{ items: T[]; grup?: string; label: string }>()
const ul = ref<{ $el: HTMLElement } | null>(null)
const sentuh = ref(false) // setelah sentuhan pertama, pegangan tidak lagi `draggable` agar tidak bentrok dengan seret bawaan peramban
const sasaran = ref(-1)
const diseret = ref<unknown[] | null>(null)
const dariIdx = ref(-1)
const mendarat = ref(-1)
let waktuMendarat: ReturnType<typeof setTimeout> | undefined
// Baris yang baru dipindah berkedip sebentar di posisi barunya supaya mata mengikuti ke mana ia pergi.
function tandai(i: number) {
  mendarat.value = -1
  clearTimeout(waktuMendarat)
  requestAnimationFrame(() => {
    mendarat.value = i
    waktuMendarat = setTimeout(() => (mendarat.value = -1), 700)
  })
}

// Kunci stabil per baris supaya TransitionGroup bisa menganimasikan perpindahan (FLIP).
// Objek memakai WeakMap; teks memakai larik kunci paralel yang ikut dipindah bersama barisnya.
let nomor = 0
const peta = new WeakMap<object, number>()
const kunciTeks: number[] = []
const kunci = (item: unknown, i: number) => {
  if (typeof item === 'object' && item) {
    if (!peta.has(item)) peta.set(item, ++nomor)
    return peta.get(item) as number
  }
  while (kunciTeks.length <= i) kunciTeks.push(++nomor)
  return kunciTeks[i]
}
watch(() => props.items.length, (n) => kunciTeks.splice(n))

function geser(dari: number, ke: number) {
  if (ke < 0 || ke >= props.items.length) return
  props.items.splice(ke, 0, ...props.items.splice(dari, 1))
  kunciTeks.splice(ke, 0, ...kunciTeks.splice(dari, 1))
  tandai(ke)
}
function mulai(e: DragEvent, dari: number) {
  bersama.asal = { grup: props.grup, items: props.items, dari }
  diseret.value = props.items
  dariIdx.value = dari
  e.dataTransfer?.setData('text/plain', String(dari))
  // Pratinjau seret berupa salinan baris yang terangkat (bayangan + sedikit miring), bukan potongan layar polos.
  const baris = (e.currentTarget as HTMLElement).closest('li')
  if (baris && e.dataTransfer) {
    const salinan = baris.cloneNode(true) as HTMLElement
    Object.assign(salinan.style, { position: 'fixed', top: '-1000px', left: '-1000px', width: `${baris.offsetWidth}px`, transform: 'rotate(1.5deg) scale(1.02)', boxShadow: '0 12px 28px rgba(0,0,0,.25)', opacity: '.95' })
    document.body.appendChild(salinan)
    e.dataTransfer.setDragImage(salinan, 24, 24)
    setTimeout(() => salinan.remove())
  }
  if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move'
}
function boleh() {
  const a = bersama.asal
  return !!a && (a.items === props.items || (!!props.grup && a.grup === props.grup))
}
function selesai() {
  sasaran.value = -1
  diseret.value = null
  dariIdx.value = -1
}
function lepas(ke: number) {
  selesai()
  const a = bersama.asal
  if (!boleh() || !a) return
  bersama.asal = null
  if (a.items === props.items) {
    geser(a.dari, ke) // baris yang diseret menempati posisi baris tujuan (turun maupun naik)
    return
  }
  const [baris] = a.items.splice(a.dari, 1)
  const pos = Math.min(Math.max(ke, 0), props.items.length)
  props.items.splice(pos, 0, baris as T)
  tandai(pos)
}

// Seret sentuh/pena: pegangan menangkap gerakan jari; baris di bawah jari dicari lewat elementFromPoint dan ditandai.
let sorotTerakhir: Penerima | null = null
function tujuanDi(x: number, y: number) {
  const li = document.elementFromPoint(x, y)?.closest<HTMLElement>('li[data-urut]')
  const daftar = li?.parentElement ? penerima.get(li.parentElement) : undefined
  return li && daftar ? { daftar, i: Number(li.dataset.urut) } : null
}
function mulaiSentuh(e: PointerEvent, dari: number) {
  if (e.pointerType === 'mouse') return
  sentuh.value = true
  e.preventDefault()
  bersama.asal = { grup: props.grup, items: props.items, dari }
  diseret.value = props.items
  dariIdx.value = dari
  const gulir = (y: number) => {
    // Gulir otomatis bila jari dekat tepi layar.
    if (y < 70) window.scrollBy(0, -14)
    else if (y > window.innerHeight - 70) window.scrollBy(0, 14)
  }
  const gerak = (ev: PointerEvent) => {
    gulir(ev.clientY)
    const t = tujuanDi(ev.clientX, ev.clientY)
    const boleh = t && bersama.asal && (t.daftar.items === bersama.asal.items || (!!bersama.asal.grup && t.daftar.grup === bersama.asal.grup))
    if (sorotTerakhir && sorotTerakhir !== t?.daftar) sorotTerakhir.sorot(-1)
    sorotTerakhir = boleh ? t.daftar : null
    if (boleh) t.daftar.sorot(t.i)
  }
  const bersihkan = () => {
    window.removeEventListener('pointermove', gerak)
    window.removeEventListener('pointerup', akhir)
    window.removeEventListener('pointercancel', batal)
    sorotTerakhir?.sorot(-1)
    sorotTerakhir = null
    selesai()
  }
  const akhir = (ev: PointerEvent) => {
    const t = tujuanDi(ev.clientX, ev.clientY)
    bersihkan()
    if (t && bersama.asal) t.daftar.terima(t.i)
    bersama.asal = null
  }
  const batal = () => {
    bersihkan()
    bersama.asal = null
  }
  window.addEventListener('pointermove', gerak)
  window.addEventListener('pointerup', akhir)
  window.addEventListener('pointercancel', batal)
}

onMounted(() => {
  if (ul.value) penerima.set(ul.value.$el, {
      get items() {
        return props.items
      },
      get grup() {
        return props.grup
      },
      terima: lepas,
      sorot: (i) => (sasaran.value = i),
    })
})
onUnmounted(() => {
  if (ul.value?.$el) penerima.delete(ul.value.$el)
})
</script>

<template>
  <TransitionGroup ref="ul" tag="ul" name="urut" class="flex flex-col gap-2" role="list" :aria-label="label" @dragover.prevent="boleh() && items.length === 0 && (sasaran = 0)" @drop.prevent="items.length === 0 && lepas(0)">
    <li
      v-for="(item, i) in items"
      :key="kunci(item, i)"
      :data-urut="i"
      class="flex items-start gap-2 rounded-lg border bg-card p-2 transition-[border-color,background-color,opacity,box-shadow] duration-150"
      :class="[sasaran === i && 'border-primary bg-accent/40 shadow-md', diseret === items && dariIdx === i && 'opacity-40', mendarat === i && 'urut-mendarat']"
      @dragover.prevent="boleh() && (sasaran = i)"
      @dragleave="sasaran === i && (sasaran = -1)"
      @drop.prevent.stop="lepas(i)"
    >
      <span class="mt-1 flex shrink-0 flex-col items-center gap-0.5">
        <span
          :draggable="!sentuh"
          style="touch-action: none"
          class="grid size-8 cursor-grab place-items-center rounded text-muted-foreground hover:bg-accent active:cursor-grabbing"
          :aria-label="`Seret untuk memindahkan ${label} ${i + 1}`"
          title="Seret untuk mengubah urutan"
          @pointerdown="mulaiSentuh($event, i)"
          @dragstart="mulai($event, i)"
          @dragend="selesai"
        ><GripVertical :size="18" aria-hidden="true" /></span>
      </span>
      <div class="min-w-0 flex-1"><slot :item="item" :i="i" /></div>
      <span class="flex shrink-0 gap-0.5">
        <button type="button" class="grid size-8 place-items-center rounded hover:bg-accent disabled:opacity-30" :disabled="i === 0" :aria-label="`Naikkan ${label} ${i + 1}`" @click="geser(i, i - 1)"><ArrowUp :size="16" aria-hidden="true" /></button>
        <button type="button" class="grid size-8 place-items-center rounded hover:bg-accent disabled:opacity-30" :disabled="i === items.length - 1" :aria-label="`Turunkan ${label} ${i + 1}`" @click="geser(i, i + 1)"><ArrowDown :size="16" aria-hidden="true" /></button>
      </span>
    </li>
  </TransitionGroup>
</template>

<style scoped>
.urut-move { transition: transform 220ms cubic-bezier(0.22, 1, 0.36, 1); }
.urut-enter-active { transition: opacity 180ms ease, transform 180ms ease; }
.urut-leave-active { transition: opacity 120ms ease; }
.urut-mendarat { animation: urut-mendarat 650ms cubic-bezier(0.22, 1, 0.36, 1); }
@keyframes urut-mendarat {
  0% { transform: scale(1.03); box-shadow: 0 10px 24px rgba(0, 0, 0, .18); background-color: var(--accent); }
  100% { transform: scale(1); box-shadow: none; }
}
.urut-enter-from { opacity: 0; transform: translateY(-6px); }
.urut-leave-to { opacity: 0; }
@media (prefers-reduced-motion: reduce) {
  .urut-move, .urut-enter-active, .urut-leave-active { transition: none; }
  .urut-mendarat { animation: none; }
}
</style>
