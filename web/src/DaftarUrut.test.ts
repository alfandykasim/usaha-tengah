import { mount } from '@vue/test-utils'
import { expect, test } from 'vitest'
import { reactive } from 'vue'
import DaftarUrut from './components/DaftarUrut.vue'

const pasang = (items: string[]) =>
  mount(DaftarUrut, {
    props: { items, label: 'butir' },
    slots: { default: '<template #default="{ item }">{{ item }}</template>' },
  })

test('panah menukar urutan dan tombol batas dinonaktifkan', async () => {
  const items = reactive(['a', 'b', 'c'])
  const w = pasang(items)
  expect(
    w.get('[aria-label="Naikkan butir 1"]').attributes('disabled'),
  ).toBeDefined()
  expect(
    w.get('[aria-label="Turunkan butir 3"]').attributes('disabled'),
  ).toBeDefined()
  await w.get('[aria-label="Turunkan butir 1"]').trigger('click')
  expect([...items]).toEqual(['b', 'a', 'c'])
})

test('seret pegangan ke baris lain: baris menempati posisi baris tujuan', async () => {
  const items = reactive(['a', 'b', 'c'])
  const w = pasang(items)
  await w
    .get('[aria-label="Seret untuk memindahkan butir 1"]')
    .trigger('dragstart')
  await w.findAll('li')[1].trigger('drop')
  expect([...items]).toEqual(['b', 'a', 'c'])
  await w
    .get('[aria-label="Seret untuk memindahkan butir 3"]')
    .trigger('dragstart')
  await w.findAll('li')[0].trigger('drop')
  expect([...items]).toEqual(['c', 'b', 'a'])
})
