//! Where this user's viewer listens, and the lock that says one is running: a Unix socket (a named
//! pipe on Windows) beside a file the kernel releases with the process, however it ends.

use base_xdg::Xdg;
use interprocess::ConnectWaitMode;
#[cfg(windows)]
use interprocess::local_socket::GenericNamespaced;
use interprocess::local_socket::{
    ConnectOptions, GenericFilePath, Listener, ListenerOptions, Name, prelude::*,
};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A connection between two launches: a Unix socket on Linux and macOS, a named pipe on Windows.
pub(super) type Stream = interprocess::local_socket::Stream;

/// The viewer's directory under the runtime directory, and the first half of its pipe name.
const AGENT: &str = "anyview";
/// How long one knock may take: a busy pipe would otherwise wait for ever.
const KNOCK_WAIT: Duration = Duration::from_secs(2);
/// The longest a Unix socket path may be, with its terminating NUL.
#[cfg(unix)]
const SUN_PATH: usize = if cfg!(target_os = "macos") { 104 } else { 108 };

/// Why the agent could not be found or claimed.
#[derive(Debug, thiserror::Error)]
pub(super) enum AgentError {
    #[error("another viewer already holds the lock")]
    AlreadyRunning,
    #[error("no directory for the socket: {0}")]
    Homeless(&'static str),
    #[cfg(unix)]
    #[error("the socket path {} is longer than a socket address holds", .0.display())]
    TooLong(PathBuf),
    #[cfg(unix)]
    #[error("{} is not this user's alone, so it was not used", .0.display())]
    Unsafe(PathBuf),
    #[error("{}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
}

fn at(path: &Path) -> impl FnOnce(io::Error) -> AgentError + '_ {
    move |source| AgentError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// What clients connect to.
#[derive(Debug, Clone)]
enum Endpoint {
    #[cfg(unix)]
    Socket(PathBuf),
    #[cfg(windows)]
    Pipe(String),
}

/// The viewer's two addresses: the one clients knock on and the lock the kernel arbitrates.
#[derive(Debug, Clone)]
pub(super) struct Agent {
    endpoint: Endpoint,
    lock: PathBuf,
}

impl Agent {
    /// The agent where the platform puts one: under `$XDG_RUNTIME_DIR` on Linux (the user's
    /// `/run/user` directory or `~/.cache` without it), `$TMPDIR` on macOS, and a pipe named for
    /// the user on Windows.
    pub(super) fn here() -> Result<Agent, AgentError> {
        #[cfg(windows)]
        {
            let user = std::env::var("USERNAME").unwrap_or_else(|_| "default".to_owned());
            let dir = std::env::var_os("LOCALAPPDATA")
                .or_else(|| std::env::var_os("TEMP"))
                .ok_or(AgentError::Homeless("neither LOCALAPPDATA nor TEMP is set"))?;
            Ok(Agent {
                endpoint: Endpoint::Pipe(format!("{AGENT}-{user}")),
                lock: PathBuf::from(dir).join(AGENT).join("agent.lock"),
            })
        }
        #[cfg(target_os = "macos")]
        {
            let dir = std::env::var_os("TMPDIR")
                .map(PathBuf::from)
                .or_else(|| {
                    Xdg::process()
                        .home()
                        .map(|home| home.join("Library/Caches"))
                })
                .ok_or(AgentError::Homeless("neither TMPDIR nor HOME is set"))?;
            Agent::socket(&dir)
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let xdg = Xdg::process();
            let dir = xdg
                .runtime_dir()
                .or_else(runtime_dir_by_uid)
                .or_else(|| xdg.home().map(|home| home.join(".cache")))
                .ok_or(AgentError::Homeless(
                    "neither XDG_RUNTIME_DIR nor HOME is set",
                ))?;
            Agent::socket(&dir)
        }
    }

    /// The agent with its socket and lock inside `dir`, and nothing outside it.
    pub(super) fn under(dir: &Path) -> Result<Agent, AgentError> {
        #[cfg(unix)]
        {
            Agent::socket(dir)
        }
        #[cfg(windows)]
        {
            // A pipe name is machine-wide, so it carries a name taken from the directory: two
            // scratch directories are two agents here too.
            let hash = dir.to_string_lossy().chars().fold(0u64, |hash, c| {
                hash.wrapping_mul(31).wrapping_add(u64::from(c))
            });
            Ok(Agent {
                endpoint: Endpoint::Pipe(format!("{AGENT}-scratch{hash:x}")),
                lock: dir.join(AGENT).join("agent.lock"),
            })
        }
    }

    #[cfg(unix)]
    fn socket(dir: &Path) -> Result<Agent, AgentError> {
        let home = dir.join(AGENT);
        let socket = home.join("agent.sock");
        if socket.as_os_str().len() + 1 > SUN_PATH {
            return Err(AgentError::TooLong(socket));
        }
        Ok(Agent {
            endpoint: Endpoint::Socket(socket),
            lock: home.join("agent.lock"),
        })
    }

    fn name(&self) -> io::Result<Name<'_>> {
        match &self.endpoint {
            #[cfg(unix)]
            Endpoint::Socket(path) => path.as_os_str().to_fs_name::<GenericFilePath>(),
            #[cfg(windows)]
            Endpoint::Pipe(pipe) => pipe.as_str().to_ns_name::<GenericNamespaced>(),
        }
    }

    /// Take the lock and open the door, or report that another process holds the lock.
    pub(super) fn listen(&self) -> Result<Listening, AgentError> {
        if let Some(parent) = self.lock.parent() {
            private_dir(parent)?;
        }
        let held = open_lock(&self.lock)?;
        match held.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => return Err(AgentError::AlreadyRunning),
            Err(std::fs::TryLockError::Error(error)) => return Err(at(&self.lock)(error)),
        }
        #[cfg(unix)]
        let Endpoint::Socket(socket) = &self.endpoint;
        // Past the lock, so a socket still here was left by a process that is gone.
        #[cfg(unix)]
        if socket.exists() {
            std::fs::remove_file(socket).map_err(at(socket))?;
        }
        let name = self.name().map_err(at(&self.lock))?;
        let options = ListenerOptions::new().name(name).reclaim_name(false);
        // Only the pipe's owner may connect; the default descriptor lets any local user.
        #[cfg(windows)]
        let options = {
            use interprocess::os::windows::local_socket::ListenerOptionsExt;
            use interprocess::os::windows::security_descriptor::SecurityDescriptor;
            let sddl = widestring::U16CString::from_str("D:P(A;;GA;;;OW)").map_err(|error| {
                at(&self.lock)(io::Error::new(io::ErrorKind::InvalidData, error))
            })?;
            let descriptor = SecurityDescriptor::deserialize(&sddl).map_err(at(&self.lock))?;
            options.security_descriptor(descriptor)
        };
        let listener = options.create_sync().map_err(at(&self.lock))?;
        Ok(Listening {
            listener,
            #[cfg(unix)]
            socket: socket.clone(),
            _lock: held,
        })
    }

    /// Knock. `Ok(None)` means nobody is home; nothing is ever removed here.
    pub(super) fn connect(&self) -> Result<Option<Stream>, AgentError> {
        #[cfg(unix)]
        {
            let Endpoint::Socket(path) = &self.endpoint;
            if !path.exists() {
                return Ok(None);
            }
        }
        let reached = ConnectOptions::new()
            .name(self.name().map_err(at(&self.lock))?)
            .wait_mode(ConnectWaitMode::Timeout(KNOCK_WAIT))
            .connect_sync();
        match reached {
            Ok(stream) => {
                self.same_owner(&stream)?;
                Ok(Some(stream))
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::ConnectionRefused
                        | io::ErrorKind::NotFound
                        | io::ErrorKind::ConnectionReset
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(at(&self.lock)(error)),
        }
    }

    /// Refuse a socket whose other end is another user's process, before anything is sent to it.
    #[cfg(target_os = "linux")]
    fn same_owner(&self, stream: &Stream) -> Result<(), AgentError> {
        let Stream::UdSocket(socket) = stream;
        let peer = rustix::net::sockopt::socket_peercred(socket.inner())
            .map_err(|error| at(&self.lock)(error.into()))?;
        if peer.uid == rustix::process::geteuid() {
            Ok(())
        } else {
            Err(AgentError::Unsafe(self.lock.clone()))
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn same_owner(&self, _stream: &Stream) -> Result<(), AgentError> {
        Ok(())
    }
}

/// The open door and the lock that proves this is the only one. Dropping it removes the socket,
/// then releases the lock.
#[derive(Debug)]
pub(super) struct Listening {
    listener: Listener,
    #[cfg(unix)]
    socket: PathBuf,
    // Declared last, so it is released after the socket is gone.
    _lock: File,
}

impl Listening {
    /// Wait for the next client.
    pub(super) fn accept(&self) -> io::Result<Stream> {
        self.listener.accept()
    }
}

#[cfg(unix)]
impl Drop for Listening {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.socket)
            && error.kind() != io::ErrorKind::NotFound
        {
            log::warn!("the viewer's socket was not removed: {error}");
        }
    }
}

/// `/run/user/<uid>`, for a session that never set `XDG_RUNTIME_DIR`.
#[cfg(all(unix, not(target_os = "macos")))]
fn runtime_dir_by_uid() -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt as _;
    let uid = rustix::process::getuid().as_raw();
    let path = PathBuf::from(format!("/run/user/{uid}"));
    // A directory that cannot be read is not there to be used.
    let meta = std::fs::metadata(&path).ok()?;
    (meta.is_dir() && meta.uid() == uid).then_some(path)
}

/// The lock file, created owner-only. A symlink at the path is refused, and so is a file this user
/// does not own. It is never deleted: that would let two processes each lock a file of the name.
#[cfg(unix)]
fn open_lock(path: &Path) -> Result<File, AgentError> {
    use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(path)
        .map_err(at(path))?;
    let meta = file.metadata().map_err(at(path))?;
    if meta.uid() != rustix::process::geteuid().as_raw() {
        return Err(AgentError::Unsafe(path.to_path_buf()));
    }
    Ok(file)
}

#[cfg(not(unix))]
fn open_lock(path: &Path) -> Result<File, AgentError> {
    std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(at(path))
}

/// Make `dir` a directory only this user can enter: it is the whole of the socket's
/// authentication, so one that is a symlink or somebody else's is refused.
#[cfg(unix)]
fn private_dir(dir: &Path) -> Result<(), AgentError> {
    use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, PermissionsExt as _};
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(at(dir))?;
    let meta = std::fs::symlink_metadata(dir).map_err(at(dir))?;
    if !meta.is_dir() || meta.uid() != rustix::process::geteuid().as_raw() {
        return Err(AgentError::Unsafe(dir.to_path_buf()));
    }
    if meta.mode() & 0o077 != 0 {
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).map_err(at(dir))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn private_dir(dir: &Path) -> Result<(), AgentError> {
    // Windows inherits the access list of `%LOCALAPPDATA%`, which is per-user.
    std::fs::create_dir_all(dir).map_err(at(dir))
}
