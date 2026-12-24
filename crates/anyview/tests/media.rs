//! Audio and video looked into as a program does it. The files are made by ffmpeg: a second and a
//! half of silence or of red.

use anyview::{ErrorKind, Fact, Kind, Page, Size, View};
use std::io::Cursor;
use std::time::Duration;

const FIT: Size = Size::new(100, 100);

macro_rules! file {
    ($name:literal) => {
        ($name, include_bytes!(concat!("media/", $name)).to_vec())
    };
}

fn open((name, bytes): (&str, Vec<u8>)) -> anyview::Result<View> {
    View::options().name(name).read(Cursor::new(bytes))
}

/// How long it says it lasts, to a tenth of a second.
fn lasts(view: &View) -> Option<u128> {
    view.facts().iter().find_map(|fact| {
        let Fact::Duration(long) = fact else {
            return None;
        };
        Some((long.as_millis() + 50) / 100)
    })
}

#[test]
fn sound_says_what_it_is_and_shows_its_cover() {
    for (file, has_cover) in [
        (file!("sound.mp3"), true),
        (file!("sound.flac"), true),
        (file!("sound.m4a"), true),
        (file!("sound.opus"), false),
        (file!("sound.wav"), false),
    ] {
        let name = file.0;
        let mut view = open(file).unwrap();
        assert_eq!(view.kind(), Kind::Audio, "{name}");
        // A format that is made of blocks lasts to the end of its last one.
        let lasts = lasts(&view).unwrap();
        assert!((15..=17).contains(&lasts), "{name}: {lasts}");
        for fact in [
            Fact::Title("Menu".to_owned()),
            Fact::Author("Ann".to_owned()),
        ] {
            assert!(view.facts().contains(&fact), "{name}: {:?}", view.facts());
        }
        assert_eq!(view.page_count(), usize::from(has_cover), "{name}");
        if has_cover {
            let Page::Image(cover) = view.page(0, FIT).unwrap() else {
                panic!("{name}: the cover is not a picture");
            };
            assert_eq!(cover.size(), Size::new(6, 4), "{name}");
        }
    }
}

#[test]
fn video_says_how_large_it_is_the_way_up_it_is_shown() {
    for (file, size) in [
        (file!("video.mp4"), Size::new(32, 16)),
        (file!("video.webm"), Size::new(32, 16)),
        (file!("turned.mov"), Size::new(16, 32)),
    ] {
        let name = file.0;
        let view = open(file).unwrap();
        assert_eq!((view.kind(), view.page_count()), (Kind::Video, 0), "{name}");
        assert!(view.facts().contains(&Fact::Dimensions(size)), "{name}");
        assert_eq!(lasts(&view), Some(15), "{name}");
    }
}

#[test]
fn a_file_cut_anywhere_says_so_or_what_it_knows() {
    for (name, bytes) in [
        file!("sound.mp3"),
        file!("sound.flac"),
        file!("sound.m4a"),
        file!("sound.opus"),
        file!("sound.wav"),
        file!("video.webm"),
    ] {
        for length in (12..bytes.len()).step_by(bytes.len() / 150 + 1) {
            // Whatever comes of it, nothing panics.
            if let Ok(mut view) = open((name, bytes[..length].to_vec())) {
                for page in 0..view.page_count() {
                    drop(view.page(page, FIT));
                }
            }
        }
    }
}

#[test]
fn a_long_video_is_not_read_through() {
    // The part about it comes after three megabytes of media, which are more than may be read.
    let (name, bytes) = file!("video.mp4");
    let length = 3 << 20;
    let media = [
        &u32::to_be_bytes(length)[..],
        b"mdat",
        &vec![0; length as usize - 8],
    ]
    .concat();
    let start = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    let long = [&bytes[..start], &media, &bytes[start..]].concat();
    let view = View::options()
        .name(name)
        .max_bytes(64 << 10)
        .timeout(Duration::from_secs(9))
        .read(Cursor::new(long));
    assert_eq!(view.unwrap().kind(), Kind::Video);
}

#[test]
fn a_container_with_no_media_is_not_media() {
    let picture = [&16_u32.to_be_bytes()[..], b"ftypheic\0\0\0\0"].concat();
    let why = open(("x.heic", picture)).unwrap_err();
    assert_eq!(why.kind(), ErrorKind::Unsupported);
    // A box that is shorter than its own head leads nowhere.
    let stuck = [
        &16_u32.to_be_bytes()[..],
        b"ftypisom\0\0\0\0",
        &[0, 0, 0, 4],
        b"free",
    ]
    .concat();
    let why = open(("x.mp4", stuck)).unwrap_err();
    assert_eq!(why.kind(), ErrorKind::Damaged);
}
