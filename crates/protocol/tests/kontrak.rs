//! Tes kontrak: contoh JSON dari docs/api/ (repo server pusat) harus terbaca oleh tipe-tipe
//! ini dan kembali menjadi JSON yang sama. Server memakai tipe yang sama.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use usahaku_protocol::api::*;

fn roundtrip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(json: &str) -> T {
    let asli: Value = serde_json::from_str(json).unwrap();
    let t: T = serde_json::from_str(json).expect("fixture harus terbaca");
    assert_eq!(serde_json::to_value(&t).unwrap(), asli, "hasil serialisasi harus sama dengan fixture");
    t
}

#[test]
fn aktivasi() {
    let req: ActivationRequest = roundtrip(include_str!("fixtures/aktivasi_request.json"));
    assert_eq!((req.platform, req.kantor_id), (Platform::Windows, None));
    let res: Envelope<ActivationResponse> = roundtrip(include_str!("fixtures/aktivasi_response.json"));
    assert_eq!((res.data.slot.maks, res.data.lisensi.berakhir.as_str()), (1, "2027-12-31"));
}

#[test]
fn sinkron() {
    let req: PushRequest = roundtrip(include_str!("fixtures/push_request.json"));
    assert!(req.baris.len() <= MAX_BARIS_PER_PUSH && usahaku_protocol::is_sync_table(&req.tabel));
    let res: Envelope<PushResponse> = roundtrip(include_str!("fixtures/push_response.json"));
    assert_eq!(res.data.ditolak[0].kode, kode::TABEL_TIDAK_DIKENAL);
}

#[test]
fn galat() {
    let e: ErrorEnvelope = roundtrip(include_str!("fixtures/galat.json"));
    assert_eq!(e.error.kode, kode::SERIAL_TIDAK_VALID);
}
