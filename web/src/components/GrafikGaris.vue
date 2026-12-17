<script setup lang="ts">
import { computed, ref } from 'vue'

// Grafik garis SVG tanpa pustaka: garis sampel, area tipis, batas aman (hijau) & bahaya (merah), titik berwarna menurut zona.
const props = defineProps<{ judul: string; satuan?: string; nilai: (number | null)[]; waktu: string[]; maks?: number | null; aman?: number | null; bahaya?: number | null; kecil?: boolean }>()
const L = 300
const T = computed(() => (props.kecil ? 60 : 120))
const ada = computed(() => props.nilai.filter((v): v is number => v != null))
const atas = computed(() => props.maks ?? Math.max(1, ...ada.value, props.bahaya ?? 0) * 1.1)
const x = (i: number) => (props.nilai.length < 2 ? L : (i / (props.nilai.length - 1)) * L)
const y = (v: number) => T.value - (Math.min(v, atas.value) / atas.value) * (T.value - 4) - 2
const titik = computed(() => props.nilai.map((v, i) => (v == null ? null : { x: x(i), y: y(v), v, i })).filter((t) => t !== null))
const garis = computed(() => titik.value.map((t, i) => `${i ? 'L' : 'M'}${t.x.toFixed(1)},${t.y.toFixed(1)}`).join(''))
const area = computed(() => (titik.value.length ? `${garis.value}L${titik.value.at(-1)?.x},${T.value}L${titik.value[0]?.x},${T.value}Z` : ''))
const zona = (v: number) => (props.bahaya != null && v >= props.bahaya ? 'bahaya' : props.aman != null && v >= props.aman ? 'waspada' : 'aman')
const WARNA = { aman: '#16a34a', waspada: '#d97706', bahaya: '#dc2626' }
const fmt = (v: number | null | undefined) => (v == null ? '—' : `${v.toLocaleString('id-ID', { maximumFractionDigits: 1 })}${props.satuan ?? ''}`)
const jam = (w?: string) => (w ? new Date(w).toLocaleTimeString('id-ID') : '')
const kini = computed(() => titik.value.at(-1)?.v ?? null)
const ringkas = computed(() => {
  const a = ada.value
  if (!a.length) return `${props.judul}: belum ada data.`
  return `${props.judul}: sekarang ${fmt(kini.value)}, minimum ${fmt(Math.min(...a))}, rata-rata ${fmt(a.reduce((s, v) => s + v, 0) / a.length)}, maksimum ${fmt(Math.max(...a))}, dari ${a.length} sampel.`
})
const pilih = ref<number | null>(null)
const tip = computed(() => titik.value.find((t) => t.i === pilih.value) ?? null)
function arah(e: KeyboardEvent) {
  const n = titik.value.length
  if (!n) return
  const p = titik.value.findIndex((t) => t.i === pilih.value)
  const ke = { ArrowRight: p + 1, ArrowLeft: p < 0 ? n - 1 : p - 1, Home: 0, End: n - 1 }[e.key]
  if (ke === undefined) return
  e.preventDefault()
  pilih.value = titik.value[Math.max(0, Math.min(n - 1, ke))]?.i ?? null
}
function arahkan(e: MouseEvent) {
  const r = (e.currentTarget as SVGElement).getBoundingClientRect()
  const px = ((e.clientX - r.left) / (r.width || 1)) * L
  pilih.value = titik.value.reduce<{ i: number; d: number } | null>((b, t) => (b && b.d <= Math.abs(t.x - px) ? b : { i: t.i, d: Math.abs(t.x - px) }), null)?.i ?? null
}
</script>

<template>
  <figure class="kartu flex flex-col gap-2 p-4" :data-testid="`grafik-${judul}`">
    <figcaption class="flex items-baseline justify-between gap-2">
      <span class="text-sm text-muted-foreground">{{ judul }}</span>
      <span class="font-bold tabular-nums" :class="kecil ? 'text-base' : 'text-2xl'" :style="kini != null && !kecil ? { color: WARNA[zona(kini)] } : undefined">{{ fmt(kini) }}</span>
    </figcaption>
    <div class="relative">
      <svg :viewBox="`0 0 ${L} ${T}`" preserveAspectRatio="none" class="w-full overflow-visible rounded bg-muted/40 outline-none focus-visible:ring-2 focus-visible:ring-primary" :style="{ height: kecil ? '60px' : '140px' }" tabindex="0" role="img" :aria-label="`${ringkas} Panah kiri/kanan untuk melihat tiap sampel.`" @mousemove="arahkan" @mouseleave="pilih = null" @keydown="arah" @blur="pilih = null">
        <path v-if="area" :d="area" class="fill-primary/10" />
        <g v-if="aman != null" data-testid="garis-aman">
          <line x1="0" :x2="L" :y1="y(aman)" :y2="y(aman)" stroke="#16a34a" stroke-dasharray="4 3" vector-effect="non-scaling-stroke" />
          <text x="2" :y="y(aman) - 2" font-size="8" fill="#16a34a">aman {{ fmt(aman) }}</text>
        </g>
        <g v-if="bahaya != null" data-testid="garis-bahaya">
          <line x1="0" :x2="L" :y1="y(bahaya)" :y2="y(bahaya)" stroke="#dc2626" stroke-dasharray="4 3" vector-effect="non-scaling-stroke" />
          <text x="2" :y="y(bahaya) - 2" font-size="8" fill="#dc2626">bahaya {{ fmt(bahaya) }}</text>
        </g>
        <path :d="garis" fill="none" class="stroke-primary" stroke-width="1.5" vector-effect="non-scaling-stroke" />
        <circle v-if="titik.length" :cx="titik.at(-1)?.x" :cy="titik.at(-1)?.y" r="3" :fill="WARNA[zona(kini ?? 0)]" />
        <circle v-if="tip" :cx="tip.x" :cy="tip.y" r="3.5" :fill="WARNA[zona(tip.v)]" stroke="white" />
      </svg>
      <p v-if="tip" class="pointer-events-none absolute top-1 right-1 rounded border bg-background px-2 py-1 text-xs shadow" role="status">{{ jam(waktu[tip.i]) }} · {{ fmt(tip.v) }}</p>
    </div>
    <p class="sr-only">{{ ringkas }}</p>
  </figure>
</template>
