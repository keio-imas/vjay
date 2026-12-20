use super::*;
#[test]
fn settings_roundtrip_survives_atomic_replacement_and_rejects_invalid_files() {
    let path = std::env::temp_dir().join(format!("vjay-preferences-{}.json", std::process::id()));
    let store = JsonSettingsStore(path.clone());
    let mut p = Preferences::default();
    store.save(&p).unwrap();
    p.default_project_name = "Camera set.vjay.json".into();
    p.icon_tooltips = false;
    p.dependencies.automatic = false;
    p.dependencies.paths[2] = r"C:\Video Tools\yt-dlp.exe".into();
    p.audio.channel_pair = 2;
    p.video.fullscreen = true;
    p.video.previews.program = None;
    p.video.previews.nodes = Some(120);
    store.save(&p).unwrap();
    assert_eq!(store.load().unwrap(), p);
    std::fs::write(&path, b"{\"video\":{\"frame_rate\":120}}").unwrap();
    let migrated = store.load().unwrap();
    assert!(migrated.icon_tooltips);
    assert!(migrated.dependencies.automatic);
    assert_eq!(migrated.video.frame_rate, 120);
    assert_eq!(migrated.video.previews.program, Some(60));
    assert_eq!(migrated.video.previews.nodes, Some(30));
    for invalid in [0, 14, 241] {
        p.video.previews.nodes = Some(invalid);
        assert!(store.save(&p).unwrap_err().contains("Preview frame rate"));
    }
    std::fs::write(&path, b"{\"video\":{\"frame_rate\":0}}").unwrap();
    assert!(store.load().is_err());
    std::fs::write(&path, vec![0; 65537]).unwrap();
    assert!(store.load().unwrap_err().contains("64 KiB"));
    std::fs::remove_file(path).unwrap();
    assert_eq!(store.load().unwrap(), Preferences::default());
}
