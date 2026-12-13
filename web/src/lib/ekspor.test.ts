import { expect, test } from 'vitest'
import { csv } from './ekspor'

test('csv memakai titik koma, BOM, dan menggandakan tanda kutip', () => {
  const hasil = csv(
    [
      { label: 'Nama', value: (r: { n: string }) => r.n },
      { label: 'Jumlah', value: () => 5 },
    ],
    [{ n: 'Beras "premium"; 5kg' }],
  )
  expect(hasil).toBe('﻿"Nama";"Jumlah"\r\n"Beras ""premium""; 5kg";"5"')
})
