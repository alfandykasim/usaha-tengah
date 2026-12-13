import { flushPromises, mount } from '@vue/test-utils'
import { expect, test, vi } from 'vitest'
import App from './App.vue'

test('menampilkan status server dari /health', async () => {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true }))
  const wrapper = mount(App)
  await flushPromises()
  expect(wrapper.get('[data-testid=status]').text()).toBe('server aktif')
})
