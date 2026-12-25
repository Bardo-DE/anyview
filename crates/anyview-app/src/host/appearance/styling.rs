//! The person's `style.css` for this program, above the viewer's own sheets in the cascade, and
//! the crash guard that turns it off for a start that follows two starts which never got going.
//! One value per program, read by the host; every window gets the result in its
//! [`Look`](anyview_ui::Look).

use anyview_core::FilePath;
use base_fs::{ReadCap, read_text_capped};
use std::path::PathBuf;
use ui_components::style::kit::{StyleHomes, Styles, UserStyle};
use ui_host_hooks::StylesGuard;

/// The name the crash guard keeps this program's record under.
const PROGRAM: &str = "anyview";

/// The file of the person's sheet, in the program's config directory.
const FILE: &str = "style.css";

/// The most of a `style.css` that is read; a larger file is not a stylesheet.
const SHEET_CAP: ReadCap = ReadCap::mib(1);

/// Where the person's sheet is and where the crash guard keeps its record. Both are values, so a
/// test hands its own scratch directories.
#[derive(Debug, Clone)]
pub struct Styling {
    config: PathBuf,
    state: PathBuf,
}

impl Styling {
    /// The program's styling: `config` is its config directory (`$XDG_CONFIG_HOME/anyview`,
    /// holding `style.css`) and `state` the directory of the crash guard
    /// (`$XDG_STATE_HOME/anyview`).
    #[must_use]
    pub fn new(config: PathBuf, state: PathBuf) -> Styling {
        Styling { config, state }
    }
}

/// What the program draws from the sheet, for one look.
#[derive(Debug)]
pub(super) struct Drawn {
    /// The sheet and the folder it may read files from.
    pub(super) styles: Styles,
    /// Whether it is drawn: false when the guard turned it off.
    pub(super) custom: bool,
    /// The guard, when there is a sheet.
    pub(super) guard: Option<StylesGuard>,
}

/// The sheet as last read, and the crash guard over it.
#[derive(Debug)]
pub(super) struct Sheet {
    styling: Styling,
    text: UserStyle,
    guard: Option<StylesGuard>,
}

impl Sheet {
    /// The sheet as the file holds it now.
    pub(super) fn read(styling: Styling) -> Sheet {
        let mut sheet = Sheet {
            styling,
            text: UserStyle::default(),
            guard: None,
        };
        sheet.reread();
        sheet
    }

    /// The path of the file, or `None` for a config directory that is not absolute.
    pub(super) fn file(&self) -> Option<FilePath> {
        // Only an absolute path can be watched; the file is then read this once.
        FilePath::new(self.styling.config.join(FILE)).ok()
    }

    /// Read the file again. A file that is not there is an empty sheet.
    pub(super) fn reread(&mut self) {
        let path = self.styling.config.join(FILE);
        self.text = match read_text_capped(&path, SHEET_CAP) {
            Ok(text) => UserStyle(text),
            Err(error) => {
                if !error.is_missing() {
                    log::warn!("style.css is not read: {error}");
                }
                UserStyle::default()
            }
        };
    }

    /// What to draw now.
    pub(super) fn draw(&mut self) -> Drawn {
        let styles = self.styles();
        let (custom, guard) = self.guarded(&styles);
        Drawn {
            styles,
            custom,
            guard,
        }
    }

    /// The button Turn On Again: forget the starts that failed and begin again with the same sheet.
    pub(super) fn turn_on_again(&mut self) {
        let styles = self.styles();
        self.guard = self.guard.take().map(|guard| guard.turn_on_again(&styles));
    }

    fn styles(&self) -> Styles {
        Styles {
            app: self.text.clone(),
            homes: StyleHomes {
                app: Some(self.styling.config.clone()),
                ..StyleHomes::default()
            },
            ..Styles::default()
        }
    }

    /// The crash guard's answer for `styles`: there is none to ask when there is no sheet, and the
    /// first start of a sheet begins a record.
    fn guarded(&mut self, styles: &Styles) -> (bool, Option<StylesGuard>) {
        if styles.is_blank() {
            self.guard = None;
            return (true, None);
        }
        let guard = match self.guard.take() {
            Some(guard) => guard.changed(styles),
            None => StylesGuard::begin(&self.styling.state, PROGRAM, styles),
        };
        self.guard = Some(guard.clone());
        (guard.load(), Some(guard))
    }
}
