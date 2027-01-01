use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use docmeleon::wordperfect::{File, Parts, Version};
use tempfile::tempdir;
use writethen_core::{layout::ScreenMetrics, session::Session, wn, wn_write};

fn run(source: &Path, target: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wp5-to-writethen")).arg(source).arg(target).output().unwrap()
}

fn wordperfect(body: &[u8], version: Version) -> Vec<u8> {
    let parts = Parts { text: body.into(), ..Parts::default() };
    File::from_parts(&parts, version).unwrap().to_bytes()
}

#[test]
fn both_versions_open_in_writethen_with_bold_and_paragraphs_and_can_be_edited() {
    for version in [Version::V50, Version::V51] {
        let folder = tempdir().unwrap();
        let source = folder.path().join("LETTER");
        let target = folder.path().join("Letter.wn");
        // Bold on and off around the word in the middle; a hard return before the next paragraph.
        let bytes = wordperfect(b"One \xc3\x0c\xc3bold\xc4\x0c\xc4 word.\nNext line.", version);
        fs::write(&source, &bytes).unwrap();
        let output = run(&source, &target);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let document = wn::read(&fs::read(&target).unwrap()).unwrap();
        let paragraphs = &document.body.paragraphs;
        assert_eq!(paragraphs.len(), 2);
        assert_eq!(paragraphs[0].text(), "One bold word.");
        assert_eq!(paragraphs[1].text(), "Next line.");
        assert!(!paragraphs[0].format_after(0).bold);
        assert!(paragraphs[0].format_after(4).bold);
        assert!(!paragraphs[0].format_after(8).bold);
        let mut editor = Session::open(document, ScreenMetrics::default());
        editor.type_text("Revised: ");
        let saved = wn_write::write(&editor.document(), editor.metrics());
        assert_eq!(wn::read(&saved).unwrap().body.paragraphs[0].text(), "Revised: One bold word.");
        assert_eq!(fs::read(source).unwrap(), bytes);
    }
}

#[test]
fn existing_files_including_the_source_are_never_replaced_and_failed_import_creates_no_copy() {
    let folder = tempdir().unwrap();
    let source = folder.path().join("Input");
    let existing = folder.path().join("Existing.wn");
    let target = folder.path().join("New.wn");
    let bytes = wordperfect(b"Letter", Version::V51);
    fs::write(&source, &bytes).unwrap();
    fs::write(&existing, b"already here").unwrap();
    assert!(!run(&source, &source).status.success());
    assert!(!run(&source, &existing).status.success());
    assert_eq!(fs::read(&source).unwrap(), bytes);
    assert_eq!(fs::read(&existing).unwrap(), b"already here");
    let rejected = run(&existing, &target);
    assert!(!rejected.status.success());
    assert!(
        String::from_utf8_lossy(&rejected.stderr)
            .contains("reading WordPerfect 5: not a file of this format")
    );
    assert!(!target.exists());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
}

#[test]
fn the_reader_and_writer_report_their_own_losses() {
    let folder = tempdir().unwrap();
    let source = folder.path().join("Input");
    let target = folder.path().join("Copy.wn");
    // Small capitals have no equivalent in WriteNow; the stray byte is damage in the input.
    let bytes = wordperfect(b"\xc3\x0f\xc3Caps\xc4\x0f\xc4\xff", Version::V51);
    fs::write(&source, &bytes).unwrap();
    let output = run(&source, &target);
    let report = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{report}");
    assert!(report.contains("Reading WordPerfect 5: Damage dropped"), "{report}");
    assert!(report.contains("Writing WriteNow 4: CharacterFormat dropped"), "{report}");
    assert_eq!(wn::read(&fs::read(target).unwrap()).unwrap().body.paragraphs[0].text(), "Caps");
    assert_eq!(fs::read(source).unwrap(), bytes);
}

#[test]
fn a_lost_picture_alone_is_refused_but_a_blank_letter_or_one_with_other_content_opens() {
    use docmeleon::text::{
        Block, Document, Inline, InlineKind, Paragraph, Picture, PictureId, PictureKind, PlacedPicture,
        Section,
    };

    let folder = tempdir().unwrap();
    let source = folder.path().join("Input");
    let target = folder.path().join("Copy.wn");
    // The WPG signature is present but its drawing is cut off.
    let wpg = b"\xffWPC\x10\0\0\0\x01\x16\x01\0\0\0\0\0\x0f";
    let picture = Picture { kind: PictureKind::Wpg, data: wpg[..].into() };
    let image = Inline::new(InlineKind::Picture(PlacedPicture::new(PictureId(0))));
    let blank = Paragraph::default();
    let image_only = Paragraph { inlines: vec![image.clone()], ..Paragraph::default() };
    let image_and_words = Paragraph { inlines: vec![image, Inline::text("Caption")], ..Paragraph::default() };
    for (p, header, expected) in [
        (blank, false, Some("")),
        (image_only.clone(), false, None),
        (image_and_words, false, Some("Caption")),
        (image_only, true, Some("")),
    ] {
        let mut section = Section { blocks: vec![Block::Paragraph(p)], ..Section::default() };
        if header {
            section.headers.other = Some(vec![Block::Paragraph(Paragraph {
                inlines: vec![Inline::text("Letterhead")],
                ..Paragraph::default()
            })]);
        }
        let source_doc =
            Document { pictures: vec![picture.clone()], sections: vec![section], ..Document::default() };
        let (bytes, _) = docmeleon::wordperfect::save(&source_doc, &docmeleon::Limits::default()).unwrap();
        fs::write(&source, &bytes).unwrap();
        let result = run(&source, &target);
        let report = String::from_utf8_lossy(&result.stderr);
        if let Some(text) = expected {
            assert!(result.status.success(), "{report}");
            let opened = wn::read(&fs::read(&target).unwrap()).unwrap();
            assert_eq!(
                opened.body.text().trim_matches([
                    writethen_core::document::special::HEADER,
                    writethen_core::document::special::GRAPHIC
                ]),
                text
            );
            if header {
                assert!(opened.headers.iter().any(|story| story.text().contains("Letterhead")));
            }
            fs::remove_file(&target).unwrap();
        } else {
            assert!(!result.status.success(), "{report}");
            assert!(
                report.contains("Writing WriteNow 4: Picture dropped")
                    || report.contains("Reading WordPerfect graphics: Damage dropped"),
                "{report}"
            );
            assert!(report.contains("copy would be empty"), "{report}");
            assert!(!target.exists());
        }
        assert_eq!(fs::read(&source).unwrap(), bytes);
    }
}

#[test]
fn a_document_with_only_a_drawing_opens_with_its_frame_and_printable_ink() {
    use docmeleon::core::Length;
    use docmeleon::text::{
        Block, Document, Inline, InlineKind, Paragraph, Picture, PictureId, PictureKind, PlacedPicture,
        Section,
    };
    use writethen_core::pict;

    let folder = tempdir().unwrap();
    let source = folder.path().join("Drawing.wp");
    let target = folder.path().join("Drawing.wn");
    // A black diagonal in a WordPerfect Graphics 1 frame, 100 by 100.
    let wpg = b"\xffWPC\x10\0\0\0\x01\x16\x01\0\0\0\0\0\x0f\x06\x01\0\x64\0\x64\0\x05\x08\0\0\0\0\x64\0\x64\0\x10\0";
    let mut placed = PlacedPicture::new(PictureId(0));
    placed.width = Some(Length::points(54));
    placed.height = Some(Length::points(27));
    let paragraph =
        Paragraph { inlines: vec![Inline::new(InlineKind::Picture(placed))], ..Default::default() };
    let original = Document {
        pictures: vec![Picture { kind: PictureKind::Wpg, data: wpg[..].into() }],
        sections: vec![Section { blocks: vec![Block::Paragraph(paragraph)], ..Default::default() }],
        ..Default::default()
    };
    let (bytes, _) = docmeleon::wordperfect::save(&original, &docmeleon::Limits::default()).unwrap();
    fs::write(&source, &bytes).unwrap();
    let result = run(&source, &target);
    let report = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "{report}");
    assert!(report.contains("vector drawing rasterized"), "{report}");
    assert!(!report.contains("Picture dropped"), "{report}");
    let opened = wn::read(&fs::read(&target).unwrap()).unwrap();
    let graphic = opened.body.paragraphs[0].graphic_at(0).expect("drawing in the first paragraph");
    assert_eq!((graphic.width(), graphic.ascent() + graphic.descent()), (54.0, 27.0));
    let raster = pict::draw(graphic.pict()).unwrap();
    assert!(raster.rgba.as_chunks::<4>().0.iter().any(|p| p[0] < 250 && p[3] == 255));
    assert!(raster.rgba.as_chunks::<4>().0.contains(&[255; 4]));
    assert_eq!(fs::read(&source).unwrap(), bytes);
}
