//! Penggantian global. Nilai NULL mengikuti lingkungan proses.
use crate::{
    admin::Superadmin,
    api::{ok, ApiError, GALAT_SERVER, PERMINTAAN_SALAH},
    audit::catat,
    batas::KlienIp,
    kredensial::{hex32, SinkronKey},
    AppState,
};
use axum::{
    extract::{rejection::JsonRejection, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
const CONTEXT: &[u8] = b"usahaku:serial-signing:v1";
const INVALID: ApiError = ApiError::new(
    StatusCode::UNPROCESSABLE_ENTITY,
    "KUNCI_TIDAK_COCOK",
    "Gunakan kunci privat 64 karakter heksadesimal yang cocok dengan kunci publik UsahaKu.",
);
fn encryption(s: &AppState) -> Result<&SinkronKey, ApiError> {
    s.sinkron_key.as_deref().ok_or(ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "ENKRIPSI_BELUM_AKTIF",
        "Atur KUNCI_ENKRIPSI_SINKRON di server sebelum menggunakan kunci dari database.",
    ))
}
fn matches_key(s: &AppState, key: &[u8; 32]) -> bool {
    ed25519_dalek::SigningKey::from_bytes(key)
        .verifying_key()
        .to_bytes()
        == s.kunci_serial
}
fn resolve(s: &AppState, stored: Option<Vec<u8>>) -> Result<Option<[u8; 32]>, ApiError> {
    let Some(stored) = stored else {
        return Ok(s.kunci_penerbit);
    };
    let key: [u8; 32] = encryption(s)?
        .decrypt(CONTEXT, &stored)?
        .try_into()
        .map_err(|_| GALAT_SERVER)?;
    if !matches_key(s, &key) {
        return Err(GALAT_SERVER);
    }
    Ok(Some(key))
}
pub async fn issuer(s: &AppState) -> Result<Option<[u8; 32]>, ApiError> {
    resolve(
        s,
        sqlx::query_scalar("SELECT penerbit FROM pengaturan_sistem")
            .fetch_one(&s.db)
            .await?,
    )
}
pub async fn schema_range(s: &AppState) -> Result<(i64, i64), ApiError> {
    let (min, max): (Option<i64>, Option<i64>) =
        sqlx::query_as("SELECT skema_min, skema_maks FROM pengaturan_sistem")
            .fetch_one(&s.db)
            .await?;
    Ok(min.zip(max).unwrap_or(s.rentang_skema))
}
async fn read(State(s): State<AppState>, _: Superadmin) -> Result<Json<Value>, ApiError> {
    let (min, max, stored): (Option<i64>, Option<i64>, Option<Vec<u8>>) =
        sqlx::query_as("SELECT skema_min, skema_maks, penerbit FROM pengaturan_sistem")
            .fetch_one(&s.db)
            .await?;
    let range = min.zip(max).unwrap_or(s.rentang_skema);
    Ok(ok(
        json!({"skema":{"min":range.0,"maks":range.1,"database":min.is_some(),"bawaan":s.rentang_skema},
 "penerbit":{"database":stored.is_some(),"bawaan":s.kunci_penerbit.is_some(),"enkripsi":s.sinkron_key.is_some(),"aktif":resolve(&s,stored).is_ok_and(|key|key.is_some())}}),
    ))
}
#[derive(Deserialize)]
#[serde(tag = "aksi", rename_all = "snake_case", deny_unknown_fields)]
enum Update {
    Skema { min: i64, maks: i64 },
    Penerbit { kunci: String },
    ResetSkema {},
    ResetPenerbit {},
}
async fn save(
    State(s): State<AppState>,
    Superadmin(admin): Superadmin,
    KlienIp(ip): KlienIp,
    body: Result<Json<Update>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let Json(change) = body.map_err(|_| PERMINTAAN_SALAH)?;
    let mut tx = s.db.begin().await?;
    let action = match change {
        Update::Skema { min, maks } => {
            if min < 1 || maks < min || maks > 9_007_199_254_740_991 {
                return Err(ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "RENTANG_TIDAK_VALID",
                    "Versi minimum mulai dari 1 dan maksimum tidak boleh lebih kecil dari minimum.",
                ));
            }
            sqlx::query("UPDATE pengaturan_sistem SET skema_min=$1, skema_maks=$2")
                .bind(min)
                .bind(maks)
                .execute(&mut *tx)
                .await?;
            "skema"
        }
        Update::Penerbit { kunci } => {
            let key = hex32(kunci.trim())
                .filter(|k| matches_key(&s, k))
                .ok_or(INVALID)?;
            let encrypted = encryption(&s)?.seal(CONTEXT, key.to_vec())?;
            sqlx::query("UPDATE pengaturan_sistem SET penerbit=$1")
                .bind(encrypted)
                .execute(&mut *tx)
                .await?;
            "penerbit"
        }
        Update::ResetSkema {} => {
            sqlx::query("UPDATE pengaturan_sistem SET skema_min=NULL, skema_maks=NULL")
                .execute(&mut *tx)
                .await?;
            "reset_skema"
        }
        Update::ResetPenerbit {} => {
            sqlx::query("UPDATE pengaturan_sistem SET penerbit=NULL")
                .execute(&mut *tx)
                .await?;
            "reset_penerbit"
        }
    };
    catat(
        &mut *tx,
        Some(admin.user_id),
        "sistem.ubah",
        Some(action.into()),
        json!({}),
        &ip,
    )
    .await?;
    tx.commit().await?;
    Ok(ok(json!({"tersimpan":true})))
}
pub fn routes() -> Router<AppState> {
    Router::new().route("/admin/pengaturan", get(read).put(save))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tes_util::*;
    use sqlx::PgPool;
    use std::sync::Arc;
    const PATH: &str = "/api/v1/admin/pengaturan";
    #[sqlx::test(migrations = "../migrations")]
    async fn override_and_reset(db: PgPool) {
        buat_user(&db, "admin@x.id", "superadmin").await;
        let admin = masuk(&db, "admin@x.id").await;
        let owner = buat_user(&db, "owner@x.id", "owner").await;
        buat_tenant(&db, "Toko", owner).await;
        let owner = masuk(&db, "owner@x.id").await;
        let mut s = AppState::baru(db.clone(), false);
        s.rentang_skema = (3, 8);
        s.kunci_serial = ed25519_dalek::SigningKey::from_bytes(&KUNCI_RAHASIA)
            .verifying_key()
            .to_bytes();
        let app = crate::app(s.clone(), "/tidak-ada");
        for method in ["GET", "PUT"] {
            assert_eq!(
                kirim_ke(app.clone(), method, PATH, json!({}), None).await.0,
                401
            );
            assert_eq!(
                kirim_ke(
                    app.clone(),
                    method,
                    PATH,
                    json!({"aksi":"reset_skema"}),
                    Some(&owner)
                )
                .await
                .0,
                403
            );
        }
        let secret = "07".repeat(32);
        let payload = json!({"aksi":"penerbit","kunci":secret});
        assert_eq!(
            kirim_ke(app, "PUT", PATH, payload.clone(), Some(&admin))
                .await
                .0,
            503
        );
        s.sinkron_key = Some(Arc::new(SinkronKey::parse(&"ab".repeat(32)).unwrap()));
        let app = crate::app(s.clone(), "/tidak-ada");
        let save = |body| kirim_ke(app.clone(), "PUT", PATH, body, Some(&admin));
        assert_eq!(schema_range(&s).await.unwrap(), (3, 8));
        assert_eq!(save(json!({"aksi":"skema","min":5,"maks":2})).await.0, 422);
        assert_eq!(save(json!({"aksi":"skema","min":1,"maks":9})).await.0, 200);
        assert_eq!(
            save(json!({"aksi":"penerbit","kunci":"00".repeat(32)}))
                .await
                .0,
            422
        );
        assert_eq!(save(payload).await.0, 200);
        assert_eq!(issuer(&s).await.unwrap(), Some(KUNCI_RAHASIA));
        let body = kirim_ke(app.clone(), "GET", PATH, json!({}), Some(&admin))
            .await
            .2;
        assert_eq!(body["data"]["penerbit"]["aktif"], true);
        assert!(!body.to_string().contains(&secret));
        let encrypted: Vec<u8> = sqlx::query_scalar("SELECT penerbit FROM pengaturan_sistem")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_ne!(encrypted, KUNCI_RAHASIA);
        assert_eq!(schema_range(&s).await.unwrap(), (1, 9));
        assert_eq!(save(json!({"aksi":"reset_penerbit"})).await.0, 200);
        assert_eq!(issuer(&s).await.unwrap(), None);
        s.kunci_penerbit = Some(KUNCI_RAHASIA);
        assert_eq!(issuer(&s).await.unwrap(), Some(KUNCI_RAHASIA));
        assert_eq!(save(json!({"aksi":"reset_skema"})).await.0, 200);
        assert_eq!(schema_range(&s).await.unwrap(), (3, 8));
        let logs: Vec<String> = sqlx::query_scalar(
            "SELECT row_to_json(a)::text FROM audit_log a WHERE aksi='sistem.ubah'",
        )
        .fetch_all(&db)
        .await
        .unwrap();
        assert_eq!(logs.len(), 4);
        assert!(!logs.join("").contains(&secret));
    }
}
