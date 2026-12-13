//! Landing page berkonfigurasi (P17). Kontrak: docs/api/landing.md.
use axum::{
    extract::{rejection::JsonRejection, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    admin::Superadmin,
    api::{ok, ApiError, DATA_TIDAK_VALID, PERMINTAAN_SALAH},
    audit::catat,
    batas::KlienIp,
    AppState,
};

#[derive(Deserialize, Serialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Item {
    judul: String,
    isi: String,
}
#[derive(Deserialize, Serialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Paket {
    nama: String,
    harga: String,
    periode: String,
    fitur: Vec<String>,
    sorot: bool,
}
#[derive(Deserialize, Serialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Faq {
    tanya: String,
    jawab: String,
}
#[derive(Deserialize, Serialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Konten {
    judul: String,
    subjudul: String,
    fitur: Vec<Item>,
    langkah: Vec<String>,
    paket: Vec<Paket>,
    faq: Vec<Faq>,
    whatsapp: String,
    email: String,
    footer: String,
}

fn maks(teks: &str, n: usize) -> bool {
    teks.chars().count() <= n
}

fn sah(k: &Konten) -> bool {
    maks(&k.judul, 120)
        && maks(&k.subjudul, 300)
        && maks(&k.footer, 200)
        && maks(&k.email, 120)
        && (k.email.is_empty() || k.email.contains('@'))
        && (k.whatsapp.is_empty()
            || ((8..=15).contains(&k.whatsapp.len())
                && k.whatsapp.bytes().all(|b| b.is_ascii_digit())))
        && k.fitur.len() <= 12
        && k.fitur
            .iter()
            .all(|f| maks(&f.judul, 80) && maks(&f.isi, 300))
        && k.langkah.len() <= 8
        && k.langkah.iter().all(|l| maks(l, 120))
        && k.paket.len() <= 6
        && k.paket.iter().all(|p| {
            maks(&p.nama, 40)
                && maks(&p.harga, 40)
                && maks(&p.periode, 40)
                && p.fitur.len() <= 12
                && p.fitur.iter().all(|f| maks(f, 120))
        })
        && k.faq.len() <= 20
        && k.faq
            .iter()
            .all(|f| maks(&f.tanya, 150) && maks(&f.jawab, 600))
}

async fn baca(State(s): State<AppState>) -> Result<Json<Value>, ApiError> {
    let konten: Value = sqlx::query_scalar("SELECT konten FROM landing WHERE id = 1")
        .fetch_one(&s.db)
        .await?;
    // Lewat struct supaya bentuk respons selalu lengkap, juga bila baris masih `{}`.
    let k: Konten = serde_json::from_value(konten).unwrap_or_default();
    Ok(ok(json!(k)))
}

async fn ubah(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<Konten>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(k) = body.map_err(|_| PERMINTAAN_SALAH)?;
    if !sah(&k) {
        return Err(DATA_TIDAK_VALID);
    }
    let data = json!(k);
    let mut tx = s.db.begin().await?;
    sqlx::query("UPDATE landing SET konten = $1, diubah_pada = now() WHERE id = 1")
        .bind(&data)
        .execute(&mut *tx)
        .await?;
    catat(
        &mut *tx,
        Some(admin.user_id),
        "landing.ubah",
        None,
        json!({ "paket": k.paket.len(), "faq": k.faq.len() }),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(data))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/landing", get(baca))
        .route("/admin/landing", axum::routing::put(ubah))
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sqlx::PgPool;

    use crate::tes_util::*;

    #[sqlx::test(migrations = "../migrations")]
    async fn publik_bisa_baca_hanya_superadmin_bisa_ubah(db: PgPool) {
        // Bawaan: bentuk lengkap, semua kosong, tanpa sesi.
        let (st, _, b) = kirim(&db, "GET", "/api/v1/landing", json!(null), None).await;
        assert_eq!(st, 200);
        assert_eq!(b["data"]["paket"], json!([]));
        assert_eq!(b["data"]["judul"], json!(""));

        let isi = json!({ "judul": "Halo", "paket": [{ "nama": "Dasar", "harga": "Rp 150.000", "periode": "per tahun", "fitur": ["Kasir"], "sorot": true }], "whatsapp": "6281234567890" });
        // Tanpa sesi → 401; pemilik → 403.
        let (st, ..) = kirim(&db, "PUT", "/api/v1/admin/landing", isi.clone(), None).await;
        assert_eq!(st, 401);
        buat_user(&db, "o@x.id", "owner").await;
        let owner = masuk(&db, "o@x.id").await;
        let (st, ..) = kirim(
            &db,
            "PUT",
            "/api/v1/admin/landing",
            isi.clone(),
            Some(&owner),
        )
        .await;
        assert_eq!(st, 403);

        buat_user(&db, "a@x.id", "superadmin").await;
        let admin = masuk(&db, "a@x.id").await;
        let (st, _, b) = kirim(&db, "PUT", "/api/v1/admin/landing", isi, Some(&admin)).await;
        assert_eq!(st, 200, "{b}");
        let (_, _, b) = kirim(&db, "GET", "/api/v1/landing", json!(null), None).await;
        assert_eq!(b["data"]["judul"], "Halo");
        assert_eq!(b["data"]["paket"][0]["harga"], "Rp 150.000");

        // Ditolak: bidang tak dikenal, WA bukan angka, terlalu banyak paket.
        for salah in [
            json!({ "aneh": 1 }),
            json!({ "whatsapp": "08-123" }),
            json!({ "email": "tanpa-at" }),
            json!({ "paket": (0..7).map(|_| json!({})).collect::<Vec<_>>() }),
        ] {
            let (st, ..) = kirim(&db, "PUT", "/api/v1/admin/landing", salah, Some(&admin)).await;
            assert!(st == 400 || st == 422, "{st}");
        }
        let n: i64 =
            sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE aksi = 'landing.ubah'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(n, 1);
    }
}
