//! Files, fakes and a desktop made of them.

use crate::host::{Desktop, HelperHost, Media, Services, Store, Trash, TrashError};
use crate::media::{Exports, MediaHub};
use crate::runtime::{Mailbox, Pool, PoolSize};
use crate::seam::NoticeWaker;
use anyview_core::{
    ByteLen, FileHead, FileName, FilePath, FileStamp, ModTime, Resume, SniffStep, Source,
    ZipEntries, sniff, sniff_zip,
};
use anyview_media::AudioDriver;
use anyview_store_writer::Clock;
use anyview_system::{PickOutcome, PrintOutcome};
use anyview_system::{
    testing::FakeLinks, testing::FakeMediaSession, testing::FakePicker, testing::FakePrinter,
    testing::FakeReveal, testing::FakeSettings, testing::FakeShare,
};
use anyview_ui::{Opened, StageFamily, family_of};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

/// The time every view is stamped with.
pub const NOW: u64 = 1_700_000_000;

pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0";
pub const PDF: &[u8] = b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n";

pub fn path(text: &str) -> FilePath {
    FilePath::new(text).unwrap()
}

/// `name` holding `bytes`, as the probe of a window would find it.
pub fn probed(at: &Path, name: &str, bytes: &[u8]) -> Opened {
    std::fs::write(at.join(name), bytes).unwrap();
    let file = FileName::new(name).unwrap();
    let sniffed = match sniff(&FileHead::new(bytes), &file) {
        SniffStep::Done(sniffed) => sniffed,
        // A zip is told what is inside it, as the host's probe would read: the fixtures that are
        // zips are workbooks.
        SniffStep::LookInside(probe) => sniff_zip(
            &probe,
            &ZipEntries::new(["[Content_Types].xml", "xl/workbook.xml"], None),
        ),
    };
    let stamp = FileStamp {
        len: ByteLen(bytes.len() as u64),
        modified: ModTime(1),
    };
    let family: StageFamily = family_of(sniffed.kind());
    Opened {
        source: Source::new(FilePath::new(at.join(name)).unwrap(), stamp),
        sniffed,
        family,
        resume: Resume::Nothing,
        access: anyview_ui::FileAccess::Writable,
    }
}

/// A trash that remembers what was trashed.
#[derive(Debug, Clone, Default)]
pub struct FakeTrash(Arc<Mutex<Vec<FilePath>>>);

impl FakeTrash {
    pub fn trashed(&self) -> Vec<FilePath> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Trash for FakeTrash {
    fn trash(&self, file: &FilePath) -> Result<(), TrashError> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(file.clone());
        Ok(())
    }
}

/// The fakes a desktop is made of, kept to read what they were asked.
pub struct Fakes {
    pub reveal: FakeReveal,
    pub share: FakeShare,
    pub printer: FakePrinter,
    pub trash: FakeTrash,
    pub picker: FakePicker,
    pub links: FakeLinks,
    pub settings: FakeSettings,
    /// The pool the exports run on, kept alive for the desktop's life.
    pub pool: Pool,
}

pub type TestDesktop =
    Desktop<FakeReveal, FakeShare, FakePrinter, FakeTrash, FakePicker, FakeLinks>;

/// A desktop over fakes on the current runtime, its store under `scratch`.
pub fn desktop(scratch: &Path) -> (TestDesktop, Fakes) {
    desktop_with(scratch, PickOutcome::Cancelled, None)
}

/// The same, whose missing tools `helpers` installs.
pub fn desktop_installing(scratch: &Path, helpers: Arc<HelperHost>) -> (TestDesktop, Fakes) {
    desktop_with(scratch, PickOutcome::Cancelled, Some(helpers))
}

/// The same, whose file dialog ends every request in `pick`.
pub fn desktop_choosing(scratch: &Path, pick: PickOutcome) -> (TestDesktop, Fakes) {
    desktop_with(scratch, pick, None)
}

fn desktop_with(
    scratch: &Path,
    pick: PickOutcome,
    helpers: Option<Arc<HelperHost>>,
) -> (TestDesktop, Fakes) {
    let fakes = Fakes {
        reveal: FakeReveal::default(),
        share: FakeShare::default(),
        printer: FakePrinter::answering(PrintOutcome::Printed),
        trash: FakeTrash::default(),
        picker: FakePicker::answering(pick),
        links: FakeLinks::default(),
        settings: FakeSettings::default(),
        pool: Pool::new(PoolSize::exactly(std::num::NonZeroUsize::MIN)).unwrap(),
    };
    let services = services(scratch, &fakes, helpers);
    let desktop = Desktop::new(
        tokio::runtime::Handle::current(),
        fakes.reveal.clone(),
        fakes.share.clone(),
        fakes.printer.clone(),
        fakes.trash.clone(),
        fakes.picker.clone(),
        fakes.links.clone(),
        services,
    );
    (desktop, fakes)
}

/// What the desktop keeps and plays with, under `scratch`, with the exports on the pool of `fakes`.
pub fn services(scratch: &Path, fakes: &Fakes, helpers: Option<Arc<HelperHost>>) -> Services {
    let now: Clock = Arc::new(|| NOW);
    let (_mailbox, outbox) = Mailbox::new(NoticeWaker::default());
    let media = Media {
        hub: MediaHub::start(
            &tokio::runtime::Handle::current(),
            || std::future::ready(FakeMediaSession::new()),
            None,
            AudioDriver::Null,
            Arc::new(crate::media::MediaPlugins::default()),
        ),
        exports: Arc::new(Exports::new(&fakes.pool, outbox)),
        scratch: scratch.join("cache"),
    };
    Services {
        versions: anyview_store_writer::Versions::under_state(&scratch.join("state")),
        store: Store::new(&scratch.join("store"), now),
        media,
        helpers,
        images: crate::host::ImageHost::without_plugins(),
        settings: Arc::new(fakes.settings.clone()),
    }
}
