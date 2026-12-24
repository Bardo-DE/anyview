//! SVGs looked into as a program does it, the hostile ones too.

use anyview::{ErrorKind, Fact, Image, Kind, Page, Size, View};
use std::io::Cursor;
use std::time::Duration;

const FIT: Size = Size::new(100, 100);

fn svg(width: u32, height: u32, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         width=\"{width}\" height=\"{height}\">{body}</svg>"
    )
}

fn draw(text: impl Into<Vec<u8>>, fit: Size) -> anyview::Result<Image> {
    let page = View::options()
        .read(Cursor::new(text.into()))?
        .page(0, fit)?;
    let Page::Image(image) = page else {
        panic!("not a picture: {page:?}");
    };
    Ok(image)
}

fn refusal(text: impl Into<Vec<u8>>) -> ErrorKind {
    draw(text, FIT).expect_err("an error").kind()
}

/// A filter of `primitive` over the whole of a drawing.
fn filtered(primitive: &str, region: &str) -> String {
    svg(
        1000,
        1000,
        &format!(
            "<filter id=\"f\" {region}>{primitive}</filter>\
             <rect width=\"1000\" height=\"1000\" filter=\"url(#f)\"/>"
        ),
    )
}

#[test]
fn a_drawing_says_its_size_and_fills_what_it_must_fit_in() {
    let half = svg(
        10,
        20,
        "<rect width=\"5\" height=\"20\" fill=\"red\" fill-opacity=\"0.5\"/>",
    );
    let mut view = View::options().read(Cursor::new(half)).unwrap();
    assert_eq!(view.kind(), Kind::Image);
    assert!(view.facts().contains(&Fact::Dimensions(Size::new(10, 20))));
    let Page::Image(drawn) = view.page(0, FIT).unwrap() else {
        panic!("not a picture");
    };
    assert_eq!(drawn.size(), Size::new(50, 100));
    let [red, green, blue, alpha] = drawn.as_rgba()[..4] else {
        panic!("no pixel");
    };
    assert!(red > 250 && green == 0 && blue == 0 && (126..=129).contains(&alpha));
    assert_eq!(drawn.as_rgba()[49 * 4..50 * 4], [0, 0, 0, 0]);
}

#[test]
fn a_program_that_wants_none_drawn_gets_the_text() {
    let text = svg(10, 10, "");
    let mut view = View::options()
        .svg(false)
        .read(Cursor::new(text.clone()))
        .unwrap();
    assert_eq!(view.kind(), Kind::Text);
    let Page::Text(read) = view.page(0, FIT).unwrap() else {
        panic!("not text");
    };
    assert_eq!(read.as_str(), text);
}

#[test]
fn only_what_the_file_holds_is_drawn() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("red.png");
    let red = image::RgbImage::from_pixel(8, 8, image::Rgb([255, 0, 0]));
    red.save(&path).unwrap();
    let drawn = |href: &str| {
        let body = format!("<image width=\"8\" height=\"8\" xlink:href=\"{href}\"/>");
        draw(svg(8, 8, &body), FIT).unwrap().as_rgba()[3] != 0
    };
    assert!(drawn(RED));
    assert!(!drawn(path.to_str().unwrap()));
    assert!(!drawn(&format!("file://{}", path.display())));
    assert!(!drawn("/dev/zero"));
    // A drawing inside the drawing: a red square.
    assert!(!drawn(
        "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='8' height='8'%3E%3Crect width='8' height='8' fill='red'/%3E%3C/svg%3E"
    ));
}

/// A red PNG of one pixel.
const RED: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==";

#[test]
fn what_is_not_a_drawing_is_damaged() {
    assert_eq!(
        refusal("<svg xmlns=\"http://www.w3.org/2000/svg\"><g>"),
        ErrorKind::Damaged
    );
}

#[test]
fn elements_inside_elements_without_end_are_refused() {
    for depth in [300, 100_000] {
        let text = svg(
            9,
            9,
            &format!("{}{}", "<g>".repeat(depth), "</g>".repeat(depth)),
        );
        assert!(draw(text, FIT).is_err(), "{depth} deep");
    }
    let deep = svg(
        9,
        9,
        &format!("{}{}", "<g>".repeat(100), "</g>".repeat(100)),
    );
    draw(deep, FIT).unwrap();
}

#[test]
fn drawings_used_inside_each_other_without_end_are_refused() {
    // Each uses the one before it ten times over.
    let mut uses = String::from("<g id=\"a0\"><rect width=\"9\" height=\"9\"/></g>");
    // Each is painted with the one before it.
    let mut patterns = String::from("<pattern id=\"p0\" width=\"1\" height=\"1\"/>");
    for n in 1..5000 {
        if n < 30 {
            let before = format!("<use xlink:href=\"#a{}\"/>", n - 1).repeat(10);
            uses += &format!("<g id=\"a{n}\">{before}</g>");
        }
        patterns += &format!(
            "<pattern id=\"p{n}\" width=\"1\" height=\"1\">\
             <rect width=\"9\" height=\"9\" fill=\"url(#p{})\"/>\
             <rect width=\"9\" height=\"9\" fill=\"url(#p{})\"/></pattern>",
            n - 1,
            n - 1
        );
    }
    assert!(draw(svg(9, 9, &uses), FIT).is_err());
    let painted = format!("{patterns}<rect width=\"9\" height=\"9\" fill=\"url(#p4999)\"/>");
    assert!(draw(svg(9, 9, &painted), FIT).is_err());
}

#[test]
fn a_drawing_that_would_take_too_long_is_not_begun() {
    let wide = "x=\"-100000%\" y=\"-100000%\" width=\"200000%\" height=\"200000%\"";
    let full = "<rect width=\"9\" height=\"9\"/>".repeat(300_000);
    for (name, text) in [
        (
            "octaves",
            filtered(
                "<feTurbulence baseFrequency=\"0.05\" numOctaves=\"100000\"/>",
                "",
            ),
        ),
        (
            "morphology",
            filtered("<feMorphology radius=\"20000\"/>", ""),
        ),
        ("a page filled again and again", svg(9, 9, &full)),
    ] {
        let refused = draw(text, FIT).expect_err(name);
        assert_eq!(refused.kind(), ErrorKind::TimedOut, "{name}");
    }
    for (name, text) in [
        (
            "a blur",
            filtered("<feGaussianBlur stdDeviation=\"5\"/>", ""),
        ),
        (
            "a blur far past the page",
            filtered("<feGaussianBlur stdDeviation=\"5\"/>", wide),
        ),
        (
            "a few octaves",
            filtered(
                "<feTurbulence baseFrequency=\"0.05\" numOctaves=\"8\"/>",
                "",
            ),
        ),
    ] {
        draw(text, FIT).unwrap_or_else(|why| panic!("{name}: {why}"));
    }
}

#[test]
fn a_program_with_more_time_gets_more_drawn() {
    let text = filtered("<feMorphology radius=\"500\"/>", "");
    let mut view = View::options()
        .timeout(Duration::from_millis(1))
        .read(Cursor::new(text.clone()));
    // It may be out of time before it is even read.
    if let Ok(view) = &mut view {
        assert_eq!(view.page(0, FIT).unwrap_err().kind(), ErrorKind::TimedOut);
    }
    draw(text, FIT).unwrap();
}

#[test]
fn a_picture_inside_is_measured_before_it_is_decoded() {
    let body = format!("<image width=\"8\" height=\"8\" xlink:href=\"{HUGE}\"/>");
    assert_eq!(refusal(svg(8, 8, &body)), ErrorKind::TooLarge);
}

/// A PNG that says it is 60,000 by 60,000 and holds next to nothing.
const HUGE: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAA6mAAAOpgCAYAAACA0nVCAAAADElEQVR4nGNgoDkAAABjAAF3ZA6jAAAAAElFTkSuQmCC";
