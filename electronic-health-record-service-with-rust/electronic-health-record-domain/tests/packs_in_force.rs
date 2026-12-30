//! The packs in force are kept for the whole process, so what they set is tested in a process of its own.

use electronic_health_record_domain::packs;

#[test]
fn what_an_enabled_pack_sets_reaches_the_matcher_and_the_vaccination_schedule() {
    let dir = std::env::temp_dir().join(format!("ehr-packs-in-force-{}", uuid::Uuid::new_v4()));
    let pack = dir.join("t");
    std::fs::create_dir_all(&pack).expect("create the pack");
    for (name, text) in [
        (
            "pack.toml",
            "id = \"t\"\nname = \"T\"\nversion = \"1.0.0\"\nreviewed = \"none\"\n",
        ),
        (
            "phone.toml",
            "calling_code = 353\n[[match]]\nlocal = \"087 123 4567\"\ninternational = \"+353 87 123 4567\"\n\
             [[differ]]\nlocal = \"087 123 4567\"\ninternational = \"+44 87 123 4567\"\n",
        ),
        (
            "identifiers.toml",
            "use_ihi = true\n[[match]]\na = \"8003608166690016\"\nb = \"8003608166690016\"\n\
             [[differ]]\na = \"8003608166690016\"\nb = \"8003608166690024\"\n",
        ),
        ("vaccinations.toml", "schedule = \"uk-routine-2026-09\"\n"),
    ] {
        std::fs::write(pack.join(name), text).expect("write the pack");
    }

    let loaded = packs::init(|key| match key {
        "EHR_PACKS" => Some("t".to_string()),
        "EHR_PACKS_DIR" => Some(dir.display().to_string()),
        _ => None,
    });
    std::fs::remove_dir_all(&dir).expect("remove the pack");
    assert_eq!(loaded.expect("the pack loads").calling_code, Some(353));

    let engine = packs::engine();
    assert_eq!(engine.config().default_calling_code, 353);
    assert!(engine.config().use_ihi);
    assert!(packs::vaccination_schedule().is_some());
}
