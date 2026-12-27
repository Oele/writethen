use super::*;
use crate::graphic::Graphic;
use crate::rtf_read::Image;

const NAMES: &str = "xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\"
    xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"
    xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"
    xmlns:wpg=\"http://schemas.microsoft.com/office/word/2010/wordprocessingGroup\"
    xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\"
    xmlns:dgm=\"http://schemas.openxmlformats.org/drawingml/2006/diagram\"
    xmlns:o=\"urn:schemas-microsoft-com:office:office\"";
const PNG: &str = "\u{89}PNG and so on";

/// A picture this many points large, with this in its fill and this in its `a:xfrm`.
fn pic(id: &str, size: (i32, i32), fill: &str, form: &str) -> String {
    let (width, height) = (size.0 * 12_700, size.1 * 12_700);
    format!(
        "<w:r><w:drawing><wp:inline {NAMES}><wp:extent cx=\"{width}\" cy=\"{height}\"/>
         <wp:docPr id=\"1\" name=\"P\" descr=\"A  boat\"/><a:graphic><a:graphicData>{}</a:graphicData></a:graphic>
         </wp:inline></w:drawing></w:r>",
        in_group(id, size, fill, form)
    )
}

fn in_group(id: &str, size: (i32, i32), fill: &str, form: &str) -> String {
    let (width, height) = (size.0 * 12_700, size.1 * 12_700);
    format!(
        "<pic:pic><pic:blipFill><a:blip r:embed=\"{id}\"/>{fill}</pic:blipFill>
         <pic:spPr><a:xfrm {form}><a:ext cx=\"{width}\" cy=\"{height}\"/></a:xfrm></pic:spPr></pic:pic>"
    )
}

/// The file with these runs in a paragraph and these files, each named by the number it has here.
fn with(runs: &str, files: &[&[u8]]) -> Vec<u8> {
    let mut relations = String::from("<Relationships>");
    for i in 0..files.len() {
        relations += &format!("<Relationship Id=\"r{i}\" Type=\"x/image\" Target=\"media/{i}\"/>");
    }
    relations += "</Relationships>";
    let mut zip = ZipWriter::default();
    zip.add(
        "word/document.xml",
        format!("<w:document {SPACES}><w:body><w:p>{runs}</w:p></w:body></w:document>").as_bytes(),
    );
    zip.add("word/_rels/document.xml.rels", relations.as_bytes());
    for (i, file) in files.iter().enumerate() {
        zip.add(&format!("word/media/{i}"), file);
    }
    zip.finish()
}

/// Two pixels, a red one and a blue one.
fn two() -> Image {
    Image { width: 2, height: 1, rgba: [[255, 0, 0, 255], [0, 0, 255, 255]].concat() }
}

/// The document of such a file, all of whose images are these two pixels.
fn shown(runs: &str, files: &[&[u8]]) -> Opened {
    let file = with(runs, files);
    let pictures: Vec<_> = images(&file).unwrap().iter().map(|w| w.graphic(&two())).collect();
    read(&file, &pictures, &Even).unwrap()
}

/// The first pixels of the only picture, by the names of their colours, and its frame in the picture.
fn seen(read: &Opened) -> (String, [f64; 4], [f64; 4]) {
    let pictures = read.document.pictures();
    let [graphic] = pictures[..] else { panic!("{} pictures", pictures.len()) };
    let image = crate::pict::draw(graphic.pict()).unwrap();
    let of = |p: &[u8]| if p[0] > p[2] { 'r' } else { 'b' };
    (image.rgba.chunks(4).map(of).collect(), graphic.frame(), graphic.picture())
}

#[test]
fn a_shell_decodes_them() {
    let png = [&[0x89], &PNG.as_bytes()[2..]].concat();
    let runs = pic("r0", (30, 20), "", "") + &pic("r1", (3, 2), "", "") + &pic("r0", (6, 4), "", "");
    let file = with(&runs, &[&png, b"GIF89a"]);
    let wanted = images(&file).unwrap();
    assert_eq!(wanted.iter().map(|w| w.bytes.len()).collect::<Vec<_>>(), [png.len(), 6]);
    let pictures: Vec<_> = wanted.iter().map(|w| w.graphic(&two())).collect();
    let doc = read(&file, &pictures, &Even).unwrap().document;
    let sizes: Vec<_> = doc.pictures().iter().map(|g| g.frame()).collect();
    assert_eq!(sizes, [[-20.0, 0.0, 0.0, 30.0], [-2.0, 0.0, 0.0, 3.0], [-4.0, 0.0, 0.0, 6.0]]);
    // One that is there twice is so once in memory.
    let [a, _, b] = doc.pictures()[..] else { panic!() };
    assert!(Arc::ptr_eq(&a.shared_pict(), &b.shared_pict()));
    // Words stand for one that was not decoded, or is no picture that is known here.
    let read = read(&with(&runs, &[&png, b"\x01\0\0\0 EMF"]), &[None], &Even).unwrap();
    assert_eq!(lines(&read.document.body), "[Picture: A boat][Picture: A boat][Picture: A boat]");
    assert_eq!(read.left_out.pictures, 3);
}

#[test]
fn cut_turned_and_in_groups() {
    let png = [&[0x89], &PNG.as_bytes()[2..]].concat();
    let of = |runs: &str| seen(&shown(runs, &[&png]));
    let whole = [-20.0, 0.0, 0.0, 40.0];
    assert_eq!(of(&pic("r0", (40, 20), "", "")), ("rb".to_owned(), whole, whole));
    assert_eq!(of(&pic("r0", (40, 20), "", "flipH=\"1\"")).0, "br");
    assert_eq!(of(&pic("r0", (40, 20), "", "rot=\"10800000\"")).0, "br");
    // On its side it is as high as it was wide.
    let (pixels, frame, _) = of(&pic("r0", (40, 20), "", "rot=\"5400000\""));
    assert_eq!((pixels.as_str(), frame), ("rb", [-40.0, 0.0, 0.0, 20.0]));
    // Turned a little it stands straight.
    assert_eq!(of(&pic("r0", (40, 20), "", "rot=\"600000\"")).1, whole);
    // A fifth of it is cut off at the left: what shows is as large as the file says.
    let (_, frame, picture) = of(&pic("r0", (40, 20), "<a:srcRect l=\"20000\"/>", ""));
    assert_eq!((frame[3] - frame[1], frame[2] - frame[0]), (40.0, 20.0));
    assert_eq!((picture[3] - picture[1], frame[1] - picture[1]), (50.0, 10.0));
    // In a group it is as large as the group makes it.
    let group = "<wpg:wgp><wpg:grpSpPr><a:xfrm><a:ext cx=\"1270000\" cy=\"1270000\"/>
        <a:chExt cx=\"2540000\" cy=\"5080000\"/></a:xfrm></wpg:grpSpPr>";
    let runs = pic("r0", (100, 100), "", "").replace("<pic:pic>", &format!("{group}<pic:pic>"));
    let runs = runs.replace("</pic:pic>", "</pic:pic></wpg:wgp>");
    assert_eq!(of(&runs).1, [-25.0, 0.0, 0.0, 50.0]);
    // As before 2010.
    let old = |style: &str, more: &str| {
        format!(
            "<w:r><w:pict {NAMES}><v:shape style=\"{style}\" alt=\"x\"><v:imagedata r:id=\"r0\" {more}/></v:shape>
             </w:pict></w:r>"
        )
    };
    assert_eq!(of(&old("position:relative;width:40pt;height:20pt", "")).1, whole);
    assert_eq!(of(&old("width:1in;height:.5in", "cropright=\"32768f\"")).2, [-36.0, 0.0, 0.0, 144.0]);
}

/// JPEG files stay as they are, there and back.
#[test]
fn photographs() {
    let jpeg = crate::pict::tests::a_jpeg();
    let file = with(&pic("r0", (40, 20), "", ""), &[&jpeg]);
    assert!(images(&file).unwrap().is_empty());
    let doc = read(&file, &[], &Even).unwrap().document;
    let graphic = Arc::clone(doc.pictures()[0]);
    assert_eq!(graphic.frame(), [-20.0, 0.0, 0.0, 40.0]);
    assert!(crate::pict::draw(graphic.pict()).is_some());
    let written = to_docx(&doc, &Even);
    let zip = crate::docx::zip::Zip::open(&written).unwrap();
    assert!(zip.part("word/media/image1.jpeg").unwrap().bytes == jpeg);
    let back = read(&written, &[], &Even).unwrap().document;
    assert_eq!(back.pictures()[0].pict(), graphic.pict());
    // On its side the shell has to.
    let turned = with(&pic("r0", (40, 20), "", "rot=\"5400000\""), &[&jpeg]);
    assert_eq!(images(&turned).unwrap().len(), 1);
}

/// Nor does a PNG file change, which can have more pixels than WriteThen shows and let through what is behind it: it goes
/// back as it was. So it does after a crash. One that was turned here is another picture.
#[test]
fn a_decoded_file_goes_back() {
    let png = [&[0x89], &PNG.as_bytes()[2..]].concat();
    let gif = b"GIF89a and so on";
    let runs = pic("r0", (30, 20), "", "") + &pic("r1", (3, 2), "", "") + &pic("r0", (6, 4), "", "");
    let drawn = |_: &Graphic| Some(Arc::from(&b"\x89PNG drawn"[..]));
    let media = |doc: &Document| -> Vec<(String, Vec<u8>)> {
        let written = crate::docx::to_docx_with(doc, &Even, &drawn).bytes;
        let zip = crate::docx::zip::Zip::open(&written).unwrap();
        let names = ["1.png", "2.gif", "1.gif", "2.png", "2.pict", "3.png", "3.pict"];
        let part = |name| Some((String::from(name), zip.part(&format!("word/media/image{name}"))?.bytes));
        names.into_iter().filter_map(part).collect()
    };
    let as_it_was = [("1.png".to_owned(), png.clone()), ("2.gif".to_owned(), gif.to_vec())];
    let (red, blue) = (two(), Image { rgba: [0, 0, 255, 255].repeat(2), ..two() });
    let decoded = |file: &[u8]| -> Vec<_> {
        images(file).unwrap().iter().zip([&red, &blue]).map(|(w, image)| w.graphic(image)).collect()
    };
    let file = with(&runs, &[&png, gif]);
    let doc = read(&file, &decoded(&file), &Even).unwrap().document;
    assert_eq!(media(&doc), as_it_was);
    let file = to_docx(&doc, &Even);
    let back = read(&file, &decoded(&file), &Even).unwrap().document;
    assert_eq!(back.pictures(), doc.pictures());
    assert_eq!(media(&back), as_it_was);

    let session = crate::session::Session::open(doc.clone(), Even);
    let copy = session.to_write(&crate::place::WindowPlace::start(&doc.paper)).copy(&Default::default());
    let mut back = crate::wn::read(&copy).unwrap();
    assert!(crate::of_word::copy::take(&copy, &mut back).is_some());
    let media_of_copy = media(&back);
    assert_eq!(media_of_copy[..2], as_it_was);
    assert_eq!(media_of_copy[2..], [("3.png".to_owned(), png.clone())]);

    let doc = shown(&pic("r0", (30, 20), "", "flipH=\"1\""), &[&png]).document;
    let [(name, file), (beside, _)] = &media(&doc)[..] else { panic!() };
    assert_eq!((name.as_str(), &file[..], beside.as_str()), ("1.png", &b"\x89PNG drawn"[..], "2.pict"));
}

#[test]
fn what_is_no_picture() {
    let of = |inside: &str, files: &[&[u8]]| {
        let runs = format!("<w:r><w:object {NAMES}>{inside}</w:object></w:r>");
        let read = read(&with(&runs, files), &[], &Even).unwrap();
        (lines(&read.document.body), read.left_out.pictures, read.left_out.drawings)
    };
    let is = |text: &str, pictures: usize| (text.to_owned(), pictures, 0);
    let image = "<v:shape><v:imagedata r:id=\"r0\"/></v:shape>";
    let object = |id: &str| format!("{image}<o:OLEObject ProgID=\"{id}\"/>");
    assert_eq!(of(&object("Excel.Sheet.12"), &[b"wmf"]), is("[Object: Excel]", 1));
    assert_eq!(of(&object("Equation.3"), &[b"wmf"]), is("[Formula]", 1));
    assert_eq!(of(image, &[b"wmf"]), is("[Picture]", 1));
    let chart =
        "<c:chart><c:title><a:p><a:r><a:t>Rain </a:t></a:r><a:r><a:t>in May</a:t></a:r></a:p></c:title>
        <c:plotArea><c:title><a:t>mm</a:t></c:title></c:plotArea></c:chart>";
    let chart = format!("<c:chartSpace {NAMES}>{chart}</c:chartSpace>");
    assert_eq!(of("<c:chart r:id=\"r0\"/>", &[chart.as_bytes()]), ("[Chart: Rain in May]".to_owned(), 0, 1));
    let list = "<a:p><a:r><a:t>one</a:t></a:r></a:p><a:p/><a:p><a:r><a:t>t</a:t></a:r><a:r><a:t>wo</a:t></a:r></a:p>";
    let list = format!("<dgm:dataModel {NAMES}>{list}</dgm:dataModel>");
    let drawn = "<dgm:relIds r:dm=\"r0\"/>";
    assert_eq!(of(drawn, &[list.as_bytes()]), is("\none\ntwo", 0));
    // Its text is there, but the drawing would not come back.
    let runs = format!("<w:r><w:object {NAMES}>{drawn}</w:object></w:r>");
    let lost = read(&with(&runs, &[list.as_bytes()]), &[], &Even).unwrap().lost;
    assert!(lost.has(crate::docx_read::Loss::Boxes));
}
