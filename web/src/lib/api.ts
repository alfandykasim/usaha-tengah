// Semua respons server berbentuk {"data": …} atau {"error": {"pesan": …}}.
export async function api<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`/api/v1${path}`, {
    credentials: 'same-origin',
    ...init,
    headers: { 'Content-Type': 'application/json', ...init?.headers },
  })
  const body = await res.json().catch(() => ({}))
  if (!res.ok) {
    throw Object.assign(new Error(body?.error?.pesan ?? 'Terjadi kesalahan'), {
      status: res.status,
    })
  }
  return body.data as T
}

export const rupiah = (n: number) => `Rp ${n.toLocaleString('id-ID')}`
