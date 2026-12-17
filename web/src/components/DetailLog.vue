<script setup lang="ts">
import { Badge, Button } from '@idds/vue'
import { Copy, X } from '@lucide/vue'
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue'
import { api } from '@/lib/api'

// Rincian satu log ala Laravel: pesan, konteks (JSON), dan jejak tumpukan bernomor baris. Esc menutup.
export interface BarisLog { id?: number; waktu: string; tingkat: string; sumber: string; pesan: string; konteks?: Record<string, unknown> | null; ada_jejak?: boolean }
const props = defineProps<{ baris: BarisLog }>()
const emit = defineEmits<{ tutup: [] }>()
const rinci = ref<BarisLog>(props.baris)
const galat = ref('')
const memuat = ref(props.baris.id != null)
const kotak = ref<HTMLElement | null>(null)
let fokusAwal: Element | null = null

onMounted(async () => {
  fokusAwal = document.activeElement
  document.addEventListener('keydown', esc)
  await nextTick()
  kotak.value?.focus()
  if (props.baris.id == null) return
  try {
    rinci.value = await api<BarisLog>(`/admin/sistem/log/${props.baris.id}`)
  } catch (e) {
    galat.value = (e as Error).message
  } finally {
    memuat.value = false
  }
})
onUnmounted(() => {
  document.removeEventListener('keydown', esc)
  ;(fokusAwal as HTMLElement | null)?.focus?.()
})
const esc = (e: KeyboardEvent) => e.key === 'Escape' && emit('tutup')

const konteks = computed(() => {
  const { jejak: _, ...sisa } = rinci.value.konteks ?? {}
  return Object.keys(sisa).length ? sisa : null
})
const jejak = computed(() => {
  const j = rinci.value.konteks?.jejak
  return typeof j === 'string' && j ? j.split('\n') : null
})
const lokasi = computed(() => String(rinci.value.konteks?.lokasi ?? ''))
// Pewarnaan JSON sederhana: kunci, teks, angka/boolean.
const json = computed(() =>
  JSON.stringify(konteks.value, null, 2).split(/("(?:\\.|[^"\\])*"(?:\s*:)?|\b-?\d+(?:\.\d+)?\b|\btrue\b|\bfalse\b|\bnull\b)/g).map((t) => ({ t, k: /^".*:$/s.test(t) ? 'text-sky-700 dark:text-sky-300' : t.startsWith('"') ? 'text-emerald-700 dark:text-emerald-300' : /^(-?\d|true|false|null)/.test(t) ? 'text-amber-700 dark:text-amber-300' : '' })),
)
const disalin = ref(false)
async function salin() {
  await navigator.clipboard?.writeText(jejak.value?.join('\n') ?? '')
  disalin.value = true
  setTimeout(() => (disalin.value = false), 2000)
}
const warna = (t: string): 'error' | 'warning' | 'neutral' => (t === 'ERROR' ? 'error' : t === 'WARN' ? 'warning' : 'neutral')
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-end justify-center bg-black/50 sm:items-center sm:p-4" @click.self="emit('tutup')">
    <div ref="kotak" role="dialog" aria-modal="true" aria-labelledby="judul-detail-log" tabindex="-1" class="flex max-h-[90vh] w-full max-w-4xl flex-col gap-4 overflow-y-auto rounded-t-xl border bg-background p-5 shadow-xl outline-none sm:rounded-xl" data-testid="detail-log">
      <header class="flex items-start gap-3">
        <div class="flex min-w-0 flex-1 flex-col gap-1">
          <h2 id="judul-detail-log" class="flex flex-wrap items-center gap-2 text-lg font-semibold"><Badge :variant="warna(rinci.tingkat)" size="sm">{{ rinci.tingkat }}</Badge>{{ new Date(rinci.waktu).toLocaleString('id-ID') }}</h2>
          <p class="font-mono text-xs break-all text-muted-foreground">{{ rinci.sumber }}<template v-if="lokasi"> · {{ lokasi }}</template></p>
        </div>
        <button type="button" class="grid size-11 shrink-0 place-items-center rounded-lg hover:bg-muted" aria-label="Tutup rincian log" @click="emit('tutup')"><X :size="20" aria-hidden="true" /></button>
      </header>
      <p v-if="memuat" class="text-sm text-muted-foreground" role="status">Memuat rincian…</p>
      <p v-if="galat" class="text-sm text-destructive" role="alert">{{ galat }}</p>
      <section aria-label="Pesan">
        <h3 class="mb-1 text-sm font-semibold">Pesan</h3>
        <pre class="overflow-x-auto rounded-lg bg-muted p-3 text-xs whitespace-pre-wrap break-all"><code>{{ rinci.pesan }}</code></pre>
      </section>
      <section v-if="konteks" aria-label="Konteks">
        <h3 class="mb-1 text-sm font-semibold">Konteks</h3>
        <pre class="overflow-x-auto rounded-lg bg-muted p-3 text-xs" data-testid="konteks-log"><code><span v-for="(b, i) in json" :key="i" :class="b.k">{{ b.t }}</span></code></pre>
      </section>
      <section v-if="jejak" aria-label="Jejak tumpukan">
        <div class="mb-1 flex items-center justify-between gap-2">
          <h3 class="text-sm font-semibold">Jejak tumpukan (stack trace)</h3>
          <Button hierarchy="secondary" size="sm" :prefix-icon="Copy" @click="salin">{{ disalin ? 'Tersalin' : 'Salin' }}</Button>
        </div>
        <pre class="max-h-80 overflow-auto rounded-lg bg-muted p-3 text-xs" data-testid="jejak-log" tabindex="0" aria-label="Isi jejak tumpukan"><code><span v-for="(l, i) in jejak" :key="i" class="block"><span class="mr-3 inline-block w-8 text-right text-muted-foreground select-none" aria-hidden="true">{{ i + 1 }}</span>{{ l }}</span></code></pre>
      </section>
    </div>
  </div>
</template>
