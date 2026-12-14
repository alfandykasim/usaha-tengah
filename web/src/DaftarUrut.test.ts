import { flushPromises, mount } from '@vue/test-utils'
import { expect, test, vi } from 'vitest'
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

test('baris pindah antardaftar yang grupnya sama dan tidak ke grup lain', async () => {
  const kiri = reactive(['a', 'b'])
  const kanan = reactive(['x'])
  const lain = reactive(['z'])
  const pasangGrup = (items: string[], grup: string) =>
    mount(DaftarUrut, {
      props: { items, label: 'butir', grup },
      slots: { default: '<template #default="{ item }">{{ item }}</template>' },
      attachTo: document.body,
    })
  const k = pasangGrup(kiri, 'isi')
  const n = pasangGrup(kanan, 'isi')
  const l = pasangGrup(lain, 'lain')
  await k
    .get('[aria-label="Seret untuk memindahkan butir 1"]')
    .trigger('dragstart')
  await n.findAll('li')[0].trigger('drop')
  expect([...kiri]).toEqual(['b'])
  expect([...kanan]).toEqual(['a', 'x'])
  await n
    .get('[aria-label="Seret untuk memindahkan butir 2"]')
    .trigger('dragstart')
  await l.findAll('li')[0].trigger('drop')
  expect([...kanan]).toEqual(['a', 'x'])
  expect([...lain]).toEqual(['z'])
  for (const w of [k, n, l]) w.unmount()
})

test('seret sentuh: jari digeser ke baris lain memindahkan baris, dan tidak memakai seret bawaan', async () => {
  const items = reactive(['a', 'b', 'c'])
  const w = mount(DaftarUrut, {
    props: { items, label: 'butir' },
    slots: { default: '<template #default="{ item }">{{ item }}</template>' },
    attachTo: document.body,
  })
  const baris = w.findAll('li')
  const peta = vi
    .spyOn(document, 'elementFromPoint')
    .mockImplementation((x: number) => baris[x === 1 ? 2 : 0].element)
  await w
    .get('[aria-label="Seret untuk memindahkan butir 1"]')
    .trigger('pointerdown', { pointerType: 'touch', clientX: 0, clientY: 100 })
  expect(
    w
      .get('[aria-label="Seret untuk memindahkan butir 1"]')
      .attributes('draggable'),
  ).toBe('false')
  window.dispatchEvent(
    new PointerEvent('pointermove', {
      pointerType: 'touch',
      clientX: 1,
      clientY: 100,
    }),
  )
  window.dispatchEvent(
    new PointerEvent('pointerup', {
      pointerType: 'touch',
      clientX: 1,
      clientY: 100,
    }),
  )
  await flushPromises()
  expect([...items]).toEqual(['b', 'c', 'a'])
  peta.mockRestore()
  w.unmount()
})
