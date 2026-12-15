import { SelectDropdown } from '@idds/vue'
import type { VueWrapper } from '@vue/test-utils'
import { vi } from 'vitest'
import { pasangToast } from './lib/toast'

// SelectDropdown tidak punya <select>; uji memilih nilai lewat event v-model-nya (dicari dari aria-label).
export const pilih = async (w: VueWrapper, label: string, nilai: string) => {
  const c = w
    .findAllComponents(SelectDropdown)
    .find((x) => x.attributes('aria-label') === label)
  if (!c) throw new Error(`SelectDropdown "${label}" tidak ada`)
  c.vm.$emit('update:modelValue', nilai)
  await c.vm.$nextTick()
}
export const adaPilihan = (w: VueWrapper, label: string) =>
  w
    .findAllComponents(SelectDropdown)
    .some((x) => x.attributes('aria-label') === label)
export const opsi = (w: VueWrapper, label: string) =>
  (
    w
      .findAllComponents(SelectDropdown)
      .find((x) => x.attributes('aria-label') === label)
      ?.props('options') ?? []
  ).map((o: { label: string }) => o.label)

/** Menangkap toast; `adaToast(t, 'teks')` memeriksa ada toast yang menyebut teks itu. */
export const pantauToast = () => {
  const t = vi.fn()
  pasangToast(t)
  return t
}
export const adaToast = (t: ReturnType<typeof vi.fn>, teks: string) =>
  t.mock.calls.some(([o]) => `${o.title} ${o.description ?? ''}`.includes(teks))
