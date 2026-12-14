// Semua respons server berbentuk {"data": …} atau {"error": {"pesan": …}}.
export async function api<T>(path: string, init?: RequestInit): Promise<T> {
  let res: Response
  try {
    res = await fetch(`/api/v1${path}`, {
      credentials: 'same-origin',
      ...init,
      headers: { 'Content-Type': 'application/json', ...init?.headers },
    })
  } catch {
    throw Object.assign(
      new Error('Server tidak terjangkau. Pastikan server berjalan.'),
      { status: 0 },
    )
  }
  const body = await res.json().catch(() => ({}))
  if (!res.ok) {
    // 5xx tanpa pesan server (mis. 502 dari proxy saat server mati) bukan galat aplikasi.
    const pesan =
      body?.error?.pesan ??
      (res.status >= 500
        ? `Server tidak terjangkau atau bermasalah (kode ${res.status}).`
        : 'Terjadi kesalahan')
    throw Object.assign(new Error(pesan), { status: res.status })
  }
  return body.data as T
}

// `n || 0` mengubah -0 (hasil negasi nol) menjadi 0 supaya tidak tampil "Rp -0".
export const rupiah = (n: number) => `Rp ${(n || 0).toLocaleString('id-ID')}`
