import { CalendarClock, KeyRound, RefreshCw, ShieldAlert } from '@lucide/vue'

// Catatan "Perlu perhatian" superadmin (dari /admin/notifikasi): dipakai Dasbor (10 teratas) dan menu Perlu perhatian (semua).
export interface Notif {
  jenis: string
  tenant: string
  tenant_id: string
  pesan: string
}
export const BATAS_DASBOR = 10
export const JENIS: Record<
  string,
  { label: string; ikon: unknown; mendesak: boolean; tab: string }
> = {
  serial_kedaluwarsa: {
    label: 'Serial kedaluwarsa',
    ikon: ShieldAlert,
    mendesak: true,
    tab: 'serial',
  },
  serial_segera: {
    label: 'Serial segera berakhir',
    ikon: CalendarClock,
    mendesak: false,
    tab: 'serial',
  },
  sinkron_terlambat: {
    label: 'Sinkron terlambat',
    ikon: RefreshCw,
    mendesak: true,
    tab: 'sinkron',
  },
  paket_berakhir: {
    label: 'Paket berakhir',
    ikon: ShieldAlert,
    mendesak: true,
    tab: 'ringkasan',
  },
  paket_segera: {
    label: 'Paket segera berakhir',
    ikon: CalendarClock,
    mendesak: false,
    tab: 'ringkasan',
  },
  token_segera: {
    label: 'Token segera berakhir',
    ikon: KeyRound,
    mendesak: false,
    tab: 'sinkron',
  },
}
export const infoNotif = (n: Notif) =>
  JENIS[n.jenis] ?? {
    label: 'Perlu dicek',
    ikon: ShieldAlert,
    mendesak: false,
    tab: 'ringkasan',
  }
/** Alamat tenant dan tab yang bermasalah (juga dipakai sebagai href agar bisa dibuka di tab baru). */
export const tautanNotif = (n: Notif) =>
  `/panel/tenant?tenant=${n.tenant_id}&tab=${infoNotif(n).tab}`
