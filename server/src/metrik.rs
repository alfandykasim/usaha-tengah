//! Metrik host untuk grafik menu Sistem: CPU, memori, disk, beban, memori proses, dan koneksi database,
//! diambil tiap 5 detik dan disimpan 1 jam terakhir di memori. Kontrak: docs/api/admin.md.
use std::{
    collections::VecDeque,
    sync::{LazyLock, Mutex},
    time::Duration,
};

use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{admin::Superadmin, api::ok, api::ApiError, AppState};

pub const INTERVAL_DETIK: u64 = 5;
const MAKS_SAMPEL: usize = 720;
static SAMPEL: LazyLock<Mutex<VecDeque<Value>>> = LazyLock::new(Mutex::default);

/// Total dan idle jiffies CPU dari baris pertama /proc/stat.
fn cpu_jiffies() -> Option<(u64, u64)> {
    let s = std::fs::read_to_string("/proc/stat").ok()?;
    let v: Vec<u64> = s
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .filter_map(|x| x.parse().ok())
        .collect();
    // idle + iowait dianggap menganggur.
    Some((v.iter().sum(), v.get(3)? + v.get(4).copied().unwrap_or(0)))
}

fn persen_cpu(lalu: (u64, u64), kini: (u64, u64)) -> Option<f64> {
    let total = kini.0.checked_sub(lalu.0)?;
    let idle = kini.1.checked_sub(lalu.1)?;
    (total > 0).then(|| bulat(100.0 * (total - idle.min(total)) as f64 / total as f64))
}

fn bulat(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// (total MB, terpakai %) dari /proc/meminfo.
fn memori() -> Option<(f64, f64)> {
    let s = std::fs::read_to_string("/proc/meminfo").ok()?;
    let ambil = |k: &str| -> Option<f64> {
        s.lines()
            .find(|l| l.starts_with(k))?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    };
    let (total, sedia) = (ambil("MemTotal:")?, ambil("MemAvailable:")?);
    Some((
        bulat(total / 1024.0),
        bulat(100.0 * (total - sedia) / total),
    ))
}

/// (total GB, terpakai GB) sistem berkas root.
fn disk() -> Option<(f64, f64)> {
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: path C-string statis dan `st` milik kita.
    if unsafe { libc::statvfs(c"/".as_ptr(), &mut st) } != 0 {
        return None;
    }
    let gb = |blok: u64| bulat(blok as f64 * st.f_frsize as f64 / 1e9);
    let total = gb(st.f_blocks as u64);
    Some((total, bulat(total - gb(st.f_bavail as u64))))
}

fn beban() -> Option<f64> {
    std::fs::read_to_string("/proc/loadavg")
        .ok()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// Pengambil sampel latar belakang; dijalankan sekali saat start.
pub async fn jalankan(db: sqlx::PgPool) {
    let mut lalu = cpu_jiffies();
    let mut detak = tokio::time::interval(Duration::from_secs(INTERVAL_DETIK));
    loop {
        detak.tick().await;
        let kini = cpu_jiffies();
        let cpu = lalu.zip(kini).and_then(|(a, b)| persen_cpu(a, b));
        lalu = kini;
        let d = disk();
        let s = json!({
            "waktu": crate::sistem::waktu_kini(),
            "cpu": cpu,
            "memori": memori().map(|m| m.1),
            "disk": d.map(|(t, p)| if t > 0.0 { bulat(100.0 * p / t) } else { 0.0 }),
            "beban": beban(),
            "proses_mb": crate::sistem::memori_mb(),
            "koneksi_db": db.size(),
        });
        if let Ok(mut q) = SAMPEL.lock() {
            if q.len() >= MAKS_SAMPEL {
                q.pop_front();
            }
            q.push_back(s);
        }
    }
}

#[derive(Deserialize)]
pub struct ParamMetrik {
    sejak: Option<String>,
}

pub async fn metrik(
    _: Superadmin,
    State(s): State<AppState>,
    Query(p): Query<ParamMetrik>,
) -> Result<Json<Value>, ApiError> {
    // Waktu RFC3339 UTC berformat sama, jadi perbandingan string = perbandingan waktu.
    let sampel: Vec<Value> = SAMPEL
        .lock()
        .map(|q| {
            q.iter()
                .filter(|v| {
                    p.sejak
                        .as_deref()
                        .is_none_or(|t| v["waktu"].as_str() > Some(t))
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let (mem_total, _) = memori().unwrap_or_default();
    let (disk_total, disk_pakai) = disk().unwrap_or_default();
    Ok(ok(json!({
        "interval_detik": INTERVAL_DETIK,
        "seri": [
            { "kunci": "cpu", "label": "CPU", "satuan": "%", "maks": 100, "aman": 60, "bahaya": 85 },
            { "kunci": "memori", "label": "Memori", "satuan": "%", "maks": 100, "aman": 70, "bahaya": 90 },
            { "kunci": "disk", "label": "Disk", "satuan": "%", "maks": 100, "aman": 75, "bahaya": 90 },
            { "kunci": "koneksi_db", "label": "Koneksi database", "satuan": "", "maks": s.db.options().get_max_connections(), "aman": s.db.options().get_max_connections() / 2, "bahaya": s.db.options().get_max_connections() * 9 / 10 },
        ],
        "info": {
            "cpu_inti": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
            "memori_total_mb": mem_total,
            "disk_total_gb": disk_total,
            "disk_terpakai_gb": disk_pakai,
            "beban": beban(),
            "os": std::env::consts::OS,
            "arsitektur": std::env::consts::ARCH,
            "region": std::env::var("FLY_REGION").ok(),
            "mesin": std::env::var("FLY_MACHINE_ID").ok(),
        },
        "sampel": sampel,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persen_cpu_dari_selisih_jiffies() {
        assert_eq!(persen_cpu((100, 50), (200, 100)), Some(50.0));
        assert_eq!(persen_cpu((100, 50), (100, 50)), None);
        assert_eq!(persen_cpu((200, 50), (100, 50)), None, "penghitung mundur");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn host_linux_terbaca() {
        let (t, p) = memori().unwrap();
        assert!(t > 0.0 && (0.0..=100.0).contains(&p));
        assert!(disk().unwrap().0 > 0.0);
        assert!(cpu_jiffies().is_some());
    }
}
