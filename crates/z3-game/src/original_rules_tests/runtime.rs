use z3_verify::console::runtime::*;

#[test]
fn every_reference_snapshot_decodes_and_reencodes_byte_identically() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../saves/ref");
    let mut count = 0;
    for entry in std::fs::read_dir(directory).expect("reference save directory") {
        let path = entry.expect("reference save entry").path();
        if path.extension().and_then(std::ffi::OsStr::to_str) != Some("sav") {
            continue;
        }
        let file = std::fs::read(&path).expect("reference save");
        let start = file.len() - LEGACY_SNAPSHOT_LEN;
        let original = &file[start..];
        let mut runtime = crate::new_runtime();
        let mut imported = original.to_vec();
        runtime
            .internal_save_load(&mut imported, true)
            .expect("decode reference snapshot");
        let mut encoded = vec![0; LEGACY_SNAPSHOT_LEN];
        runtime
            .internal_save_load(&mut encoded, false)
            .expect("encode reference snapshot");
        assert_eq!(encoded, original, "{}", path.display());
        count += 1;
    }
    assert_eq!(count, 13);
}
