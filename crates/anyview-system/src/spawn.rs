//! Starting a program, the one effect mail sharing needs that is not a bus call.

use crate::error::SystemError;

/// A command line: a program and its arguments, never empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Argv {
    program: String,
    args: Vec<String>,
}

impl Argv {
    /// `program` with `args`.
    #[must_use]
    pub fn new(program: impl Into<String>, args: Vec<String>) -> Argv {
        Argv {
            program: program.into(),
            args,
        }
    }

    /// `words` as a command, or `None` when there is no program in it.
    pub fn from_words(words: Vec<String>) -> Option<Argv> {
        let mut words = words.into_iter();
        let program = words.next().filter(|program| !program.is_empty())?;
        Some(Argv::new(program, words.collect()))
    }

    /// The program to run.
    pub fn program(&self) -> &str {
        &self.program
    }

    /// Its arguments.
    pub fn args(&self) -> &[String] {
        &self.args
    }
}

/// Starts a program and does not wait for it.
pub trait Spawn: std::fmt::Debug + Send + Sync {
    /// Start `argv` with no input and no output attached.
    fn spawn(&self, argv: &Argv) -> Result<(), SystemError>;
}

/// The real thing: a child process of this one.
#[derive(Debug, Clone, Copy)]
pub struct ProcessSpawn;

impl Spawn for ProcessSpawn {
    fn spawn(&self, argv: &Argv) -> Result<(), SystemError> {
        use std::process::{Command, Stdio};
        let child = Command::new(argv.program())
            .args(argv.args())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| SystemError::Spawn {
                program: argv.program().to_owned(),
                kind: error.kind(),
            })?;
        reap(child, argv.program().to_owned());
        Ok(())
    }
}

/// Wait for `child` on a thread of its own, so a program that ends is not left a zombie for the
/// life of the viewer, and say when it ends badly (an opener that cannot open anything).
fn reap(mut child: std::process::Child, program: String) {
    let waiter = std::thread::Builder::new()
        .name("anyview-reaper".to_owned())
        .spawn(move || match child.wait() {
            Ok(status) if status.success() => {}
            Ok(status) => log::warn!("{program} ended with {status}"),
            Err(error) => log::warn!("cannot wait for {program}: {error}"),
        });
    if let Err(error) = waiter {
        log::warn!("cannot reap a program: {error}");
    }
}

/// Starts nothing: what an isolated environment holds.
#[derive(Debug, Clone, Copy)]
pub struct RefuseSpawn;

impl Spawn for RefuseSpawn {
    fn spawn(&self, argv: &Argv) -> Result<(), SystemError> {
        Err(SystemError::Spawn {
            program: argv.program().to_owned(),
            kind: std::io::ErrorKind::PermissionDenied,
        })
    }
}
