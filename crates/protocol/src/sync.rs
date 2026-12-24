//! Daftar tabel sinkron dan aturan bentrok yang sama di aplikasi dan server.

/// Tabel yang disinkronkan. Tabel baru yang perlu disinkron ditambahkan di sini
/// (wajib punya kolom `id`, `updated_at`, `synced`; lihat DEVELOPMENT.md bagian 8).
pub const SYNC_TABLES: [&str; 75] = [
    "customers",
    "transactions",
    "payments",
    "products",
    "sale_items",
    "stock_moves",
    "laundry_orders",
    "rooms",
    "rent_bills",
    "bookings",
    "users",
    "audit_log",
    "shifts",
    "suppliers",
    "purchases",
    "purchase_items",
    "return_items",
    "stock_opnames",
    "opname_items",
    "laundry_services",
    "laundry_items",
    "tenancies",
    "bill_items",
    "booking_services",
    "booking_resources",
    "bundle_items",
    "balance_moves",
    "product_units",
    "shared_settings",
    "recurring_costs",
    "product_photos",
    "product_batches",
    "loans",
    "room_issues",
    "room_prospects",
    "point_moves",
    "member_packages",
    "package_moves",
    "waitlist",
    "consign_settlements",
    "product_consignors",
    "serial_units",
    "warranty_claims",
    "laundry_tasks",
    "laundry_machines",
    "booking_items",
    "assets",
    "promos",
    "attendance",
    "payslips",
    "purchase_orders",
    "purchase_order_items",
    "work_schedules",
    "holidays",
    "manual_journals",
    "manual_journal_lines",
    "price_history",
    "parking_types",
    "parking_subs",
    "parking_sub_bills",
    "parking_sessions",
    "fnb_orders",
    "fnb_order_lines",
    "recipe_items",
    "fnb_line_payments",
    "rental_rates",
    "rental_units",
    "rental_packages",
    "rental_sessions",
    "rental_items",
    "locker_types",
    "locker_units",
    "locker_items",
    "locker_subs",
    "locker_sub_bills",
];

/// Kolom berisi gambar (tabel, kolom). Tidak dikirim ke pusat: aplikasi mengosongkannya,
/// barisnya tetap dikirim. Hasil audit skema; `tx_photos`, `tenant_docs`, dan `laundry_photos`
/// bukan tabel sinkron, jadi tidak ada di sini.
pub const IMAGE_COLUMNS: [(&str, &str); 1] = [("product_photos", "data")];

/// Baris `shared_settings` yang `value`-nya berisi gambar (logo untuk struk).
pub const IMAGE_SETTING_IDS: [&str; 2] = ["logo_png", "logo_bits"];

/// Apakah isi sel ini gambar (dan karena itu dilarang dikirim ke pusat).
pub fn is_image_cell(table: &str, column: &str, row_id: &str) -> bool {
    IMAGE_COLUMNS.contains(&(table, column)) || (table == "shared_settings" && column == "value" && IMAGE_SETTING_IDS.contains(&row_id))
}

pub fn is_sync_table(name: &str) -> bool {
    SYNC_TABLES.contains(&name)
}

/// Aturan bentrok: versi dengan `updated_at` terbaru menang. Mengembalikan `true` bila
/// baris yang sudah ada (`existing`) dipertahankan dan `incoming` diabaikan.
/// Bila sama persis, `keep_on_tie` menentukan: aplikasi memakai "perubahan lokal belum
/// terkirim"; server memakai `true` (kirim ulang = dilewati, idempoten).
/// Kedua nilai harus berformat dan berzona waktu sama; yang kosong dianggap paling lama.
pub fn keep_existing(existing: Option<&str>, incoming: Option<&str>, keep_on_tie: bool) -> bool {
    existing > incoming || (keep_on_tie && existing == incoming)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_unique_and_known() {
        let mut v = SYNC_TABLES.to_vec();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), SYNC_TABLES.len(), "nama tabel ganda");
        assert!(is_sync_table("transactions"));
        assert!(!is_sync_table("settings"));
    }

    #[test]
    fn image_cells() {
        assert!(is_image_cell("product_photos", "data", "p1"));
        assert!(is_image_cell("shared_settings", "value", "logo_png"));
        assert!(!is_image_cell("shared_settings", "value", "business_name"));
        assert!(!is_image_cell("transactions", "data", "1"));
        assert!(IMAGE_COLUMNS.iter().all(|(t, _)| is_sync_table(t)), "kolom gambar harus di tabel sinkron");
    }

    #[test]
    fn conflict_rule() {
        let (old, new) = (Some("2026-01-01 08:00:00"), Some("2026-01-01 09:00:00"));
        assert!(!keep_existing(old, new, true), "yang masuk lebih baru → diterapkan");
        assert!(keep_existing(new, old, false), "yang ada lebih baru → dipertahankan");
        assert!(keep_existing(new, new, true), "sama + belum terkirim → dipertahankan");
        assert!(!keep_existing(new, new, false), "sama + sudah terkirim → boleh ditimpa");
        assert!(!keep_existing(None, new, true) && keep_existing(new, None, false));
    }
}
