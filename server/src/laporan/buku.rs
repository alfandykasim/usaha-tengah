//! Jurnal umum, buku besar, dan neraca saldo. Aturan jurnalnya disalin dari `crates/core/src/ledger.rs` UsahaKu
//! (`all_entries`, `nota_lines`, `pay_lines`, `trial_balance`, `ledger`); baris dibaca dari data sinkron, bukan SQLite.
use std::collections::{BTreeMap, HashMap, HashSet};

use axum::{
    extract::{rejection::QueryRejection, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::{json, Value};
use time::{macros::format_description, Duration, PrimitiveDateTime};
use uuid::Uuid;

use super::{data_per, konteks, Param, TenantSesi};
use crate::{api::{ok, ApiError}, AppState};

const KAS_LACI: &str = "Kas laci (tunai)";
const PIUTANG: &str = "Piutang usaha";
const PERSEDIAAN: &str = "Persediaan";
const UTANG: &str = "Utang usaha";
const PINJAMAN: &str = "Pinjaman";
const SALDO_MEMBER: &str = "Saldo member";
const MODAL: &str = "Modal pemilik";
const PRIVE: &str = "Prive";
const PENJUALAN: &str = "Penjualan";
const RETUR: &str = "Retur dan diskon penjualan";
const PENDAPATAN_LAIN: &str = "Pendapatan lain";
const HPP: &str = "HPP";
const BIAYA: &str = "Biaya: ";
const PPN_KELUARAN: &str = "PPN keluaran";
const PENDAPATAN: &str = "Pendapatan: ";
const DEPOSIT_KOS: &str = "Deposit kos";
const SELISIH: &str = "Selisih";
const BELUM: &str = "Belum diklasifikasi";
const TRANSIT: &str = "Transit pindah kas";
const AWAL: &str = "Ekuitas saldo awal";
const MUTASI: &str = "Penyesuaian stok";
const TITIPAN: &str = "Barang titipan";
const RETUR_BELI: &str = "Penyelesaian retur supplier";
const LABA_OPNAME: &str = "Keuntungan stok opname";
const RUGI_OPNAME: &str = "Kerugian stok opname";
const BAHAN_BOOKING: &str = "Biaya: Barang booking";
const BAHAN_LAUNDRY: &str = "Biaya: Bahan laundry";
const TANPA_REKENING: &str = "Non-tunai tanpa rekening";
/// Batas jurnal yang dikirim per permintaan (terbaru dulu); neraca dan buku besar tetap dihitung dari semuanya.
const MAKS_JURNAL: usize = 500;

fn akun(name: &str) -> (&'static str, &'static str, &'static str) {
    match name {
        KAS_LACI => ("1-1000", "Aset", "debit"),
        TANPA_REKENING => ("1-1900", "Aset", "debit"),
        PIUTANG => ("1-2000", "Aset", "debit"),
        PERSEDIAAN => ("1-3000", "Aset", "debit"),
        TRANSIT => ("1-9000", "Aset", "debit"),
        UTANG => ("2-1000", "Kewajiban", "kredit"),
        PINJAMAN => ("2-2000", "Kewajiban", "kredit"),
        SALDO_MEMBER => ("2-3000", "Kewajiban", "kredit"),
        PPN_KELUARAN => ("2-5000", "Kewajiban", "kredit"),
        DEPOSIT_KOS => ("2-4000", "Kewajiban", "kredit"),
        AWAL => ("3-1100", "Modal", "kredit"),
        MUTASI => ("3-1200", "Modal", "kredit"),
        TITIPAN => ("2-4100", "Kewajiban", "kredit"),
        RETUR_BELI => ("1-3100", "Aset", "debit"),
        LABA_OPNAME => ("4-9100", "Pendapatan", "kredit"),
        RUGI_OPNAME => ("5-2100", "Beban", "debit"),
        MODAL => ("3-1000", "Modal", "kredit"),
        PRIVE => ("3-2000", "Modal", "debit"),
        PENJUALAN => ("4-1000", "Pendapatan", "kredit"),
        RETUR => ("4-1900", "Pendapatan", "debit"),
        PENDAPATAN_LAIN => ("4-9000", "Pendapatan", "kredit"),
        HPP => ("5-1000", "Beban", "debit"),
        SELISIH => ("9-9000", "Penampung", "debit"),
        BELUM => ("9-9100", "Penampung", "debit"),
        n if n.starts_with(PENDAPATAN) => ("4-1100", "Pendapatan", "kredit"),
        n if n.starts_with(BIAYA) => ("5-2000", "Beban", "debit"),
        _ => ("1-1100", "Aset", "debit"), // rekening bank/QRIS/e-wallet usaha
    }
}

fn info_akun(name: &str) -> Value {
    let (kode, jenis, normal) = akun(name);
    json!({ "kode": kode, "nama": name, "jenis": jenis, "normal": normal })
}

struct Entri {
    id: String,
    tanggal: String,
    nomor: String,
    sumber: &'static str,
    uraian: String,
    baris: Vec<(String, i64, i64)>, // akun, debit, kredit
}

impl Entri {
    fn baru(id: String, tanggal: String, nomor: String, sumber: &'static str, uraian: String, signed: Vec<(String, i64)>) -> Self {
        let baris = signed.into_iter().filter(|(_, v)| *v != 0).map(|(a, v)| if v > 0 { (a, v, 0) } else { (a, 0, -v) }).collect();
        Self { id, tanggal, nomor, sumber, uraian, baris }
    }
    fn peringatan(&self) -> bool {
        self.baris.iter().any(|(a, _, _)| a == BELUM || a == SELISIH)
    }
}

fn teks(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(x)) => x.to_string(),
        _ => String::new(),
    }
}
fn angka(v: &Value, k: &str) -> i64 {
    match v.get(k) {
        Some(Value::Number(x)) => x.as_i64().unwrap_or_else(|| x.as_f64().unwrap_or(0.0).round() as i64),
        Some(Value::String(x)) => x.trim().parse::<f64>().map(|f| f.round() as i64).unwrap_or(0),
        _ => 0,
    }
}

struct Bayar { id: String, metode: String, jumlah: i64, rekening: String, waktu: String, awal: bool }
struct Nota { id: String, nomor: String, jenis: String, modul: String, uraian: String, jumlah: i64, kategori: String, waktu: String, batal: Option<String>, hpp: i64, hpp_retur: i64, pajak: i64 }

fn akun_kas(metode: &str, rekening: &str) -> String {
    if metode == "tunai" { KAS_LACI.into() } else if !rekening.trim().is_empty() { rekening.trim().into() } else { TANPA_REKENING.into() }
}

fn akun_utama(t: &Nota) -> String {
    match (t.modul.as_str(), t.jenis.as_str()) {
        ("kasir", "masuk") => PENJUALAN.into(),
        ("kasir", "keluar") => RETUR.into(),
        ("pembelian", "keluar") => PERSEDIAAN.into(),
        ("saldo", "masuk") => SALDO_MEMBER.into(),
        ("laundry", _) => format!("{PENDAPATAN}Laundry"),
        ("kos", _) => format!("{PENDAPATAN}Sewa kos"),
        ("booking", _) => format!("{PENDAPATAN}Booking"),
        ("parkir", _) => format!("{PENDAPATAN}Parkir"),
        ("paket", _) => format!("{PENDAPATAN}Paket dan member"),
        ("deposit", _) => DEPOSIT_KOS.into(),
        ("umum", jenis) => match (t.kategori.as_str(), jenis) {
            ("Pindah kas", _) => TRANSIT.into(),
            ("Modal" | "Saldo awal kas", "masuk") => MODAL.into(),
            ("Pinjaman", "masuk") | ("Bayar pinjaman", "keluar") => PINJAMAN.into(),
            ("Prive pemilik", "keluar") => PRIVE.into(),
            ("Saldo utang awal" | "Saldo piutang awal", _) => AWAL.into(),
            ("Retur supplier", "masuk") => RETUR_BELI.into(),
            ("Titipan", "keluar") => TITIPAN.into(),
            (_, "masuk") => PENDAPATAN_LAIN.into(),
            (c, _) => format!("{BIAYA}{}", if c.trim().is_empty() { "Lain-lain" } else { c.trim() }),
        },
        _ => BELUM.into(),
    }
}

fn akun_sisa(t: &Nota) -> &'static str {
    if t.jenis == "masuk" || matches!(t.modul.as_str(), "kasir" | "laundry" | "kos" | "booking" | "parkir" | "paket") { PIUTANG } else { UTANG }
}

fn baris_nota(t: &Nota, bayar: &[&Bayar]) -> Vec<(String, i64)> {
    let masuk = t.jenis == "masuk";
    let tanda: i64 = if masuk { 1 } else { -1 };
    let mut out = Vec::new();
    let mut lunas = 0;
    for p in bayar.iter().filter(|p| p.awal && p.metode != "utang") {
        let a = if p.metode == "saldo" { SALDO_MEMBER.to_string() } else { akun_kas(&p.metode, &p.rekening) };
        out.push((a, tanda * p.jumlah));
        lunas += p.jumlah;
    }
    let sisa = t.jumlah - lunas;
    if sisa != 0 {
        let a = if t.modul == "umum" && matches!(t.kategori.as_str(), "Saldo utang awal" | "Saldo piutang awal") {
            akun_sisa(t)
        } else if matches!(t.modul.as_str(), "umum" | "saldo") {
            SELISIH
        } else {
            akun_sisa(t)
        };
        out.push((a.into(), tanda * sisa));
    }
    let ppn = if t.modul == "kasir" && masuk { t.pajak.clamp(0, t.jumlah) } else { 0 };
    out.push((akun_utama(t), -tanda * (t.jumlah - ppn)));
    if ppn != 0 {
        out.push((PPN_KELUARAN.into(), -tanda * ppn));
    }
    if t.modul == "kasir" && masuk && t.hpp != 0 {
        out.push((HPP.into(), t.hpp));
        out.push((PERSEDIAAN.into(), -t.hpp));
    }
    if t.modul == "kasir" && !masuk && t.hpp_retur != 0 {
        out.push((PERSEDIAAN.into(), t.hpp_retur));
        out.push((HPP.into(), -t.hpp_retur));
    }
    out
}

fn baris_bayar(t: &Nota, p: &Bayar) -> Vec<(String, i64)> {
    let a = if p.metode == "saldo" { SALDO_MEMBER.to_string() } else { akun_kas(&p.metode, &p.rekening) };
    let sisa = akun_sisa(t).to_string();
    if t.jenis == "masuk" { vec![(a, p.jumlah), (sisa, -p.jumlah)] } else { vec![(sisa, p.jumlah), (a, -p.jumlah)] }
}

/// Pembayaran dalam 2 detik dari nota dianggap pembayaran awal (sama dengan aplikasi).
fn awal(bayar: &str, nota: &str) -> bool {
    let f = format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
    match (PrimitiveDateTime::parse(bayar.get(..19).unwrap_or(bayar), f), PrimitiveDateTime::parse(nota.get(..19).unwrap_or(nota), f)) {
        (Ok(b), Ok(n)) => b <= n + Duration::seconds(2),
        _ => bayar <= nota,
    }
}

type Kunci = (Uuid, String);

/// Semua jurnal otomatis dan manual dari baris sinkron, urut menurut tanggal.
fn hitung(baris: &[(Uuid, String, String, Value)]) -> Vec<Entri> {
    let mut per_tabel: HashMap<&str, Vec<&(Uuid, String, String, Value)>> = HashMap::new();
    for b in baris {
        per_tabel.entry(b.1.as_str()).or_default().push(b);
    }
    let tab = |n: &str| per_tabel.get(n).cloned().unwrap_or_default();
    let dihapus = |v: &Value| matches!(teks(v, "deleted").as_str(), "1" | "true");

    let mut biaya_item: HashMap<Kunci, i64> = HashMap::new(); // sale_item id -> cost
    let mut hpp: HashMap<Kunci, i64> = HashMap::new();
    for (k, _, id, d) in tab("sale_items") {
        biaya_item.insert((*k, id.clone()), angka(d, "cost"));
        *hpp.entry((*k, teks(d, "transaction_id"))).or_default() += angka(d, "qty") * angka(d, "cost");
    }
    let mut hpp_retur: HashMap<Kunci, i64> = HashMap::new();
    for (k, _, _, d) in tab("return_items") {
        let c = biaya_item.get(&(*k, teks(d, "sale_item_id"))).copied().unwrap_or(0);
        *hpp_retur.entry((*k, teks(d, "transaction_id"))).or_default() += angka(d, "qty") * c;
    }
    let mut nota: Vec<(Uuid, Nota)> = tab("transactions").into_iter().map(|(k, _, id, d)| {
        let batal = teks(d, "voided_at");
        (*k, Nota {
            id: id.clone(), nomor: teks(d, "number"), jenis: teks(d, "kind"), modul: teks(d, "module"), uraian: teks(d, "description"),
            jumlah: angka(d, "amount"), kategori: teks(d, "category"), waktu: teks(d, "created_at"),
            batal: if batal.is_empty() { None } else { Some(batal) },
            hpp: hpp.get(&(*k, id.clone())).copied().unwrap_or(0), hpp_retur: hpp_retur.get(&(*k, id.clone())).copied().unwrap_or(0), pajak: angka(d, "tax"),
        })
    }).collect();
    nota.sort_by(|a, b| (&a.1.waktu, &a.1.id).cmp(&(&b.1.waktu, &b.1.id)));
    let waktu_nota: HashMap<Kunci, String> = nota.iter().map(|(k, t)| ((*k, t.id.clone()), t.waktu.clone())).collect();
    let mut bayar: HashMap<Kunci, Vec<Bayar>> = HashMap::new();
    let mut semua_bayar: Vec<_> = tab("payments");
    semua_bayar.sort_by(|a, b| (teks(&a.3, "created_at"), &a.2).cmp(&(teks(&b.3, "created_at"), &b.2)));
    for (k, _, id, d) in semua_bayar {
        let tx = teks(d, "transaction_id");
        let Some(wn) = waktu_nota.get(&(*k, tx.clone())) else { continue };
        let waktu = teks(d, "created_at");
        bayar.entry((*k, tx)).or_default().push(Bayar { id: id.clone(), metode: teks(d, "method"), jumlah: angka(d, "amount"), rekening: teks(d, "account"), awal: awal(&waktu, wn), waktu });
    }

    let mut out: Vec<Entri> = Vec::new();
    for (k, t) in &nota {
        let daftar: Vec<&Bayar> = bayar.get(&(*k, t.id.clone())).map(|v| v.iter().collect()).unwrap_or_default();
        let nomor = if t.nomor.is_empty() { t.uraian.clone() } else { t.nomor.clone() };
        let mut semua = baris_nota(t, &daftar);
        out.push(Entri::baru(t.id.clone(), t.waktu.clone(), nomor.clone(), "nota", t.uraian.clone(), semua.clone()));
        for p in daftar.iter().filter(|p| !p.awal && p.metode != "utang") {
            let l = baris_bayar(t, p);
            semua.extend(l.clone());
            out.push(Entri::baru(p.id.clone(), p.waktu.clone(), nomor.clone(), "bayar", t.uraian.clone(), l));
        }
        if let Some(v) = &t.batal {
            let balik = semua.into_iter().map(|(a, x)| (a, -x)).collect();
            out.push(Entri::baru(format!("{}:batal", t.id), v.clone(), nomor, "batal", format!("Batal: {}", t.uraian), balik));
        }
    }

    // Mutasi stok tanpa harga historis dinilai dengan modal barang sekarang.
    let produk: HashMap<Kunci, (String, i64)> = tab("products").into_iter().map(|(k, _, id, d)| ((*k, id.clone()), (teks(d, "name"), angka(d, "cost")))).collect();
    let booking: HashSet<Kunci> = tab("bookings").into_iter().map(|(k, _, id, _)| (*k, id.clone())).collect();
    let beli: HashSet<Kunci> = tab("purchases").into_iter().map(|(k, _, id, _)| (*k, id.clone())).collect();
    for (k, _, id, d) in tab("stock_moves") {
        let Some((nama, biaya)) = produk.get(&(*k, teks(d, "product_id"))) else { continue };
        let (qty, kind, ref_id, catatan) = (angka(d, "qty"), teks(d, "kind"), teks(d, "ref_id"), teks(d, "note"));
        if qty == 0 || *biaya == 0 { continue; }
        let is_booking = booking.contains(&(*k, ref_id.clone()));
        if kind == "masuk" && beli.contains(&(*k, ref_id.clone())) { continue; }
        if matches!(kind.as_str(), "jual" | "batal" | "retur") && !is_booking { continue; }
        let tanpa_ref = ref_id.is_empty();
        let (label, a) = match kind.as_str() {
            "awal" => ("Stok awal", AWAL),
            "opname" if qty > 0 => ("Surplus opname", LABA_OPNAME),
            "opname" => ("Kekurangan opname", RUGI_OPNAME),
            "titip" => ("Titip masuk", TITIPAN),
            "kembali" => ("Titipan dikembalikan", TITIPAN),
            "jual" | "batal" if is_booking => ("Barang booking", BAHAN_BOOKING),
            "bahan" => ("Pemakaian bahan", BAHAN_LAUNDRY),
            "keluar" if !tanpa_ref && catatan == "Retur ke supplier" => ("Retur supplier", RETUR_BELI),
            "masuk" | "keluar" | "koreksi" => ("Perubahan stok", MUTASI),
            _ => ("Mutasi belum dikenali", BELUM),
        };
        let nilai = qty * biaya;
        out.push(Entri::baru(id.clone(), teks(d, "created_at"), label.into(), if kind == "opname" { "opname" } else { "stok" },
            format!("{nama} · {qty:+} × Rp {biaya} · {catatan}"), vec![(PERSEDIAAN.into(), nilai), (a.into(), -nilai)]));
    }

    // Selisih laci saat tutup shift.
    for (_, _, id, d) in tab("shifts") {
        let (tutup, hitung, harap) = (teks(d, "closed_at"), d.get("counted_cash"), d.get("expected_cash"));
        if tutup.is_empty() || hitung.is_none_or(Value::is_null) || harap.is_none_or(Value::is_null) { continue; }
        let selisih = angka(d, "counted_cash") - angka(d, "expected_cash");
        if selisih == 0 { continue; }
        out.push(Entri::baru(format!("shift:{id}"), tutup, "Tutup shift".into(), "shift",
            format!("Selisih laci {} Rp {}", if selisih < 0 { "kurang" } else { "lebih" }, selisih.abs()), vec![(KAS_LACI.into(), selisih), (SELISIH.into(), -selisih)]));
    }

    // Jurnal manual.
    let mut baris_manual: HashMap<Kunci, Vec<(String, i64)>> = HashMap::new();
    for (k, _, _, d) in tab("manual_journal_lines") {
        if dihapus(d) { continue; }
        baris_manual.entry((*k, teks(d, "journal_id"))).or_default().push((teks(d, "account"), angka(d, "debit") - angka(d, "credit")));
    }
    for (k, _, id, d) in tab("manual_journals") {
        if dihapus(d) { continue; }
        out.push(Entri::baru(id.clone(), format!("{} 12:00:00", teks(d, "date")), teks(d, "number"), "manual", teks(d, "description"),
            baris_manual.remove(&(*k, id.clone())).unwrap_or_default()));
    }
    out.sort_by(|a, b| a.tanggal.cmp(&b.tanggal));
    out
}

const TABEL: &[&str] = &[
    "transactions", "payments", "sale_items", "return_items", "stock_moves", "products", "bookings", "purchases", "shifts",
    "manual_journals", "manual_journal_lines",
];

fn json_entri(e: &Entri) -> Value {
    json!({ "id": e.id, "tanggal": e.tanggal, "nomor": e.nomor, "sumber": e.sumber, "uraian": e.uraian, "peringatan": e.peringatan(),
            "baris": e.baris.iter().map(|(a, d, k)| json!({ "akun": a, "debit": d, "kredit": k })).collect::<Vec<_>>() })
}

async fn akuntansi(State(s): State<AppState>, TenantSesi(t): TenantSesi, q: Result<Query<Param>, QueryRejection>) -> Result<Json<Value>, ApiError> {
    let pilih_akun = q.as_ref().ok().and_then(|Query(p)| p.akun.clone()).filter(|a| !a.is_empty());
    let k = konteks(&s.db, &t, q).await?;
    let rows: Vec<(Uuid, String, String, Value)> = sqlx::query_as(
        "SELECT d.kantor_id, d.tabel, d.row_id, d.data FROM data_sinkron d JOIN kantor k ON k.id = d.kantor_id
         WHERE k.tenant_id = ANY($1::uuid[]) AND ($2::uuid IS NULL OR d.kantor_id = $2) AND NOT d.dihapus AND d.tabel = ANY($3)",
    )
    .bind(&k.tenant)
    .bind(k.kantor)
    .bind(TABEL)
    .fetch_all(&s.db)
    .await?;
    let semua = hitung(&rows);
    let (lo, hi, akhir) = (k.dari.clone(), format!("{} 99", k.sampai), format!("{} 99", k.sampai));

    // Neraca saldo kumulatif sampai tanggal akhir.
    let mut jumlah: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut peringatan = 0;
    let mut bergerak: BTreeMap<(String, String), ()> = BTreeMap::new();
    for e in semua.iter().filter(|e| e.tanggal < akhir) {
        if e.peringatan() { peringatan += 1; }
        for (a, d, kr) in &e.baris {
            let x = jumlah.entry(a.clone()).or_default();
            x.0 += d;
            x.1 += kr;
        }
    }
    for e in &semua { for (a, _, _) in &e.baris { bergerak.insert((akun(a).0.into(), a.clone()), ()); } }
    let mut neraca: Vec<Value> = jumlah.iter().map(|(a, (d, kr))| {
        let (_, _, normal) = akun(a);
        json!({ "akun": info_akun(a), "debit": d, "kredit": kr, "saldo": if normal == "debit" { d - kr } else { kr - d } })
    }).collect();
    neraca.sort_by(|a, b| (a["akun"]["kode"].as_str(), a["akun"]["nama"].as_str()).cmp(&(b["akun"]["kode"].as_str(), b["akun"]["nama"].as_str())));
    let (td, tk): (i64, i64) = jumlah.values().fold((0, 0), |a, v| (a.0 + v.0, a.1 + v.1));

    // Jurnal pada rentang (terbaru dulu, dibatasi).
    let dalam: Vec<&Entri> = semua.iter().filter(|e| e.tanggal >= lo && e.tanggal < hi).collect();
    let tidak_seimbang = semua.iter().filter(|e| e.baris.iter().map(|(_, d, k)| d - k).sum::<i64>() != 0).count();
    let jurnal: Vec<Value> = dalam.iter().rev().take(MAKS_JURNAL).map(|e| json_entri(e)).collect();

    // Buku besar satu akun: saldo awal sebelum `dari`, saldo berjalan sesudahnya.
    let buku = pilih_akun.map(|a| {
        let (_, _, normal) = akun(&a);
        let bertanda = |d: i64, kr: i64| if normal == "debit" { d - kr } else { kr - d };
        let (mut awal, mut jalan, mut baris) = (0, 0, Vec::new());
        for e in &semua {
            for (_, d, kr) in e.baris.iter().filter(|(x, _, _)| *x == a) {
                if e.tanggal < lo { awal += bertanda(*d, *kr); }
                else if e.tanggal < hi {
                    jalan += bertanda(*d, *kr);
                    baris.push((e, *d, *kr, jalan));
                }
            }
        }
        json!({ "akun": info_akun(&a), "awal": awal, "akhir": awal + jalan,
                "baris": baris.iter().map(|(e, d, kr, saldo)| json!({ "tanggal": e.tanggal, "nomor": e.nomor, "uraian": e.uraian, "sumber": e.sumber, "debit": d, "kredit": kr, "saldo": saldo + awal })).collect::<Vec<_>>() })
    });

    Ok(ok(json!({
        "kantor_id": k.kantor, "dari": k.dari, "sampai": k.sampai, "data_per": data_per(&s.db, &t, k.kantor).await?,
        "akuntansi": {
            "jurnal": jurnal, "jurnal_total": dalam.len(),
            "neraca": { "baris": neraca, "total_debit": td, "total_kredit": tk, "seimbang": td == tk, "peringatan": peringatan },
            "uji": { "jurnal": semua.len(), "tidak_seimbang": tidak_seimbang },
            "akun": bergerak.keys().map(|(_, a)| info_akun(a)).collect::<Vec<_>>(),
            "buku": buku,
        }
    })))
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/laporan/akuntansi", get(akuntansi))
}
