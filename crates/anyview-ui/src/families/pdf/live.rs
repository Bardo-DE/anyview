//! What the window knows of an open PDF that is not the stage machine's: the tiles on the GPU, the
//! batches asked for and not yet answered, the hits of the search, the thumbnails and the links of
//! the pages seen. The stage machine holds where the reader is and which hit is current; this holds
//! the things those point at. Every change is a method here, so the whole of it is tested without a
//! window, and the window only reads it and hands it what a worker answered.

use super::cache::{BUDGET, Slot, TileCache};
use super::work::{Finish, FlightId, PdfAnswer};
use crate::io::Stop;
use crate::{
    Destination, FindOut, HitCount, HitIndex, PageView, PdfIn, PdfOut, PdfStage, Stage, StageIn,
    TypedText,
};
use anyview_core::{FindOptions, PageIndex, PageRect};
use anyview_machines::{OutlineFold, OutlineIn, OutlineShape};
use anyview_pdf::{Hits, PdfLink, Schedule, TileBatch, TileCoord, TileKey};
use base_machine::machine::Machine;
use base_machine::time::stamp::Stamp;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use ui_blitz::TextureHandle;

/// The most tiles one job draws: a short job puts its tiles on screen sooner and is cut short at
/// less cost.
const TILES_PER_JOB: usize = 6;

/// A batch asked for and not yet answered.
#[derive(Debug)]
struct Flight {
    keys: Vec<TileKey>,
    stop: Stop,
}

/// A batch the window is to hand to a worker.
#[derive(Debug, Clone)]
pub(super) struct Asked {
    pub flight: FlightId,
    pub batch: TileBatch,
    pub stop: Stop,
}

/// What the machine's outputs ask the view to do the next time it can.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Wants {
    /// Search for this text, matched as these options say.
    pub search: Option<(TypedText, FindOptions)>,
    /// Show this hit.
    pub show: Option<HitIndex>,
    /// Scroll here.
    pub scroll: Option<Destination>,
}

/// The state of the document's search.
#[derive(Debug, Default)]
struct Search {
    asked: Option<(TypedText, FindOptions)>,
    stop: Option<Stop>,
    hits: Hits,
}

/// The window's side of an open PDF.
#[derive(Debug, Default)]
pub(super) struct PdfLive {
    tiles: TileCache,
    flights: HashMap<FlightId, Flight>,
    flown: u64,
    failed: HashSet<TileKey>,
    search: Search,
    pub wants: Wants,
    thumbs: HashMap<PageIndex, TextureHandle>,
    thumbs_asked: HashSet<PageIndex>,
    links: HashMap<PageIndex, Arc<Vec<PdfLink>>>,
    links_asked: HashSet<PageIndex>,
    words: HashMap<PageIndex, Arc<[PageRect]>>,
    words_asked: HashSet<PageIndex>,
    fold: Option<OutlineFold>,
}

/// How many pages' thumbnails, links or words are kept around the reader once there are more than
/// twice as many: the farthest are let go and asked for again if the reader returns.
pub(super) const KEPT_PAGES: usize = 128;

/// Lets go of the entries of `held` farthest from `reader`, down to [`KEPT_PAGES`], once there are
/// twice that many; each page let go is forgotten in `asked` too, so it is read again when wanted.
pub(super) fn keep_nearest<T>(
    held: &mut HashMap<PageIndex, T>,
    asked: &mut HashSet<PageIndex>,
    reader: PageIndex,
) {
    if held.len() <= KEPT_PAGES * 2 {
        return;
    }
    let mut pages: Vec<PageIndex> = held.keys().copied().collect();
    pages.sort_by_key(|page| page.0.abs_diff(reader.0));
    for page in pages.split_off(KEPT_PAGES) {
        held.remove(&page);
        asked.remove(&page);
    }
}

impl PdfLive {
    pub(super) fn tiles(&self) -> &TileCache {
        &self.tiles
    }

    pub(super) fn hits(&self) -> &Hits {
        &self.search.hits
    }

    pub(super) fn thumb(&self, page: PageIndex) -> Option<&TextureHandle> {
        self.thumbs.get(&page)
    }

    /// The outline's folds once the person has touched them; until then the document's own.
    pub(super) fn fold(&self) -> Option<&OutlineFold> {
        self.fold.as_ref()
    }

    /// Steps the outline's fold machine with `input`, starting from `opening` the first time.
    /// The machine keeps no timer, so no clock is read.
    pub(super) fn fold_step(
        &mut self,
        opening: &OutlineFold,
        shape: &OutlineShape,
        input: OutlineIn,
    ) {
        let before = self.fold.take().unwrap_or_else(|| opening.clone());
        let (after, _) = before.step(input, Stamp(0), shape, &());
        self.fold = Some(after);
    }

    pub(super) fn links(&self, page: PageIndex) -> Option<&Arc<Vec<PdfLink>>> {
        self.links.get(&page)
    }

    /// The boxes of the words of `page`, once they have been read.
    pub(super) fn words(&self, page: PageIndex) -> Option<Arc<[PageRect]>> {
        self.words.get(&page).cloned()
    }

    /// Whether the words of `page` have been asked for; asking is noted by this call.
    pub(super) fn words_wanted(&mut self, page: PageIndex) -> bool {
        !self.words.contains_key(&page) && self.words_asked.insert(page)
    }

    /// Settles the tiles for the room: ends the batches nothing wants any more, lets go of tiles
    /// over budget, and answers the batches still to ask for, the nearest first.
    pub(super) fn plan(&mut self, schedule: &Schedule, reader: PageIndex) -> Vec<Asked> {
        self.flights.retain(|_, flight| {
            let wanted = flight.keys.iter().any(|key| schedule.wants(key));
            if !wanted {
                flight.stop.request();
            }
            wanted
        });
        self.tiles
            .trim(BUDGET, schedule.zoom(), reader, &|key| schedule.wants(key));
        keep_nearest(&mut self.thumbs, &mut self.thumbs_asked, reader);
        keep_nearest(&mut self.links, &mut self.links_asked, reader);
        keep_nearest(&mut self.words, &mut self.words_asked, reader);
        let flying: HashSet<TileKey> = self
            .flights
            .values()
            .flat_map(|flight| flight.keys.iter().copied())
            .collect();
        let lacking = schedule.missing(|key| {
            self.tiles.contains(key) || flying.contains(key) || self.failed.contains(key)
        });
        let mut asked = Vec::new();
        for batch in lacking.batches() {
            for tiles in batch.tiles.chunks(TILES_PER_JOB) {
                asked.push(self.fly(&batch, tiles));
            }
        }
        asked
    }

    fn fly(&mut self, batch: &TileBatch, tiles: &[TileCoord]) -> Asked {
        self.flown += 1;
        let flight = FlightId(self.flown);
        let batch = TileBatch {
            tiles: tiles.to_vec(),
            ..batch.clone()
        };
        let keys = tiles
            .iter()
            .map(|at| TileKey {
                page: batch.page,
                zoom: batch.zoom,
                x: at.x,
                y: at.y,
            })
            .collect();
        let stop = Stop::new();
        self.flights.insert(
            flight,
            Flight {
                keys,
                stop: stop.clone(),
            },
        );
        Asked {
            flight,
            batch,
            stop,
        }
    }

    /// Notes that a search for `query` as `options` say is being asked for, ending the one before
    /// it.
    pub(super) fn searching(&mut self, query: TypedText, options: FindOptions) -> Stop {
        if let Some(before) = self.search.stop.take() {
            before.request();
        }
        let stop = Stop::new();
        self.search = Search {
            asked: Some((query, options)),
            stop: Some(stop.clone()),
            hits: Hits::default(),
        };
        stop
    }

    /// Whether a thumbnail of `page` has been asked for; asking is noted by this call.
    pub(super) fn thumb_wanted(&mut self, page: PageIndex) -> bool {
        !self.thumbs.contains_key(&page) && self.thumbs_asked.insert(page)
    }

    /// Whether the links of `page` have been asked for; asking is noted by this call.
    pub(super) fn links_wanted(&mut self, page: PageIndex) -> bool {
        !self.links.contains_key(&page) && self.links_asked.insert(page)
    }

    /// What a worker answered. The machine input it calls for, if any: the search's answer is
    /// one, with the hit nearest the reader's page in `stage`.
    pub(super) fn received(&mut self, answer: PdfAnswer, stage: &Stage) -> Option<StageIn> {
        match answer {
            PdfAnswer::Tiles {
                flight,
                ready,
                unfinished: _,
                failed,
            } => {
                self.flights.remove(&flight);
                for tile in ready {
                    self.tiles.insert(
                        tile.key,
                        Slot {
                            texture: tile.texture,
                            size: tile.size,
                        },
                    );
                }
                self.failed.extend(failed);
                None
            }
            PdfAnswer::Searched {
                query,
                options,
                hits,
                end,
            } => self.searched((query, options), hits, end, stage),
            PdfAnswer::Thumb { page, texture } => {
                match texture {
                    Some(texture) => {
                        self.thumbs.insert(page, texture);
                    }
                    None => {
                        self.thumbs_asked.remove(&page);
                    }
                }
                None
            }
            PdfAnswer::Links { page, links } => {
                self.links.insert(page, Arc::new(links));
                None
            }
            PdfAnswer::Words { page, words } => {
                self.words.insert(page, Arc::from(words));
                None
            }
        }
    }

    fn searched(
        &mut self,
        asked: (TypedText, FindOptions),
        hits: Hits,
        end: Finish,
        stage: &Stage,
    ) -> Option<StageIn> {
        if end == Finish::Cut || self.search.asked.as_ref() != Some(&asked) {
            return None;
        }
        let (query, _) = asked;
        let count = HitCount(u32::try_from(hits.len()).unwrap_or(u32::MAX));
        let nearest = HitIndex(hits.nearest(reader_page(stage)));
        self.search.hits = hits;
        Some(StageIn::Pdf(PdfIn::Results {
            query,
            count,
            nearest,
        }))
    }

    /// What an output of the stage machine asks of the view; a search is as `options` say.
    pub(super) fn carry(&mut self, out: PdfOut, options: FindOptions) {
        match out {
            PdfOut::ScrollTo(place) => self.wants.scroll = Some(place),
            PdfOut::Find(FindOut::Search(query)) => self.wants.search = Some((query, options)),
            PdfOut::Find(FindOut::ShowHit(hit)) => self.wants.show = Some(hit),
            PdfOut::Find(FindOut::Clear) => {
                if let Some(stop) = self.search.stop.take() {
                    stop.request();
                }
                self.search = Search::default();
                self.wants.search = None;
                self.wants.show = None;
            }
            PdfOut::Remember(_) | PdfOut::Edit(_) => {}
        }
    }
}

/// Where the reader is, in whichever state the PDF stage is; `None` for any other stage.
pub(super) fn page_view(stage: &Stage) -> Option<PageView> {
    match stage {
        Stage::Pdf(
            PdfStage::Reading { view }
            | PdfStage::Finding { view, .. }
            | PdfStage::Jumping { view, .. },
        ) => Some(*view),
        Stage::NoStage
        | Stage::Raster(_)
        | Stage::Media(_)
        | Stage::Text(_)
        | Stage::Table(_)
        | Stage::Tree(_) => None,
    }
}

/// The page the reader is on.
pub(super) fn reader_page(stage: &Stage) -> PageIndex {
    page_view(stage).map_or(PageIndex(0), |view| view.page)
}
