mod common;

use std::fs;
use std::path::PathBuf;

use plattenbau_core::bluray::bdav;
use plattenbau_core::source::{SourceKind, detect_source};

#[test]
fn detects_bdav_root_with_index_bdav() {
    let d = common::scratch_dir("bdav-detect-root");
    fs::create_dir_all(d.join("BDAV")).unwrap();
    fs::write(d.join("BDAV/index.bdav"), b"x").unwrap();
    assert_eq!(
        detect_source(&d).unwrap(),
        SourceKind::Bdav { root: d.clone() }
    );
}

#[test]
fn detects_bdav_with_playlist_and_stream() {
    let d = common::scratch_dir("bdav-detect-playlist-stream");
    fs::create_dir_all(d.join("BDAV/PLAYLIST")).unwrap();
    fs::create_dir_all(d.join("BDAV/STREAM")).unwrap();
    assert_eq!(
        detect_source(&d).unwrap(),
        SourceKind::Bdav { root: d.clone() }
    );
}

#[test]
fn selecting_bdav_subfolder_uses_parent_as_root() {
    let d = common::scratch_dir("bdav-detect-sub");
    let bdav_dir = d.join("BDAV");
    fs::create_dir_all(&bdav_dir).unwrap();
    fs::write(bdav_dir.join("index.bdav"), b"x").unwrap();
    assert_eq!(
        detect_source(&bdav_dir).unwrap(),
        SourceKind::Bdav { root: d.clone() }
    );
}

#[test]
fn detects_avchd_83_names() {
    let d = common::scratch_dir("avchd-detect-83");
    fs::create_dir_all(d.join("BDMV/PLAYLIST")).unwrap();
    fs::write(d.join("BDMV/INDEX.BDM"), b"x").unwrap();
    assert_eq!(
        detect_source(&d).unwrap(),
        SourceKind::Avchd { root: d.clone() }
    );
}

#[test]
fn normal_bdmv_stays_bluray_folder() {
    let d = common::scratch_dir("bdav-detect-bdmv");
    fs::create_dir_all(d.join("BDMV")).unwrap();
    fs::write(d.join("BDMV/index.bdmv"), b"x").unwrap();
    assert_eq!(
        detect_source(&d).unwrap(),
        SourceKind::BlurayFolder { root: d.clone() }
    );
}

#[test]
fn clips_are_sorted_numerically() {
    let d = common::scratch_dir("bdav-clips-numeric");
    let stream = d.join("BDAV/STREAM");
    fs::create_dir_all(&stream).unwrap();
    for n in ["10.m2ts", "2.m2ts", "1.m2ts", "100000.m2ts"] {
        fs::write(stream.join(n), b"x").unwrap();
    }
    let names: Vec<String> = bdav::clips(&d)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["1.m2ts", "2.m2ts", "10.m2ts", "100000.m2ts"]);
}

#[test]
fn clips_include_avchd_mts() {
    let d = common::scratch_dir("bdav-clips-mts");
    let stream = d.join("BDMV/STREAM");
    fs::create_dir_all(&stream).unwrap();
    fs::write(d.join("BDMV/INDEX.BDM"), b"x").unwrap();
    for n in ["00002.MTS", "00001.mts", "00003.m2ts"] {
        fs::write(stream.join(n), b"x").unwrap();
    }
    let names: Vec<String> = bdav::clips(&d)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["00001.mts", "00002.MTS", "00003.m2ts"]);
}

#[test]
fn clips_ignore_non_numeric_and_other_files() {
    let d = common::scratch_dir("bdav-clips-ignore");
    let stream = d.join("BDAV/STREAM");
    fs::create_dir_all(&stream).unwrap();
    for n in ["00001.m2ts", "notanumber.m2ts", "notes.txt", "00002.MPLS"] {
        fs::write(stream.join(n), b"x").unwrap();
    }
    let names: Vec<String> = bdav::clips(&d)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["00001.m2ts"]);
}

#[test]
fn clips_without_stream_folder_is_empty() {
    let d = common::scratch_dir("bdav-clips-empty");
    assert!(bdav::clips(&d).is_empty());
    fs::create_dir_all(d.join("BDAV/STREAM")).unwrap();
    assert!(bdav::clips(&d).is_empty());
}

#[test]
fn concat_list_escapes_quotes_spaces_and_unicode() {
    let clips = vec![
        PathBuf::from("/tmp/Mein 'Clip' 1 – Über.m2ts"),
        PathBuf::from("/tmp/zweiter Clip.m2ts"),
    ];
    let list = bdav::concat_list(&clips);
    assert_eq!(
        list,
        "file '/tmp/Mein '\\''Clip'\\'' 1 – Über.m2ts'\nfile '/tmp/zweiter Clip.m2ts'\n"
    );
}

#[test]
fn concat_list_uses_absolute_paths() {
    let list = bdav::concat_list(&[PathBuf::from("rel clip.m2ts")]);
    let line = list.lines().next().unwrap();
    assert!(line.starts_with("file '/"), "{line}");
    let cwd = std::env::current_dir().unwrap().display().to_string();
    assert!(line.contains(&cwd), "{line}");
}

#[test]
fn is_encrypted_detects_each_marker() {
    let d = common::scratch_dir("bdav-enc-mkb");
    fs::create_dir_all(d.join("AACS")).unwrap();
    fs::write(d.join("AACS/MKB_RW.inf"), b"x").unwrap();
    assert!(bdav::is_encrypted(&d));

    let d = common::scratch_dir("bdav-enc-unit");
    fs::create_dir_all(d.join("AACS/AACS_av")).unwrap();
    fs::write(d.join("AACS/AACS_av/Unit_Key_RW.inf"), b"x").unwrap();
    assert!(bdav::is_encrypted(&d));

    let d = common::scratch_dir("bdav-enc-aacs-av-dir");
    fs::create_dir_all(d.join("AACS/AACS_av")).unwrap();
    assert!(bdav::is_encrypted(&d));

    let d = common::scratch_dir("bdav-enc-root-aacs-av");
    fs::create_dir_all(d.join("AACS_av")).unwrap();
    fs::write(d.join("AACS_av/Unit_Key_RW.inf"), b"x").unwrap();
    assert!(bdav::is_encrypted(&d));

    let d = common::scratch_dir("bdav-enc-cci");
    fs::create_dir_all(d.join("BDAV")).unwrap();
    fs::write(d.join("BDAV/CPSUnit00001.cci"), b"x").unwrap();
    assert!(bdav::is_encrypted(&d));

    let d = common::scratch_dir("bdav-enc-none");
    fs::create_dir_all(d.join("BDAV/STREAM")).unwrap();
    assert!(!bdav::is_encrypted(&d));
}

#[test]
fn warning_texts_are_plain_german() {
    assert!(bdav::BDAV_WARNING.contains("BDAV (Recorder-Aufnahme) erkannt"));
    assert!(bdav::BDAV_WARNING.contains("Clipfolge"));
    assert!(bdav::BDAV_ENCRYPTED_WARNING.contains("AACS-recordable"));
    assert!(bdav::BDAV_ENCRYPTED_WARNING.contains("MakeMKV"));
}
