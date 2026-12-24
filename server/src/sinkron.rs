//! Sinkron masuk kantor → pusat (P6). Kontrak: docs/api/sinkron.md.
use std::collections::HashMap;

use axum::{
    extract::{rejection::JsonRejection, DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use tower_http::decompression::RequestDecompressionLayer;
use usahaku_protocol::{
    api::{kode, PushRequest, PushResponse, RejectedRow, HEADER_SKEMA_VERSI, MAX_BARIS_PER_PUSH},
    is_image_cell, is_sync_table,
};

use crate::{
    api::{ok, ApiError, DATA_TIDAK_VALID, PERMINTAAN_SALAH},
    kredensial::{self, OfficeAccess},
    lisensi::Perangkat,
    AppState,
};

const APLIKASI_PERLU_DIPERBARUI: ApiError = ApiError::new(
    StatusCode::UPGRADE_REQUIRED,
    kode::APLIKASI_PERLU_DIPERBARUI,
    "Aplikasi perlu diperbarui sebelum bisa sinkron.",
);
const KOLOM_GAMBAR_DILARANG: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    kode::KOLOM_GAMBAR_DILARANG,
    "Kolom gambar tidak boleh dikirim ke pusat.",
);

/// 500 baris dengan banyak kolom bisa melewati batas bawaan 2 MB; batas ini berlaku setelah gzip dibuka.
const MAKS_BADAN: usize = 32 * 1024 * 1024;
const MAKS_PANJANG_ID: usize = 200;

fn versi_skema(headers: &HeaderMap, rentang: (i64, i64)) -> Result<i64, ApiError> {
    // Header hilang atau bukan angka = aplikasi terlalu lama untuk kontrak ini.
    let versi = headers
        .get(HEADER_SKEMA_VERSI)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<i64>().ok());
    versi
        .filter(|v| (rentang.0..=rentang.1).contains(v))
        .ok_or(APLIKASI_PERLU_DIPERBARUI)
}

/// Sel gambar yang berisi data; sel kosong (null, "") boleh karena aplikasi mengosongkannya.
fn berisi_gambar(tabel: &str, id: &str, data: &serde_json::Map<String, Value>) -> bool {
    data.iter().any(|(kolom, nilai)| {
        let kosong = nilai.is_null() || nilai.as_str().is_some_and(str::is_empty);
        !kosong && is_image_cell(tabel, kolom, id)
    })
}

fn ditolak(id: &str, kode: &str) -> RejectedRow {
    RejectedRow {
        id: id.to_string(),
        kode: kode.to_string(),
    }
}

async fn push(
    State(s): State<AppState>,
    perangkat: Perangkat,
    headers: HeaderMap,
    body: Result<Json<PushRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    perangkat.pastikan_aktif()?;
    push_for_office(s, perangkat.kantor_id, headers, body, false).await
}

async fn push_v2(
    State(s): State<AppState>,
    access: OfficeAccess,
    headers: HeaderMap,
    body: Result<Json<PushRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    push_for_office(s, access.kantor_id, headers, body, true).await
}

async fn push_for_office(
    s: AppState,
    office: uuid::Uuid,
    headers: HeaderMap,
    body: Result<Json<PushRequest>, JsonRejection>,
    exclude_serial: bool,
) -> Result<Json<Value>, ApiError> {
    // Kantor nonaktif tidak menerima sinkron (v1 lewat token perangkat; v2 sudah ditolak saat autentikasi).
    let aktif: Option<bool> = sqlx::query_scalar("SELECT aktif FROM kantor WHERE id = $1")
        .bind(office)
        .fetch_optional(&s.db)
        .await?;
    if aktif == Some(false) {
        return Err(crate::kredensial::KANTOR_NONAKTIF);
    }
    let skema = versi_skema(&headers, crate::system_settings::schema_range(&s).await?)?;
    let Json(r) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let id_batch = r.batch_id.trim();
    if r.baris.len() > MAX_BARIS_PER_PUSH || id_batch.is_empty() || id_batch.len() > 100 {
        return Err(DATA_TIDAK_VALID);
    }
    if exclude_serial
        && r.tabel == "shared_settings"
        && r.baris.iter().any(|row| row.id == "license_serial")
    {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "SERIAL_DILARANG_DIKIRIM",
            "Serial lisensi tidak boleh dikirim untuk laporan.",
        ));
    }
    let jumlah = r.baris.len();
    let mut tolak = Vec::new();

    if !is_sync_table(&r.tabel) {
        tolak.extend(
            r.baris
                .iter()
                .map(|b| ditolak(&b.id, kode::TABEL_TIDAK_DIKENAL)),
        );
    } else {
        if r.baris
            .iter()
            .any(|b| berisi_gambar(&r.tabel, &b.id, &b.data))
        {
            return Err(KOLOM_GAMBAR_DILARANG);
        }
    }

    // Satu id muncul dua kali dalam batch: yang `updated_at`-nya terbaru menang (sama → yang pertama).
    let mut urutan: Vec<String> = Vec::new();
    let mut terpilih: HashMap<&str, (OffsetDateTime, bool, &serde_json::Map<String, Value>)> =
        HashMap::new();
    if tolak.is_empty() {
        for b in &r.baris {
            let id = b.id.as_str();
            if id.is_empty() || id.len() > MAKS_PANJANG_ID {
                tolak.push(ditolak(id, "ID_TIDAK_VALID"));
                continue;
            }
            let Ok(waktu) = OffsetDateTime::parse(&b.updated_at, &Rfc3339) else {
                tolak.push(ditolak(id, "UPDATED_AT_TIDAK_VALID"));
                continue;
            };
            match terpilih.get(id) {
                Some((lama, _, _)) if *lama >= waktu => {}
                Some(_) => {
                    terpilih.insert(id, (waktu, b.dihapus, &b.data));
                }
                None => {
                    urutan.push(id.to_string());
                    terpilih.insert(id, (waktu, b.dihapus, &b.data));
                }
            }
        }
    }

    let (mut ids, mut waktu, mut dihapus, mut data) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for id in &urutan {
        let (w, h, d) = terpilih[id.as_str()];
        ids.push(id.as_str());
        waktu.push(w);
        dihapus.push(h);
        data.push(Value::Object(d.clone()));
    }

    let mut tx = s.db.begin().await?;
    // Sama dengan `keep_existing(.., keep_on_tie = true)` di usahaku-protocol: baris lama dipertahankan
    // bila `updated_at`-nya sama atau lebih baru, sehingga kirim ulang batch yang sama = dilewati.
    let diterima = sqlx::query(
        "INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, dihapus, data)
         SELECT $1, $2, r.id, r.updated_at, r.dihapus, r.data
         FROM UNNEST($3::text[], $4::timestamptz[], $5::bool[], $6::jsonb[]) AS r(id, updated_at, dihapus, data)
         ON CONFLICT (kantor_id, tabel, row_id) DO UPDATE
           SET updated_at = EXCLUDED.updated_at, dihapus = EXCLUDED.dihapus, data = EXCLUDED.data, diterima_pada = now()
           WHERE data_sinkron.updated_at < EXCLUDED.updated_at",
    )
    .bind(office)
    .bind(&r.tabel)
    .bind(&ids)
    .bind(&waktu)
    .bind(&dihapus)
    .bind(&data)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    sqlx::query(
        "INSERT INTO status_sinkron (kantor_id, terakhir_sinkron, skema_versi) VALUES ($1, now(), $2)
         ON CONFLICT (kantor_id) DO UPDATE SET terakhir_sinkron = now(), skema_versi = EXCLUDED.skema_versi",
    )
    .bind(office)
    .bind(i32::try_from(skema).unwrap_or(i32::MAX))
    .execute(&mut *tx)
    .await?;
    let diterima = u32::try_from(diterima).unwrap_or(u32::MAX);
    let dilewati = u32::try_from(jumlah - tolak.len())
        .unwrap_or(u32::MAX)
        .saturating_sub(diterima);
    // shortcut: riwayat tidak dipangkas; hapus baris lama (mis. > 90 hari) bila tabel membesar.
    sqlx::query(
        "INSERT INTO riwayat_sinkron (kantor_id, tabel, diterima, dilewati, ditolak, skema_versi) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(office)
    .bind(&r.tabel)
    .bind(i32::try_from(diterima).unwrap_or(i32::MAX))
    .bind(i32::try_from(dilewati).unwrap_or(i32::MAX))
    .bind(i32::try_from(tolak.len()).unwrap_or(i32::MAX))
    .bind(i32::try_from(skema).unwrap_or(i32::MAX))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ok(PushResponse {
        diterima,
        dilewati,
        ditolak: tolak,
    }))
}

async fn status(State(s): State<AppState>, perangkat: Perangkat) -> Result<Json<Value>, ApiError> {
    status_for_office(s, perangkat.kantor_id).await
}

async fn status_v2(
    State(s): State<AppState>,
    access: OfficeAccess,
) -> Result<Json<Value>, ApiError> {
    let Json(mut v) = status_for_office(s, access.kantor_id).await?;
    v["data"]["token_berakhir"] = json!(access.token_berakhir);
    Ok(Json(v))
}

async fn status_for_office(s: AppState, office: uuid::Uuid) -> Result<Json<Value>, ApiError> {
    let data = sqlx::query_scalar::<_, Value>(
        r#"SELECT json_build_object(
             'terakhir_sinkron', (SELECT to_char(terakhir_sinkron AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
                                  FROM status_sinkron WHERE kantor_id = $1),
             'skema_versi', (SELECT skema_versi FROM status_sinkron WHERE kantor_id = $1),
             'tabel', COALESCE((SELECT json_object_agg(tabel, n) FROM
                                (SELECT tabel, count(*) AS n FROM data_sinkron
                                 WHERE kantor_id = $1 AND NOT dihapus GROUP BY tabel) x), '{}'::json))"#,
    )
    .bind(office)
    .fetch_one(&s.db)
    .await?;
    Ok(ok(data))
}

pub fn routes_v2() -> Router<AppState> {
    Router::new()
        .route("/sinkron/hubungkan", post(kredensial::connect))
        .route("/sinkron/push", post(push_v2))
        .route("/sinkron/status", get(status_v2))
        .layer(RequestDecompressionLayer::new().gzip(true))
        .layer(DefaultBodyLimit::max(MAKS_BADAN))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/sinkron/push", post(push))
        .route("/sinkron/status", get(status))
        .layer(RequestDecompressionLayer::new().gzip(true))
        .layer(DefaultBodyLimit::max(MAKS_BADAN))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::{write::GzEncoder, Compression};
    use serde_json::json;
    use sqlx::PgPool;
    use usahaku_protocol::serial::make_serial;
    use uuid::Uuid;

    use super::*;
    use crate::{auth::sha256_hex, tes_util::*};

    /// Tenant + serial + perangkat teraktivasi lewat API; mengembalikan token.
    async fn perangkat_baru(db: &PgPool, nama: &str, berakhir: &str) -> String {
        let tenant: Uuid =
            sqlx::query_scalar("INSERT INTO tenants (nama) VALUES ($1) RETURNING id")
                .bind(nama)
                .fetch_one(db)
                .await
                .unwrap();
        let serial = make_serial(nama, berakhir, &KUNCI_RAHASIA);
        sqlx::query("INSERT INTO serial_terdaftar (tenant_id, hash_serial, nama_di_serial, berakhir) VALUES ($1, $2, $3, $4::text::date)")
            .bind(tenant)
            .bind(sha256_hex(&serial))
            .bind(nama)
            .bind(berakhir)
            .execute(db)
            .await
            .unwrap();
        let body = json!({ "serial": serial, "device_id": "dev-1", "nama_perangkat": "Kasir", "platform": "linux" });
        let (status, _, body) = kirim_ke(app_tes(db), "POST", "/api/v1/aktivasi", body, None).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        body["data"]["token_perangkat"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn baris(id: &str, waktu: &str, data: Value) -> Value {
        json!({ "id": id, "updated_at": waktu, "dihapus": false, "data": data })
    }

    async fn push_ke(
        db: &PgPool,
        token: &str,
        skema: Option<&str>,
        tabel: &str,
        baris: Vec<Value>,
    ) -> (StatusCode, Value) {
        let body = json!({ "batch_id": "b-1", "tabel": tabel, "baris": baris });
        let mut headers = vec![("authorization".to_string(), format!("Bearer {token}"))];
        headers.extend(skema.map(|v| ("x-skema-versi".to_string(), v.to_string())));
        let (status, _, body) = kirim_mentah(
            app_tes(db),
            "POST",
            "/api/v1/sinkron/push",
            body.to_string().into_bytes(),
            headers,
        )
        .await;
        (status, body)
    }

    async fn push_ok(db: &PgPool, token: &str, tabel: &str, baris: Vec<Value>) -> Value {
        let (status, body) = push_ke(db, token, Some("42"), tabel, baris).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["data"].clone()
    }

    async fn jumlah(db: &PgPool, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(db).await.unwrap()
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn push_menyimpan_baris_di_kantor_dari_token(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let kantor: Uuid = sqlx::query_scalar("SELECT id FROM kantor")
            .fetch_one(&db)
            .await
            .unwrap();
        // `kantor_id` di isi permintaan diabaikan; kantor selalu dari token.
        let r = push_ok(
            &db,
            &token,
            "transactions",
            vec![
                baris(
                    "1",
                    "2026-12-13T08:30:00Z",
                    json!({ "total": 5000, "kantor_id": "lain" }),
                ),
                baris("2", "2026-12-13T08:31:00Z", json!({ "total": 100 })),
            ],
        )
        .await;
        assert_eq!(
            (
                r["diterima"].as_i64(),
                r["dilewati"].as_i64(),
                r["ditolak"].as_array().unwrap().len()
            ),
            (Some(2), Some(0), 0)
        );
        let (k, total): (Uuid, i64) = sqlx::query_as(
            "SELECT kantor_id, (data->>'total')::bigint FROM data_sinkron WHERE row_id = '1'",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!((k, total), (kantor, 5000));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kirim_ulang_idempoten_dan_terbaru_menang(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let awal = vec![baris("1", "2026-12-13T08:30:00Z", json!({ "v": "awal" }))];
        push_ok(&db, &token, "products", awal.clone()).await;
        let ulang = push_ok(&db, &token, "products", awal).await;
        assert_eq!(
            (ulang["diterima"].as_i64(), ulang["dilewati"].as_i64()),
            (Some(0), Some(1))
        );

        let lebih_lama = push_ok(
            &db,
            &token,
            "products",
            vec![baris("1", "2026-12-13T08:00:00Z", json!({ "v": "lama" }))],
        )
        .await;
        assert_eq!(lebih_lama["dilewati"], 1);
        let lebih_baru = push_ok(
            &db,
            &token,
            "products",
            vec![baris("1", "2026-12-13T09:00:00Z", json!({ "v": "baru" }))],
        )
        .await;
        assert_eq!(lebih_baru["diterima"], 1);
        assert_eq!(jumlah(&db, "SELECT count(*) FROM data_sinkron").await, 1);
        let v: String = sqlx::query_scalar("SELECT data->>'v' FROM data_sinkron")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(v, "baru");

        // Hapus = soft delete: baris tetap ada, ditandai.
        let hapus = json!({ "id": "1", "updated_at": "2026-12-13T10:00:00Z", "dihapus": true, "data": { "v": "baru" } });
        push_ok(&db, &token, "products", vec![hapus]).await;
        assert_eq!(
            jumlah(&db, "SELECT count(*) FROM data_sinkron WHERE dihapus").await,
            1
        );
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tabel_protokol_0_13_0_diterima_idempoten_dan_terbaru_menang(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let baru = [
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
            "locker_types",
            "locker_units",
            "locker_items",
            "rental_items",
            "locker_subs",
            "locker_sub_bills",
        ];
        assert_eq!(usahaku_protocol::SYNC_TABLES.len(), 75);
        for t in baru {
            assert!(usahaku_protocol::SYNC_TABLES.contains(&t), "{t}");
            let awal = vec![baris("p1", "2026-12-13T08:00:00Z", json!({ "v": "awal" }))];
            let r = push_ok(&db, &token, t, awal.clone()).await;
            assert_eq!(
                (
                    r["diterima"].as_i64(),
                    r["ditolak"].as_array().unwrap().len()
                ),
                (Some(1), 0),
                "{t}"
            );
            // Kirim ulang → dilewati; versi lebih baru menang.
            assert_eq!(push_ok(&db, &token, t, awal).await["dilewati"], 1, "{t}");
            let baru_ = vec![baris("p1", "2026-12-13T09:00:00Z", json!({ "v": "baru" }))];
            assert_eq!(push_ok(&db, &token, t, baru_).await["diterima"], 1, "{t}");
            let v: String =
                sqlx::query_scalar("SELECT data->>'v' FROM data_sinkron WHERE tabel = $1")
                    .bind(t)
                    .fetch_one(&db)
                    .await
                    .unwrap();
            assert_eq!(v, "baru", "{t}");
        }
        assert_eq!(jumlah(&db, "SELECT count(*) FROM data_sinkron").await, 21);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn id_ganda_dalam_satu_batch_dan_baris_rusak(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let r = push_ok(
            &db,
            &token,
            "products",
            vec![
                baris("1", "2026-12-13T08:00:00Z", json!({ "v": "lama" })),
                baris("1", "2026-12-13T09:00:00Z", json!({ "v": "baru" })),
                baris("2", "kemarin", json!({})),
                baris("", "2026-12-13T09:00:00Z", json!({})),
                baris("3", "2026-02-31T09:00:00Z", json!({})),
            ],
        )
        .await;
        assert_eq!(
            (r["diterima"].as_i64(), r["dilewati"].as_i64()),
            (Some(1), Some(1))
        );
        let kode: Vec<&str> = r["ditolak"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["kode"].as_str().unwrap())
            .collect();
        assert_eq!(
            kode,
            [
                "UPDATED_AT_TIDAK_VALID",
                "ID_TIDAK_VALID",
                "UPDATED_AT_TIDAK_VALID"
            ]
        );
        let v: String = sqlx::query_scalar("SELECT data->>'v' FROM data_sinkron")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(v, "baru");
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn tabel_tidak_dikenal_ditolak_per_baris(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let r = push_ok(
            &db,
            &token,
            "settings",
            vec![baris("9", "2026-12-13T08:30:00Z", json!({}))],
        )
        .await;
        assert_eq!(r["diterima"], 0);
        assert_eq!(
            (
                r["ditolak"][0]["id"].as_str(),
                r["ditolak"][0]["kode"].as_str()
            ),
            (Some("9"), Some("TABEL_TIDAK_DIKENAL"))
        );
        assert_eq!(jumlah(&db, "SELECT count(*) FROM data_sinkron").await, 0);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kolom_gambar_berisi_ditolak_seluruh_permintaan(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let (status, body) = push_ke(
            &db,
            &token,
            Some("42"),
            "product_photos",
            vec![
                baris(
                    "1",
                    "2026-12-13T08:30:00Z",
                    json!({ "data": "iVBORw0KGgo=" }),
                ),
                baris("2", "2026-12-13T08:30:00Z", json!({})),
            ],
        )
        .await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Some("KOLOM_GAMBAR_DILARANG")
            )
        );
        let (status, _) = push_ke(
            &db,
            &token,
            Some("42"),
            "shared_settings",
            vec![baris(
                "logo_png",
                "2026-12-13T08:30:00Z",
                json!({ "value": "xxx" }),
            )],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            jumlah(&db, "SELECT count(*) FROM data_sinkron").await,
            0,
            "tidak ada yang tersimpan sebagian"
        );

        // Dikosongkan oleh aplikasi → diterima, begitu juga pengaturan biasa.
        let r = push_ok(
            &db,
            &token,
            "product_photos",
            vec![
                baris("1", "2026-12-13T08:30:00Z", json!({ "data": "" })),
                baris("2", "2026-12-13T08:30:00Z", json!({ "data": null })),
            ],
        )
        .await;
        assert_eq!(r["diterima"], 2);
        let r = push_ok(
            &db,
            &token,
            "shared_settings",
            vec![baris(
                "business_name",
                "2026-12-13T08:30:00Z",
                json!({ "value": "Warung" }),
            )],
        )
        .await;
        assert_eq!(r["diterima"], 1);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn versi_skema_dan_batas_baris(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let satu = vec![baris("1", "2026-12-13T08:30:00Z", json!({}))];
        for skema in [None, Some("abc"), Some("0"), Some("99999")] {
            let (status, body) = push_ke(&db, &token, skema, "products", satu.clone()).await;
            assert_eq!(
                (status, body["error"]["kode"].as_str()),
                (
                    StatusCode::UPGRADE_REQUIRED,
                    Some("APLIKASI_PERLU_DIPERBARUI")
                ),
                "skema {skema:?}"
            );
        }
        let banyak: Vec<Value> = (0..=MAX_BARIS_PER_PUSH)
            .map(|i| baris(&i.to_string(), "2026-12-13T08:30:00Z", json!({})))
            .collect();
        assert_eq!(
            push_ke(&db, &token, Some("42"), "products", banyak).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let pas: Vec<Value> = (0..MAX_BARIS_PER_PUSH)
            .map(|i| baris(&i.to_string(), "2026-12-13T08:30:00Z", json!({})))
            .collect();
        assert_eq!(push_ok(&db, &token, "products", pas).await["diterima"], 500);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn serial_dicabut_atau_kedaluwarsa_tidak_boleh_sinkron(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let satu = vec![baris("1", "2026-12-13T08:30:00Z", json!({}))];
        sqlx::query("UPDATE serial_terdaftar SET status = 'dicabut'")
            .execute(&db)
            .await
            .unwrap();
        let (status, body) = push_ke(&db, &token, Some("42"), "products", satu.clone()).await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::FORBIDDEN, Some("SERIAL_DICABUT"))
        );
        sqlx::query("UPDATE serial_terdaftar SET status = 'aktif', berakhir = '2020-01-01'")
            .execute(&db)
            .await
            .unwrap();
        let (status, body) = push_ke(&db, &token, Some("42"), "products", satu).await;
        assert_eq!(
            (status, body["error"]["kode"].as_str()),
            (StatusCode::FORBIDDEN, Some("SERIAL_KEDALUWARSA"))
        );
        assert_eq!(jumlah(&db, "SELECT count(*) FROM data_sinkron").await, 0);
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn kantor_dan_tenant_saling_terpisah(db: PgPool) {
        let token_a = perangkat_baru(&db, "A", "2099-12-31").await;
        let token_b = perangkat_baru(&db, "B", "2099-12-31").await;
        push_ok(
            &db,
            &token_a,
            "transactions",
            vec![baris("1", "2026-12-13T08:30:00Z", json!({ "milik": "A" }))],
        )
        .await;
        // B memakai id yang sama dengan waktu lebih baru: tidak boleh menimpa baris A.
        let r = push_ok(
            &db,
            &token_b,
            "transactions",
            vec![baris("1", "2026-12-13T09:30:00Z", json!({ "milik": "B" }))],
        )
        .await;
        assert_eq!(r["diterima"], 1);
        assert_eq!(jumlah(&db, "SELECT count(*) FROM data_sinkron").await, 2);
        let milik_a: String = sqlx::query_scalar("SELECT d.data->>'milik' FROM data_sinkron d JOIN perangkat p ON p.kantor_id = d.kantor_id WHERE p.token_hash = $1")
            .bind(sha256_hex(&token_a))
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(milik_a, "A");
        // Status hanya menghitung kantor sendiri.
        let (_, _, status) = kirim_header(
            app_tes(&db),
            "GET",
            "/api/v1/sinkron/status",
            json!(null),
            Some(("authorization", format!("Bearer {token_b}"))),
        )
        .await;
        assert_eq!(status["data"]["tabel"], json!({ "transactions": 1 }));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn status_sinkron_dan_token_wajib(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let tanpa = kirim_ke(
            app_tes(&db),
            "GET",
            "/api/v1/sinkron/status",
            json!(null),
            None,
        )
        .await;
        assert_eq!(tanpa.0, StatusCode::UNAUTHORIZED);
        assert_eq!(
            push_ke(&db, "palsu", Some("42"), "products", vec![])
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );

        let (_, _, kosong) = kirim_header(
            app_tes(&db),
            "GET",
            "/api/v1/sinkron/status",
            json!(null),
            Some(("authorization", format!("Bearer {token}"))),
        )
        .await;
        assert_eq!(
            (
                &kosong["data"]["terakhir_sinkron"],
                &kosong["data"]["tabel"]
            ),
            (&json!(null), &json!({}))
        );
        push_ok(
            &db,
            &token,
            "products",
            vec![
                baris("1", "2026-12-13T08:30:00Z", json!({})),
                baris("2", "2026-12-13T08:30:00Z", json!({})),
            ],
        )
        .await;
        let (_, _, s) = kirim_header(
            app_tes(&db),
            "GET",
            "/api/v1/sinkron/status",
            json!(null),
            Some(("authorization", format!("Bearer {token}"))),
        )
        .await;
        assert_eq!(
            (
                s["data"]["skema_versi"].as_i64(),
                s["data"]["tabel"]["products"].as_i64()
            ),
            (Some(42), Some(2))
        );
        assert!(s["data"]["terakhir_sinkron"]
            .as_str()
            .unwrap()
            .ends_with('Z'));
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn badan_gzip_diterima(db: PgPool) {
        let token = perangkat_baru(&db, "A", "2099-12-31").await;
        let body = json!({ "batch_id": "b-1", "tabel": "products", "baris": [baris("1", "2026-12-13T08:30:00Z", json!({ "v": 1 }))] });
        let mut gz = GzEncoder::new(Vec::new(), Compression::default());
        gz.write_all(body.to_string().as_bytes()).unwrap();
        let headers = vec![
            ("authorization".to_string(), format!("Bearer {token}")),
            ("x-skema-versi".to_string(), "42".to_string()),
            ("content-encoding".to_string(), "gzip".to_string()),
        ];
        let (status, _, body) = kirim_mentah(
            app_tes(&db),
            "POST",
            "/api/v1/sinkron/push",
            gz.finish().unwrap(),
            headers,
        )
        .await;
        assert_eq!(
            (status, body["data"]["diterima"].as_i64()),
            (StatusCode::OK, Some(1)),
            "{body}"
        );
    }
}
