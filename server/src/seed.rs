//! `usaha-pusat seed-dev`: data contoh untuk pengembangan (superadmin, tenant, pemilik, 2 kantor, data laporan).
//! Aman diulang: bila pemilik contoh sudah ada, tidak melakukan apa-apa.
use crate::auth::hash_kata_sandi;
use sqlx::PgPool;

pub const SUPERADMIN: (&str, &str) = ("admin@contoh.id", "katasandi123");
pub const PEMILIK: (&str, &str) = ("pemilik@contoh.id", "sementara-1");

pub async fn seed_dev(db: &PgPool) -> Result<bool, sqlx::Error> {
    let ada: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE email = $1)")
        .bind(PEMILIK.0)
        .fetch_one(db)
        .await?;
    if ada {
        return Ok(false);
    }
    let mut tx = db.begin().await?;
    sqlx::query("INSERT INTO users (email, password_hash, role) VALUES ($1, $2, 'superadmin') ON CONFLICT DO NOTHING")
        .bind(SUPERADMIN.0)
        .bind(hash_kata_sandi(SUPERADMIN.1))
        .execute(&mut *tx)
        .await?;
    let pemilik: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO users (email, password_hash, role) VALUES ($1, $2, 'owner') RETURNING id",
    )
    .bind(PEMILIK.0)
    .bind(hash_kata_sandi(PEMILIK.1))
    .fetch_one(&mut *tx)
    .await?;
    let tenant: uuid::Uuid =
        sqlx::query_scalar("INSERT INTO tenants (nama) VALUES ('Warung Contoh') RETURNING id")
            .fetch_one(&mut *tx)
            .await?;
    sqlx::query("INSERT INTO tenant_anggota (user_id, tenant_id) VALUES ($1, $2)")
        .bind(pemilik)
        .bind(tenant)
        .execute(&mut *tx)
        .await?;
    for nama in ["Kantor Pusat", "Cabang Timur"] {
        let kantor: uuid::Uuid =
            sqlx::query_scalar("INSERT INTO kantor (tenant_id, nama) VALUES ($1, $2) RETURNING id")
                .bind(tenant)
                .bind(nama)
                .fetch_one(&mut *tx)
                .await?;
        sqlx::query("INSERT INTO status_sinkron (kantor_id, terakhir_sinkron, skema_versi) VALUES ($1, now(), 1)")
            .bind(kantor)
            .execute(&mut *tx)
            .await?;
        // Tiga hari terakhir: 1 nota kasir tunai per hari (2 barang), plus 2 produk (satu menipis).
        sqlx::query(
            "INSERT INTO data_sinkron (kantor_id, tabel, row_id, updated_at, data)
             SELECT $1, v.tabel, v.id, now(), v.data FROM (
               SELECT 'transactions' AS tabel, 't' || n AS id, jsonb_build_object('kind','masuk','module','kasir',
                      'created_at', (current_date - n)::text || ' 10:00:00', 'amount', 30000 + n * 5000) AS data
                 FROM generate_series(0, 2) n
               UNION ALL
               SELECT 'payments', 'p' || n, jsonb_build_object('transaction_id','t' || n,'method','tunai',
                      'created_at', (current_date - n)::text || ' 10:00:00', 'amount', 30000 + n * 5000)
                 FROM generate_series(0, 2) n
               UNION ALL
               SELECT 'sale_items', 'i' || n, jsonb_build_object('transaction_id','t' || n,'product_id','1',
                      'name','Beras 5kg','qty', 2, 'price', 15000 + n * 2500, 'discount', 0, 'cost', 12000)
                 FROM generate_series(0, 2) n
               UNION ALL
               SELECT 'products', '1', jsonb_build_object('name','Beras 5kg','category','Sembako','min_stock',5)
               UNION ALL
               SELECT 'products', '2', jsonb_build_object('name','Gula 1kg','category','Sembako','min_stock',10)
               UNION ALL
               SELECT 'stock_moves', 'm1', jsonb_build_object('product_id','1','qty',50)
               UNION ALL
               SELECT 'stock_moves', 'm2', jsonb_build_object('product_id','2','qty',3)
             ) v",
        )
        .bind(kantor)
        .execute(&mut *tx)
        .await?;
    }
    // Paket contoh agar landing menampilkan bagian harga; harga asli diisi superadmin dari web.
    sqlx::query(r#"UPDATE landing SET konten = '{"paket":[{"nama":"Dasar (contoh)","harga":"Rp 100.000","periode":"per tahun","fitur":["1 kantor","1 perangkat"],"sorot":false},{"nama":"Usaha (contoh)","harga":"Rp 250.000","periode":"per tahun","fitur":["Banyak kantor","3 perangkat","Laporan online"],"sorot":true}],"faq":[{"tanya":"Apakah butuh internet?","jawab":"Kasir tetap jalan tanpa internet; sinkron berjalan saat ada koneksi."}],"whatsapp":"6281234567890","email":"halo@contoh.id","footer":"Data contoh dari seed-dev"}' WHERE id = 1 AND konten = '{}'"#)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test(migrations = "../migrations")]
    async fn seed_membuat_data_sekali_saja(db: PgPool) {
        assert!(seed_dev(&db).await.unwrap());
        assert!(!seed_dev(&db).await.unwrap());
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM data_sinkron")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(n, 2 * 13);
    }
}
