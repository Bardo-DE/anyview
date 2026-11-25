//! Printing and revealing against a private session bus that has no portal and no file manager:
//! the answers a desktop without them gives.

#![cfg(feature = "desktop")]

use crate::support;

use anyview_core::FilePath;
use anyview_platform::PlatformError;
use anyview_system::linux::{FileManagerReveal, PortalPrinter};
use anyview_system::{JobTitle, PrintOutcome, Printer, Reveal, SystemError};
use base_testkit::PrivateBus;
use support::env_of;

#[tokio::test]
async fn printing_without_a_portal_asks_the_caller_to_open_the_pdf_instead() {
    let bus = PrivateBus::start();
    let outcome = PortalPrinter::new(env_of(&bus))
        .print(b"%PDF-1.7", &JobTitle("Report".to_owned()))
        .await
        .unwrap();
    assert_eq!(outcome, PrintOutcome::NoDialog);
}

#[tokio::test]
async fn printing_without_a_bus_asks_the_caller_to_open_the_pdf_instead() {
    let scratch = tempfile::tempdir().unwrap();
    let env = anyview_system::SystemEnv::isolated(scratch.path());
    let outcome = PortalPrinter::new(env)
        .print(b"%PDF-1.7", &JobTitle("Report".to_owned()))
        .await
        .unwrap();
    assert_eq!(outcome, PrintOutcome::NoDialog);
}

#[tokio::test]
async fn revealing_without_a_file_manager_reports_the_failed_call() {
    let bus = PrivateBus::start();
    let file = FilePath::new("/pics/a.png").unwrap();
    let error = FileManagerReveal::new(env_of(&bus))
        .reveal(&file)
        .await
        .unwrap_err();
    assert!(
        matches!(error, SystemError::Platform(PlatformError::Bus { .. })),
        "{error:?}"
    );
}
