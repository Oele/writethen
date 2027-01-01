use super::*;

fn picture(kind: PictureKind, data: &[u8]) -> Picture {
    Picture { kind, data: data.into() }
}

#[test]
fn a_bitmap_keeps_its_colors_and_its_partial_transparency_reaches_the_picture_encoder() {
    let expected = vec![255, 0, 0, 128, 0, 0, 255, 255];
    let mut buffer = Cursor::new(Vec::new());
    RgbaImage::from_raw(2, 1, expected.clone()).unwrap().write_to(&mut buffer, ImageFormat::Png).unwrap();
    let png = picture(PictureKind::Png, buffer.get_ref());
    let fonts = usvg::FontdbResolver::default();
    let mut pixels = Pixels { decode_left: Mutex::new(2), paint_left: 2 };
    let rendered = raster(&png, &mut pixels, &fonts).unwrap();
    assert_eq!(rendered.original, (2, 1));
    assert_eq!(rendered.image.as_raw(), &expected);
    let graphic = Graphic::from_rgba(2, 1, &rendered.image, (2, 1)).unwrap();
    assert_eq!(
        writethen_core::pict::draw(graphic.pict()).unwrap().rgba,
        [255, 127, 127, 255, 0, 0, 255, 255]
    );
    assert!(raster(&png, &mut pixels, &fonts).err().unwrap().contains("bitmap pixel limit"));
    assert!(raster(&picture(PictureKind::Png, b"cut off"), &mut Pixels::default(), &fonts).is_err());
}

#[test]
fn a_large_drawing_scales_to_the_canvas_and_each_canvas_counts_against_the_document() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="3200" height="100"><path d="M0 0h3200v100H0z" fill="blue"/></svg>"#;
    let mut pixels = Pixels { decode_left: Mutex::new(0), paint_left: 80_000 };
    let fonts = usvg::FontdbResolver::default();
    let rendered = drawing(svg, &mut pixels, &fonts).unwrap();
    assert_eq!(rendered.original, (3200, 100));
    assert_eq!(rendered.image.dimensions(), (1600, 50));
    assert_eq!(rendered.image.get_pixel(800, 25).0, [0, 0, 255, 255]);
    assert!(drawing(svg, &mut pixels, &fonts).err().unwrap().contains("raster pixel limit"));
}

#[test]
fn lettering_needs_drawable_glyphs_and_an_image_cannot_open_an_external_file() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="25"><text x="3" y="17" font-size="16">Letter</text></svg>"#;
    let empty = usvg::FontdbResolver::default();
    let missing = drawing(svg, &mut Pixels::default(), &empty).unwrap();
    assert!(missing.missing_letters);
    assert!(missing.image.pixels().all(|p| p[3] == 0));
    let mixed = std::str::from_utf8(svg).unwrap().replace("</svg>", "<path d='M1 1h5v5H1z'/></svg>");
    let kept = drawing(mixed.as_bytes(), &mut Pixels::default(), &empty).unwrap();
    assert!(kept.missing_letters);
    assert_eq!(kept.image.get_pixel(3, 3).0, [0, 0, 0, 255]);
    let known = usvg::FontdbResolver::new(|| {
        let mut db = usvg::fontdb::Database::new();
        db.load_font_data(include_bytes!("../../../../font/classic.ttf").to_vec());
        let face = db.faces().next().unwrap().families[0].0.clone();
        db.set_serif_family(face);
        db
    });
    let text = drawing(svg, &mut Pixels::default(), &known).unwrap();
    assert!(text.lettering && !text.missing_letters);
    assert!(text.image.pixels().any(|pixel| pixel[3] > 0));
    let external = br#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="10" height="10"><image width="10" height="10" xlink:href="other.png"/></svg>"#;
    assert!(drawing(external, &mut Pixels::default(), &empty).err().unwrap().contains("external"));
}
