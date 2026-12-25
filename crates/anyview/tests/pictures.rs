//! The pictures that are not the common ones: each drawn, cut short, and claiming to be enormous.

use anyview::{ErrorKind, Fact, Image, Kind, Page, Size, View};
use std::io::Cursor;

const FIT: Size = Size::new(100, 100);

fn open(name: &str, bytes: &[u8]) -> anyview::Result<View> {
    View::options().name(name).read(Cursor::new(bytes.to_vec()))
}

fn draw(name: &str, bytes: &[u8]) -> anyview::Result<Image> {
    let page = open(name, bytes)?.page(0, FIT)?;
    let Page::Image(image) = page else {
        panic!("{name} is not a picture: {page:?}");
    };
    Ok(image)
}

fn refusal(name: &str, bytes: &[u8]) -> ErrorKind {
    draw(name, bytes).expect_err(name).kind()
}

/// An 8 by 8 picture of red beside blue, written as `format`.
fn written(format: image::ImageFormat) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(8, 8, |x, _| {
        image::Rgb(if x < 4 { [255, 0, 0] } else { [0, 0, 255] })
    });
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, format).expect("a picture");
    bytes.into_inner()
}

#[test]
fn tga_and_qoi_are_drawn() {
    for (name, format) in [
        ("a.tga", image::ImageFormat::Tga),
        ("a.qoi", image::ImageFormat::Qoi),
    ] {
        let bytes = written(format);
        let drawn = draw(name, &bytes).expect(name);
        assert_eq!(drawn.size(), Size::new(8, 8), "{name}");
        assert_eq!(drawn.as_rgba()[..4], [255, 0, 0, 255], "{name}");
        assert_eq!(refusal(name, &bytes[..bytes.len() / 2]), ErrorKind::Damaged);
    }
    // 65535 by 65535 of 24 bits.
    let tga = b"\0\0\x02\0\0\0\0\0\0\0\0\0\xFF\xFF\xFF\xFF\x18\0";
    assert_eq!(refusal("a.tga", tga), ErrorKind::TooLarge);
    let side = 10_000_u32.to_be_bytes();
    let qoi = [b"qoif".as_slice(), &side, &side, &[3, 0]].concat();
    assert_eq!(refusal("a.qoi", &qoi), ErrorKind::TooLarge);
}

#[test]
fn a_radiance_picture_is_tone_mapped_so_that_its_brightest_is_white() {
    // Two pixels in RGBE: grey of 1.0, and red of 4.0.
    let bytes = [
        b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 2\n".as_slice(),
        &[128, 128, 128, 129, 128, 0, 0, 131],
    ]
    .concat();
    let drawn = draw("a.hdr", &bytes).unwrap();
    for (got, want) in drawn
        .as_rgba()
        .iter()
        .zip([193, 193, 193, 255, 255, 0, 0, 255])
    {
        assert!(got.abs_diff(want) <= 1, "{:?}", drawn.as_rgba());
    }
    assert_eq!(
        refusal("a.hdr", &bytes[..bytes.len() - 4]),
        ErrorKind::Damaged
    );
    let bomb = include_bytes!("../../../fixtures/anyview-image/bomb-canvas.hdr");
    assert_eq!(refusal("a.hdr", bomb), ErrorKind::TooLarge);
}

#[cfg(feature = "exr")]
#[test]
fn an_openexr_picture_of_linear_light_is_shown_as_srgb() {
    let linear = image::Rgba32FImage::from_pixel(1, 1, image::Rgba([0.7231, 0.0331, 0.0331, 1.0]));
    let mut bytes = Cursor::new(Vec::new());
    linear
        .write_to(&mut bytes, image::ImageFormat::OpenExr)
        .unwrap();
    let bytes = bytes.into_inner();
    let drawn = draw("a.exr", &bytes).unwrap();
    for (got, want) in drawn.as_rgba().iter().zip([221, 51, 51, 255]) {
        assert!(got.abs_diff(want) <= 1, "{:?}", drawn.as_rgba());
    }
    assert_eq!(
        refusal("a.exr", &bytes[..bytes.len() / 2]),
        ErrorKind::Damaged
    );
    let bomb = include_bytes!("../../../fixtures/anyview-image/bomb-canvas.exr");
    assert_eq!(refusal("a.exr", bomb), ErrorKind::TooLarge);
}

/// A Photoshop file of two pixels in RGB, its picture as `compression` says and `data` holds.
fn psd(compression: u16, data: &[u8]) -> Vec<u8> {
    [
        b"8BPS\0\x01\0\0\0\0\0\0\0\x03".as_slice(),
        &1_u32.to_be_bytes(),
        &2_u32.to_be_bytes(),
        // 8 bits, RGB, and three sections of no length.
        b"\0\x08\0\x03\0\0\0\0\0\0\0\0\0\0\0\0",
        &compression.to_be_bytes(),
        data,
    ]
    .concat()
}

#[test]
fn a_photoshop_file_shows_its_flattened_picture() {
    let raw = psd(0, &[10, 20, 30, 40, 50, 60]);
    // The length of each row of each channel, then each row as it is.
    let packed = psd(1, b"\0\x03\0\x03\0\x03\x01\x0A\x14\x01\x1E\x28\x01\x32\x3C");
    for bytes in [&raw, &packed] {
        let drawn = draw("a.psd", bytes).unwrap();
        assert_eq!(drawn.size(), Size::new(2, 1));
        assert_eq!(drawn.as_rgba(), [10, 30, 50, 255, 20, 40, 60, 255]);
        assert_eq!(
            refusal("a.psd", &bytes[..bytes.len() - 2]),
            ErrorKind::Damaged
        );
    }
    assert_eq!(refusal("a.psd", &raw[..20]), ErrorKind::Damaged);
    let bomb = include_bytes!("../../../fixtures/anyview-image/bomb-canvas.psd");
    assert_eq!(refusal("a.psd", bomb), ErrorKind::TooLarge);
}

#[test]
fn an_icon_family_shows_its_icon() {
    let mut png = Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(16, 16, image::Rgba([200; 4]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let png = png.into_inner();
    let entry = u32::try_from(png.len() + 8).unwrap();
    let bytes = [
        b"icns".as_slice(),
        &(entry + 8).to_be_bytes(),
        b"icp4",
        &entry.to_be_bytes(),
        &png,
    ]
    .concat();
    let mut view = open("a.icns", &bytes).unwrap();
    assert_eq!(view.kind(), Kind::Image);
    assert!(view.facts().contains(&Fact::Dimensions(Size::new(16, 16))));
    let Page::Image(drawn) = view.page(0, FIT).unwrap() else {
        panic!("not a picture");
    };
    assert_eq!(drawn.as_rgba()[..4], [200; 4]);
    assert_eq!(
        refusal("a.icns", &bytes[..bytes.len() / 2]),
        ErrorKind::Damaged
    );
    // An entry that says it holds 4 GiB.
    let bomb = include_bytes!("../../../fixtures/anyview-image/bomb-element.icns");
    assert_eq!(refusal("a.icns", bomb), ErrorKind::Damaged);
}

#[cfg(feature = "jxl")]
#[test]
fn a_jpeg_xl_picture_is_drawn() {
    let bytes = include_bytes!("../../../fixtures/anyview-image/photo.jxl");
    let drawn = draw("a.jxl", bytes).unwrap();
    let [red, green, blue, alpha] = drawn.as_rgba()[..4] else {
        panic!("no pixel");
    };
    assert!(red > 250 && green < 5 && blue < 5 && (126..=129).contains(&alpha));
    assert_eq!(
        refusal("a.jxl", &bytes[..bytes.len() / 2]),
        ErrorKind::Damaged
    );
    // A header alone, of 20000 by 20000.
    let bomb = [0xFF, 0x0A, 0xFC, 0x70, 0x02, 0x7E, 0x38, 0x31];
    assert_eq!(refusal("a.jxl", &bomb), ErrorKind::TooLarge);
}
