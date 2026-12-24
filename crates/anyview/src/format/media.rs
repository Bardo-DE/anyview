//! Audio and video. Neither is played or decoded: what the file says about itself is given, and the
//! cover that some carry.

use super::{Format, Unopened};
use crate::meter::Meter;
use crate::{Error, ErrorKind, Fact, Kind, Page, Result, Size};
use lofty::config::ParseOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::Accessor;
use matroska_demuxer::MatroskaFile;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::time::Duration;

/// The most characters of a title or a name that are given.
const LONG: usize = 200;

/// What holds the sound and the pictures.
#[derive(Debug, Clone, Copy)]
enum Container {
    /// MP4, and QuickTime before it.
    Mp4,
    /// Matroska and `WebM`.
    Matroska,
    /// Any that holds only sound.
    Sound,
}

struct Media {
    container: Container,
    kind: Kind,
    has_cover: bool,
}

/// What a file says about itself.
#[derive(Default)]
struct About {
    title: Option<String>,
    author: Option<String>,
    duration: Option<Duration>,
    /// How large its pictures are, when it has any.
    video: Option<Size>,
    cover: Option<Vec<u8>>,
}

pub(super) fn open(
    file: &Unopened<'_>,
    meter: &mut Meter,
    facts: &mut Vec<Fact>,
) -> Result<Option<Box<dyn Format>>> {
    let Some(container) = container(file) else {
        return Ok(None);
    };
    let Some(about) = about(container, meter)? else {
        return Ok(None);
    };
    let kind = match about.video {
        Some(_) => Kind::Video,
        None => Kind::Audio,
    };
    facts.extend(about.video.map(Fact::Dimensions));
    facts.extend(
        about
            .duration
            .filter(|long| !long.is_zero())
            .map(Fact::Duration),
    );
    facts.extend(about.title.and_then(line).map(Fact::Title));
    facts.extend(about.author.and_then(line).map(Fact::Author));
    Ok(Some(Box::new(Media {
        container,
        kind,
        has_cover: about.cover.is_some(),
    })))
}

impl Format for Media {
    fn kind(&self) -> Kind {
        self.kind
    }

    fn page_count(&self) -> usize {
        self.has_cover.into()
    }

    fn page(&self, meter: &mut Meter, _: usize, fit: Size) -> Result<Page> {
        let cover = about(self.container, meter)?
            .and_then(|about| about.cover)
            .ok_or(Error::from(ErrorKind::Damaged))?;
        super::image::draw(cover, meter, fit).map(Page::Image)
    }
}

/// What holds the media that `file` is, if it may be one.
fn container(file: &Unopened<'_>) -> Option<Container> {
    const SOUND: [&[u8]; 9] = [
        b"ID3", b"fLaC", b"OggS", b"MAC ", b"MPCK", b"MP+", b"wvpk", b"DSD ", b"FRM8",
    ];
    let head = file.head;
    let at =
        |place: usize, mark: &[u8]| head.get(place..).is_some_and(|rest| rest.starts_with(mark));
    let is_mp4 = [&b"ftyp"[..], b"moov", b"wide"]
        .iter()
        .any(|mark| at(4, mark));
    if is_mp4 {
        return Some(Container::Mp4);
    }
    if at(0, b"\x1A\x45\xDF\xA3") {
        return Some(Container::Matroska);
    }
    // Eleven bits are no mark to go by without the name.
    let is_frames = matches!(head, [0xFF, next, ..] if next & 0xE0 == 0xE0)
        && file.is_named(&["mp3", "mp2", "mpga", "aac"]);
    let is_sound = SOUND.iter().any(|mark| at(0, mark))
        || (at(0, b"RIFF") && at(8, b"WAVE"))
        || (at(0, b"FORM") && at(8, b"AIF"))
        || is_frames;
    is_sound.then_some(Container::Sound)
}

/// Reads what the file says about itself, or nothing when it holds something else.
fn about(container: Container, meter: &mut Meter) -> Result<Option<About>> {
    match container {
        Container::Mp4 => mp4(meter),
        Container::Matroska => matroska(meter).map(Some),
        Container::Sound => sound(meter),
    }
}

fn sound(meter: &mut Meter) -> Result<Option<About>> {
    let probe = Probe::new(BufReader::new(meter))
        .options(ParseOptions::new())
        .guess_file_type()
        .map_err(|why| Error::new(ErrorKind::Io, why))?;
    if probe.file_type().is_none() {
        return Ok(None);
    }
    let file = probe
        .read()
        .map_err(|why| Error::new(ErrorKind::Damaged, why))?;
    let tags = || file.primary_tag().into_iter().chain(file.tags());
    Ok(Some(About {
        title: tags().find_map(|tag| tag.title().map(Into::into)),
        author: tags().find_map(|tag| tag.artist().map(Into::into)),
        duration: Some(file.properties().duration()),
        video: None,
        cover: tags()
            .find_map(|tag| tag.pictures().first())
            .map(|picture| picture.data().to_vec()),
    }))
}

fn matroska(meter: &mut Meter) -> Result<About> {
    let file = MatroskaFile::open(BufReader::new(meter))
        .map_err(|why| Error::new(ErrorKind::Damaged, why))?;
    let info = file.info();
    #[expect(
        clippy::cast_precision_loss,
        reason = "a part of a second is not shown"
    )]
    let nanoseconds = |long: f64| long * info.timestamp_scale().get() as f64;
    let side = |length: u64| u32::try_from(length).unwrap_or(u32::MAX);
    Ok(About {
        title: info.title().map(str::to_owned),
        author: None,
        duration: info
            .duration()
            .and_then(|long| Duration::try_from_secs_f64(nanoseconds(long) / 1e9).ok()),
        video: file.tracks().iter().find_map(|track| {
            let video = track.video()?;
            Some(Size::new(
                side(video.pixel_width().get()),
                side(video.pixel_height().get()),
            ))
        }),
        cover: None,
    })
}

fn mp4(meter: &mut Meter) -> Result<Option<About>> {
    let Some(movie) = movie(meter)? else {
        return Ok(None);
    };
    let movie =
        mp4parse::read_mp4(&mut &movie[..]).map_err(|why| Error::new(ErrorKind::Damaged, why))?;
    let duration = movie
        .tracks
        .iter()
        .filter_map(|track| {
            let (long, scale) = (track.duration.as_ref()?.0, track.timescale.as_ref()?.0);
            #[expect(
                clippy::cast_precision_loss,
                reason = "a part of a second is not shown"
            )]
            let seconds = long as f64 / scale as f64;
            Duration::try_from_secs_f64(seconds).ok()
        })
        .max();
    let video = movie
        .tracks
        .iter()
        .filter(|track| track.track_type == mp4parse::TrackType::Video)
        .find_map(|track| {
            let shown = track.tkhd.as_ref()?;
            // Half of each number is for a part of a pixel.
            let (width, height) = (shown.width >> 16, shown.height >> 16);
            let is_on_its_side = shown.matrix.a == 0 && shown.matrix.d == 0;
            Some(if is_on_its_side {
                Size::new(height, width)
            } else {
                Size::new(width, height)
            })
        });
    // What a file says beside the media may be damaged, and the media is there all the same.
    let tags = movie.userdata.and_then(|data| data.ok()?.meta);
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    Ok(Some(About {
        title: tags
            .as_ref()
            .and_then(|tags| Some(text(tags.title.as_ref()?))),
        author: tags
            .as_ref()
            .and_then(|tags| Some(text(tags.artist.as_ref()?))),
        duration,
        video,
        cover: tags
            .as_ref()
            .and_then(|tags| Some(tags.cover_art.as_ref()?.iter().next()?.to_vec())),
    }))
}

/// The box that is about the whole of an MP4, found past the media, which may be long and come
/// first. A picture in the same container has none.
fn movie(meter: &mut Meter) -> Result<Option<Vec<u8>>> {
    let failed = |why| Error::new(ErrorKind::Damaged, why);
    let length = meter.length()?;
    let mut at = 0_u64;
    while at < length {
        meter.seek(SeekFrom::Start(at)).map_err(failed)?;
        let mut head = [0; 8];
        meter.read_exact(&mut head).map_err(failed)?;
        let [a, b, c, d, name @ ..] = head;
        let long = match u32::from_be_bytes([a, b, c, d]) {
            // To the end of the file.
            0 => length - at,
            1 => {
                let mut long = [0; 8];
                meter.read_exact(&mut long).map_err(failed)?;
                u64::from_be_bytes(long)
            }
            long => long.into(),
        };
        if long < 8 {
            return Err(ErrorKind::Damaged.into());
        }
        if &name == b"moov" {
            meter.seek(SeekFrom::Start(at)).map_err(failed)?;
            return meter.head(long).map(Some);
        }
        at = at.saturating_add(long);
    }
    Ok(None)
}

/// `text` on one line, or nothing when it is empty.
fn line(text: String) -> Option<String> {
    let line: String = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(LONG)
        .collect();
    (!line.is_empty()).then_some(line)
}
