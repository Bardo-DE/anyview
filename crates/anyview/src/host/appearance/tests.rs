use super::*;
use anyview_ui::Look;
use settings_store_fs::ConfigRoot;
use settings_types::AppName;
use std::path::Path;
use std::time::Duration;
use ui_components::prelude::{Scheme, SystemSettings, Theme};
use ui_components::style::kit::Slot;
use ui_extensions::Search;
use ui_host_hooks::TokioSpawner;

fn store(dir: &Path) -> Store {
    Store::new(ConfigRoot::Scratch(dir.to_path_buf()), AppName::BARDO)
}

/// The program's styling in a scratch directory: its `style.css` is `dir/anyview/style.css` (the program is not part of the desktop).
fn styling(dir: &Path) -> Styling {
    Styling::new(
        Store::new(
            ConfigRoot::Scratch(dir.to_path_buf()),
            AppName::foreign("anyview"),
        ),
        Search::new(&dir.join("data"), &[]),
        dir.join("state"),
    )
}

fn theme_of(look: &Look) -> Theme {
    look.appearance.theme
}

/// Replace the file the way the settings app does: a sibling written whole, then renamed over it.
fn replace(path: &Path, text: &str) {
    let sibling = path.with_extension("toml.new");
    std::fs::write(&sibling, text).unwrap();
    std::fs::rename(&sibling, path).unwrap();
}

fn dark_system() -> SystemSettingsSource {
    SystemSettingsSource::Fixed(SystemSettings::default().with_scheme(Scheme::Dark))
}

#[test]
fn the_file_in_a_scratch_directory_is_followed_through_a_rename_over_it() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let path = store.path::<AppearanceFile>().unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    replace(&path, "[appearance]\ntheme = \"light\"\n");

    let appearances = runtime.block_on(Appearances::follow(
        store,
        styling(dir.path()),
        dark_system(),
        Arc::new(TokioSpawner::on(runtime.handle().clone())),
    ));
    assert_eq!(
        theme_of(&appearances.current()),
        Theme::Light,
        "the file's first read"
    );
    assert_eq!(
        appearances.current().system.scheme,
        Scheme::Dark,
        "the desktop's answer"
    );

    let mut feed = appearances.feed();
    replace(&path, "[appearance]\ntheme = \"dark\"\n");
    // The feed may first hand over a look it had before the edit; the edit's look follows.
    let arrived = runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(10), async {
            while let Some(look) = feed.changed().await {
                if theme_of(&look) == Theme::Dark {
                    return Some(look);
                }
            }
            None
        })
        .await
    });
    assert!(
        matches!(arrived, Ok(Some(_))),
        "the change arrives: {arrived:?}"
    );
    assert_eq!(theme_of(&appearances.current()), Theme::Dark);
}

#[test]
fn a_desktop_with_no_file_gets_the_defaults_and_the_program_writes_none() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let path = store.path::<AppearanceFile>().unwrap();
    let appearances = runtime.block_on(Appearances::follow(
        store,
        styling(dir.path()),
        SystemSettingsSource::Fixed(SystemSettings::default()),
        Arc::new(TokioSpawner::on(runtime.handle().clone())),
    ));
    assert_eq!(theme_of(&appearances.current()), Theme::System);
    assert!(!path.exists(), "following never writes the appearance file");
    let mut files = Vec::new();
    let mut folders = vec![dir.path().to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.push(path);
            }
        }
    }
    assert!(files.is_empty(), "nor any other file: {files:?}");
}

#[test]
fn the_look_carries_the_keys_the_file_set() {
    let environment = Environment::default();
    let look = look_of(&environment);
    assert_eq!(
        look.appearance,
        environment.settings.appearance.appearance()
    );
}

#[test]
fn the_apps_style_css_reaches_the_look_and_the_switch_decides_whether_it_is_drawn() {
    const SHEET: &str = ".viewer { --probe: 1; }\n";
    let cases = [
        ("use", "", true),
        ("off", "[appearance]\ncustom_styles = false\n", false),
    ];
    for (name, appearance, drawn) in cases {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let path = store.path::<AppearanceFile>().unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, appearance).unwrap();
        std::fs::create_dir_all(dir.path().join("anyview")).unwrap();
        std::fs::write(dir.path().join("anyview").join("style.css"), SHEET).unwrap();

        let look = runtime
            .block_on(Appearances::follow(
                store,
                styling(dir.path()),
                dark_system(),
                Arc::new(TokioSpawner::on(runtime.handle().clone())),
            ))
            .current();
        assert_eq!(look.styles.app.0, SHEET, "{name}: the sheet is read");
        let slots: Vec<Slot> = look
            .styles
            .drawn(look.custom_styles)
            .iter()
            .map(|sheet| sheet.slot)
            .collect();
        assert_eq!(slots == [Slot::App], drawn, "{name}: drawn {slots:?}");
        if !drawn {
            assert!(!look.custom_styles, "{name}");
        }
    }
}
