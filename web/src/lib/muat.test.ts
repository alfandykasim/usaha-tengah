import { expect, test } from 'vitest'
import { periodeSebelumnya, perubahan } from './muat'

test('periode sebelumnya sama panjang dan tepat sebelum rentang terpilih', () => {
  const f = {
    dari: '2026-12-01',
    sampai: '2026-12-15',
    kantorId: 'k1',
    tenantId: '',
  }
  expect(periodeSebelumnya(f)).toEqual({
    ...f,
    dari: '2026-11-16',
    sampai: '2026-11-30',
  })
  expect(
    periodeSebelumnya({ ...f, dari: '2026-12-16', sampai: '2026-12-16' }),
  ).toMatchObject({ dari: '2026-12-15', sampai: '2026-12-15' })
  // Melewati bulan kabisat: 31 hari Maret → 30 Jan–29 Feb.
  expect(
    periodeSebelumnya({ ...f, dari: '2024-03-01', sampai: '2024-03-31' }),
  ).toMatchObject({ dari: '2024-01-30', sampai: '2024-02-29' })
})

test('keterangan perubahan dibanding periode sebelumnya', () => {
  expect(perubahan(120, 100)).toBe('▲ 20% dari periode sebelumnya')
  expect(perubahan(80, 100)).toBe('▼ 20% dari periode sebelumnya')
  expect(perubahan(50, -100)).toBe('▲ 150% dari periode sebelumnya')
  expect(perubahan(100, 100)).toBe('Sama dengan periode sebelumnya')
  expect(perubahan(0, 0)).toBe('Sama dengan periode sebelumnya')
  expect(perubahan(5, 0)).toBe('Periode sebelumnya Rp 0')
  expect(perubahan(5, undefined)).toBe('')
})
