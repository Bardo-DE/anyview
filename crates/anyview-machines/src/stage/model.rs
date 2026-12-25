//! The stage region as the viewer's root sees it: one of the four stage machines, or none.

use super::family::StageFamily;
use super::find::FindOut;
use super::media::{MediaIn, MediaOut, MediaParams, MediaStage};
use super::pdf::{PdfIn, PdfOut, PdfParams, PdfStage};
use super::raster::{RasterIn, RasterOut, RasterParams, RasterStage};
use super::table::{TableIn, TableOut, TableParams, TableStage};
use super::text::{TextIn, TextOut, TextParams, TextPlace, TextStage, TextViews, Wrap};
use super::tree::{TreeIn, TreeOut, TreeParams, TreeStage};
use anyview_core::Resume;

/// What shows the open file's content.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Stage {
    /// Nothing yet, or a file with no stage (`StageFamily::PeekOnly`): facts.
    #[default]
    NoStage,
    /// An image.
    Raster(RasterStage),
    /// A PDF.
    Pdf(PdfStage),
    /// Video or audio.
    Media(MediaStage),
    /// Text, code or Markdown.
    Text(TextStage),
    /// A table or a spreadsheet.
    Table(TableStage),
    /// A JSON document.
    Tree(TreeStage),
}

impl Stage {
    /// A new stage for a file of `family`; `views` says which views a text file has.
    #[must_use]
    pub fn for_family(family: StageFamily, views: TextViews) -> Stage {
        match family {
            StageFamily::Raster => Stage::Raster(RasterStage::default()),
            StageFamily::Pdf => Stage::Pdf(PdfStage::default()),
            StageFamily::Media => Stage::Media(MediaStage::default()),
            StageFamily::Text => Stage::Text(TextStage::opened(views)),
            StageFamily::Table => Stage::Table(TableStage::default()),
            StageFamily::Tree => Stage::Tree(TreeStage::default()),
            StageFamily::PeekOnly => Stage::NoStage,
        }
    }

    /// This stage, a text one at the top of its file starting with its lines wrapped as `wrap`
    /// says; any other stage as it is.
    pub(crate) fn wrapped(self, wrap: Wrap) -> Stage {
        if let Stage::Text(TextStage::Reading { place }) = self {
            return Stage::Text(TextStage::Reading {
                place: TextPlace { wrap, ..place },
            });
        }
        self
    }
}

/// An input for whichever stage is showing. An input for another family's stage means a result
/// that arrived after the file changed, and is ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageIn {
    /// For the raster stage.
    Raster(RasterIn),
    /// For the PDF stage.
    Pdf(PdfIn),
    /// For the media stage.
    Media(MediaIn),
    /// For the text stage.
    Text(TextIn),
    /// For the table stage.
    Table(TableIn),
    /// For the tree stage.
    Tree(TreeIn),
    /// The clock, for every stage.
    Elapsed,
}

impl From<base_machine::machine::Elapsed> for StageIn {
    fn from(_: base_machine::machine::Elapsed) -> Self {
        StageIn::Elapsed
    }
}

/// What the showing stage wants done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageOut {
    /// From the raster stage.
    Raster(RasterOut),
    /// From the PDF stage.
    Pdf(PdfOut),
    /// From the media stage.
    Media(MediaOut),
    /// From the text stage.
    Text(TextOut),
    /// From the table stage.
    Table(TableOut),
    /// From the tree stage.
    Tree(TreeOut),
}

impl StageOut {
    /// The place to keep for next time, when this is a stage saying where the person is.
    #[must_use]
    pub fn remembered(&self) -> Option<&Resume> {
        match self {
            StageOut::Raster(RasterOut::Remember(resume))
            | StageOut::Text(TextOut::Remember(resume))
            | StageOut::Pdf(PdfOut::Remember(resume)) => Some(resume),
            StageOut::Raster(RasterOut::ShowFrame(_))
            | StageOut::Text(
                TextOut::ScrollTo(_)
                | TextOut::Show(_)
                | TextOut::Find(_)
                | TextOut::BeginEdit
                | TextOut::EndEdit
                | TextOut::Save
                | TextOut::Wrapped(_),
            )
            | StageOut::Pdf(PdfOut::ScrollTo(_) | PdfOut::Find(_) | PdfOut::Edit(_))
            | StageOut::Media(_)
            | StageOut::Table(
                TableOut::Find(_)
                | TableOut::Copy(_)
                | TableOut::Set { .. }
                | TableOut::AddRow { .. }
                | TableOut::DeleteRows { .. }
                | TableOut::Session(_),
            )
            | StageOut::Tree(
                TreeOut::Find(_)
                | TreeOut::Set { .. }
                | TreeOut::Rename { .. }
                | TreeOut::Add(_)
                | TreeOut::Delete(_)
                | TreeOut::Session(_),
            ) => None,
        }
    }

    /// What the stage asks of its search, when this is that.
    #[must_use]
    pub fn find(&self) -> Option<&FindOut> {
        match self {
            StageOut::Text(TextOut::Find(find))
            | StageOut::Pdf(PdfOut::Find(find))
            | StageOut::Table(TableOut::Find(find))
            | StageOut::Tree(TreeOut::Find(find)) => Some(find),
            StageOut::Raster(_)
            | StageOut::Text(
                TextOut::Remember(_)
                | TextOut::ScrollTo(_)
                | TextOut::Show(_)
                | TextOut::BeginEdit
                | TextOut::EndEdit
                | TextOut::Save
                | TextOut::Wrapped(_),
            )
            | StageOut::Pdf(PdfOut::Remember(_) | PdfOut::ScrollTo(_) | PdfOut::Edit(_))
            | StageOut::Table(
                TableOut::Copy(_)
                | TableOut::Set { .. }
                | TableOut::AddRow { .. }
                | TableOut::DeleteRows { .. }
                | TableOut::Session(_),
            )
            | StageOut::Tree(
                TreeOut::Set { .. }
                | TreeOut::Rename { .. }
                | TreeOut::Add(_)
                | TreeOut::Delete(_)
                | TreeOut::Session(_),
            )
            | StageOut::Media(_) => None,
        }
    }
}

/// What each stage needs from the view and settings. The params of the stages that only describe the
/// open file (`PdfParams`, `TextParams`, `TableParams`, `TreeParams`) are plain data a host fills
/// whole; this struct, which a stage's settings are added to, is `#[non_exhaustive]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct StageParams {
    /// For the raster stage.
    pub raster: RasterParams,
    /// For the PDF stage.
    pub pdf: PdfParams,
    /// For the media stage.
    pub media: MediaParams,
    /// For the text stage.
    pub text: TextParams,
    /// For the table stage.
    pub table: TableParams,
    /// For the tree stage.
    pub tree: TreeParams,
}

impl StageParams {
    /// These parameters with `raster` for the raster stage.
    #[must_use]
    pub fn with_raster(self, raster: RasterParams) -> Self {
        StageParams { raster, ..self }
    }

    /// These parameters with `pdf` for the PDF stage.
    #[must_use]
    pub fn with_pdf(self, pdf: PdfParams) -> Self {
        StageParams { pdf, ..self }
    }

    /// These parameters with `media` for the media stage.
    #[must_use]
    pub fn with_media(self, media: MediaParams) -> Self {
        StageParams { media, ..self }
    }

    /// These parameters with `text` for the text stage.
    #[must_use]
    pub fn with_text(self, text: TextParams) -> Self {
        StageParams { text, ..self }
    }

    /// These parameters with `table` for the table stage.
    #[must_use]
    pub fn with_table(self, table: TableParams) -> Self {
        StageParams { table, ..self }
    }

    /// These parameters with `tree` for the tree stage.
    #[must_use]
    pub fn with_tree(self, tree: TreeParams) -> Self {
        StageParams { tree, ..self }
    }
}
