use super::*;
use std::path::Path;
use std::time::Duration;
use ui_components::prelude::{Scheme, SystemSettings};
use ui_components::style::kit::Slot;

/// The program's styling in a scratch directory: its `style.css` is `dir/anyview/style.css`.
fn styling(dir: &Path) -> Styling {
    Styling::new(dir.join("anyview"), dir.join("state"))
}

fn dark_system() -> System {
    System::Fixed(SystemSettings::default().with_scheme(Scheme::Dark))
}

#[test]
fn style_css_reaches_the_look_beside_the_system_s_answer_and_an_edit_follows() {
    const SHEET: &str = ".viewer { --probe: 1; }\n";
    const EDITED: &str = ".viewer { --probe: 2; }\n";
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("anyview");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("style.css"), SHEET).unwrap();
    let watcher = Watcher::start(Duration::from_millis(20)).unwrap();

    let appearances = runtime.block_on(Appearances::follow(
        styling(dir.path()),
        dark_system(),
        runtime.handle(),
        Some(&watcher),
    ));
    let look = appearances.current();
    assert_eq!(look.system.scheme, Scheme::Dark);
    assert_eq!(look.styles.app.0, SHEET);
    let slots: Vec<Slot> = look
        .styles
        .drawn(look.custom_styles)
        .iter()
        .map(|sheet| sheet.slot)
        .collect();
    assert_eq!(slots, [Slot::App]);

    let mut feed = appearances.feed();
    // Written whole beside the file and renamed over it, as an editor saves.
    let sibling = folder.join("style.css.new");
    std::fs::write(&sibling, EDITED).unwrap();
    std::fs::rename(&sibling, folder.join("style.css")).unwrap();
    let arrived = runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(10), async {
            while let Some(look) = feed.changed().await {
                if look.styles.app.0 == EDITED {
                    return true;
                }
            }
            false
        })
        .await
    });
    assert_eq!(arrived, Ok(true), "the edit arrives");
}

#[test]
fn with_no_style_css_nothing_is_drawn_and_no_file_is_written() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let watcher = Watcher::start(Duration::from_millis(20)).unwrap();
    let appearances = runtime.block_on(Appearances::follow(
        styling(dir.path()),
        System::Fixed(SystemSettings::default()),
        runtime.handle(),
        Some(&watcher),
    ));
    let look = appearances.current();
    assert!(look.styles.is_blank());
    assert!(look.rescue.is_none());
    let mut folders = vec![dir.path().to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            assert!(path.is_dir(), "a file was written: {path:?}");
            folders.push(path);
        }
    }
}
