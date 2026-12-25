//! Finding plugins in scratch XDG directories: Extensions under `anyview/extensions`.

use crate::support;

use anyview_plugin::{Origin, PluginError};
use std::os::unix::fs::PermissionsExt;
use support::{FAKE, Scratch, Where, fake_manifest};

#[test]
fn manifests_are_found_in_the_user_and_the_system_directories() {
    let scratch = Scratch::new();
    scratch.install(Where::User, "mine", 1, &[]);
    scratch.install(Where::System, "theirs", 1, &[]);
    let found = anyview_system::discover(&scratch.env);
    let ids: Vec<_> = found
        .plugins
        .installed()
        .iter()
        .map(|plugin| (plugin.manifest.id.as_str().to_owned(), plugin.origin))
        .collect();
    assert_eq!(
        ids,
        [
            ("mine".to_owned(), Origin::User),
            ("theirs".to_owned(), Origin::System)
        ]
    );
    assert!(found.rejected.is_empty());
}

#[test]
fn a_named_folder_stands_in_for_the_users_directory() {
    let scratch = Scratch::new();
    scratch.install(Where::User, "mine", 1, &[]);
    scratch.install(Where::System, "theirs", 1, &[]);
    let found = anyview_system::discover_in(&scratch.env, &scratch.env.dirs.config);
    let ids: Vec<_> = found
        .plugins
        .installed()
        .iter()
        .map(|plugin| plugin.manifest.id.as_str().to_owned())
        .collect();
    assert_eq!(ids, ["theirs"]);
}

#[test]
fn the_user_directory_overrides_the_system_directory() {
    let scratch = Scratch::new();
    scratch.install(Where::System, "tool", 1, &["--fault", "mute"]);
    scratch.install(Where::User, "tool", 1, &[]);
    let found = anyview_system::discover(&scratch.env);
    assert_eq!(found.plugins.installed().len(), 1);
    let plugin = &found.plugins.installed()[0];
    assert_eq!(plugin.origin, Origin::User);
    assert!(plugin.manifest.program.as_ref().unwrap().args.is_empty());
}

#[test]
fn a_plugin_with_the_same_id_and_a_newer_protocol_than_the_viewer_is_set_aside() {
    let scratch = Scratch::new();
    scratch.install(Where::System, "tool", 1, &[]);
    scratch.install(Where::User, "tool", 2, &[]);
    let found = anyview_system::discover(&scratch.env);
    assert_eq!(found.plugins.installed()[0].manifest.protocol, 1);
    assert_eq!(
        found.plugins.unusable()[0].reason,
        PluginError::ProtocolUnsupported {
            protocol: 2,
            supported: 1
        }
    );
}

#[test]
fn malformed_and_misnamed_manifests_are_rejected_without_hiding_the_good_ones() {
    let scratch = Scratch::new();
    scratch.install(Where::User, "good", 1, &[]);
    let bad = scratch.write_extension(Where::User, "bad", "id = \n");
    let misnamed =
        scratch.write_extension(Where::User, "other", &fake_manifest("not-other", 1, &[]));
    let found = anyview_system::discover(&scratch.env);
    assert_eq!(found.plugins.installed().len(), 1);
    let rejected: Vec<_> = found
        .rejected
        .iter()
        .map(|r| (r.file.clone(), format!("{:?}", r.error)))
        .collect();
    assert_eq!(rejected.len(), 2);
    assert_eq!(rejected[0].0, bad);
    assert!(rejected[0].1.starts_with("Syntax"), "{}", rejected[0].1);
    assert_eq!(rejected[1].0, misnamed);
    assert!(
        rejected[1].1.starts_with("IdFolderMismatch"),
        "{}",
        rejected[1].1
    );
}

#[test]
fn a_missing_or_unrunnable_program_makes_the_plugin_unusable() {
    let scratch = Scratch::new();
    let missing = fake_manifest("gone", 1, &[]).replace(FAKE, "/nonexistent/anyview-gone");
    scratch.write_extension(Where::User, "gone", &missing);
    let plain = scratch.dir.path().join("plain-file");
    std::fs::write(&plain, "not a program").unwrap();
    std::fs::set_permissions(&plain, std::fs::Permissions::from_mode(0o644)).unwrap();
    let flat = fake_manifest("flat", 1, &[]).replace(FAKE, plain.to_str().unwrap());
    scratch.write_extension(Where::User, "flat", &flat);
    let found = anyview_system::discover(&scratch.env);
    assert!(found.plugins.installed().is_empty());
    let reasons: Vec<_> = found
        .plugins
        .unusable()
        .iter()
        .map(|u| (u.id.as_str().to_owned(), u.reason.clone()))
        .collect();
    assert_eq!(
        reasons,
        [
            (
                "flat".to_owned(),
                PluginError::NotExecutable { path: plain }
            ),
            (
                "gone".to_owned(),
                PluginError::FileMissing {
                    path: "/nonexistent/anyview-gone".into()
                }
            )
        ]
    );
}

#[test]
fn a_broken_user_copy_does_not_hide_the_working_system_one() {
    let scratch = Scratch::new();
    scratch.install(Where::System, "tool", 1, &[]);
    let broken = fake_manifest("tool", 1, &[]).replace(FAKE, "/nonexistent/tool");
    scratch.write_extension(Where::User, "tool", &broken);
    let found = anyview_system::discover(&scratch.env);
    assert_eq!(found.plugins.installed()[0].origin, Origin::System);
}

#[test]
fn no_plugin_folders_is_an_empty_registry() {
    let scratch = Scratch::new();
    let found = anyview_system::discover(&scratch.env);
    assert!(found.plugins.installed().is_empty());
    assert!(found.rejected.is_empty());
}

/// The names of the plugins found and the files refused, with why.
fn outcome(scratch: &Scratch) -> (Vec<String>, Vec<(std::path::PathBuf, String)>) {
    let found = anyview_system::discover(&scratch.env);
    (
        found
            .plugins
            .installed()
            .iter()
            .map(|plugin| plugin.manifest.id.as_str().to_owned())
            .collect(),
        found
            .rejected
            .iter()
            .map(|r| (r.file.clone(), format!("{:?}", r.error)))
            .collect(),
    )
}

#[test]
fn a_program_path_that_climbs_out_of_its_folder_is_refused() {
    let scratch = Scratch::new();
    let climbing = fake_manifest("climbing", 1, &[]).replace(FAKE, "../climbing/run");
    let file = scratch.write_extension(Where::User, "climbing", &climbing);
    let (installed, rejected) = outcome(&scratch);
    assert!(installed.is_empty());
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0].0, file);
    assert!(
        rejected[0].1.starts_with("PathEscapes"),
        "{}",
        rejected[0].1
    );
}

#[test]
fn a_program_linked_out_of_its_folder_sets_the_plugin_aside() {
    let scratch = Scratch::new();
    let linked = fake_manifest("linked", 1, &[]).replace(FAKE, "run");
    let file = scratch.write_extension(Where::User, "linked", &linked);
    std::os::unix::fs::symlink(FAKE, file.with_file_name("run")).unwrap();
    let found = anyview_system::discover(&scratch.env);
    assert!(found.plugins.installed().is_empty());
    let unusable = found.plugins.unusable();
    assert_eq!(unusable.len(), 1);
    assert!(
        matches!(unusable[0].reason, PluginError::PathEscapes { .. }),
        "{:?}",
        unusable[0].reason
    );
}

/// Writes the manifest of `id` into the folder an install made under the earlier name used.
fn write_earlier(scratch: &Scratch, id: &str) {
    let folder = scratch.env.dirs.data.join("bardo/extensions").join(id);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("extension.toml"), fake_manifest(id, 1, &[])).unwrap();
}

#[test]
fn a_plugin_installed_under_the_earlier_folder_and_id_is_found_under_the_new_id() {
    let scratch = Scratch::new();
    write_earlier(&scratch, "org.bardo.anyview.Heif");
    let (installed, rejected) = outcome(&scratch);
    assert_eq!(installed, ["io.github.PoHsuanLai.anyview.Heif"]);
    assert!(rejected.is_empty(), "{rejected:?}");
}

#[test]
fn the_new_folder_wins_over_the_earlier_one() {
    let scratch = Scratch::new();
    write_earlier(&scratch, "org.bardo.anyview.Heif");
    let new = "io.github.PoHsuanLai.anyview.Heif";
    scratch.install(Where::User, new, 1, &["--new"]);
    let plugin = scratch.plugin(new);
    assert_eq!(plugin.manifest.program.unwrap().args, ["--new"]);
    assert_eq!(scratch.plugins().installed().len(), 1);
}
