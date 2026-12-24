//! wnpict FILE...: what WriteThen makes of QuickDraw pictures, with or without the 512 bytes a PICT file
//! starts with: their layers, and each text with its place, width and look, measured with the lab's fonts
//! ($WRITETHEN_LAB/metrics.txt). With WNPICT_OUT=FOLDER each is drawn there as NAME.ppm, a text as a grey bar.

use writethen_core::layout::ScreenMetrics;
use writethen_core::pict::{self, Layer};

fn main() {
    let lab = std::env::var("WRITETHEN_LAB").expect("WRITETHEN_LAB");
    let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).expect("metrics.txt in it");
    let metrics = ScreenMetrics::parse(&metrics);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).expect("a readable file");
        // A MacBinary file has 128 bytes before that.
        let start =
            [0, 512, 640].into_iter().find(|&at| data.get(at..).is_some_and(|d| pict::size(d).is_some()));
        let Some(start) = start else {
            println!("== {path}: no picture");
            continue;
        };
        let began = std::time::Instant::now();
        let Some(picture) = pict::layers(&data[start..], &metrics) else {
            println!("== {path}: too large");
            continue;
        };
        let (width, height) = (picture.width, picture.height);
        println!(
            "== {path}: {width} by {height}, {} layers in {} ms",
            picture.layers.len(),
            began.elapsed().as_millis()
        );
        let mut pixels = vec![255; 3 * width * height];
        for layer in &picture.layers {
            match layer {
                Layer::Paint { place, image } | Layer::Invert { place, image } => {
                    let inverts = matches!(layer, Layer::Invert { .. });
                    let kind = if inverts { "invert" } else { "paint" };
                    println!("   {kind} {place:?} of {} by {} pixels", image.width, image.height);
                    let [left, top, across, down] = *place;
                    for (x, y) in (0..down).flat_map(|y| (0..across).map(move |x| (x, y))) {
                        let from = (y * image.height / down) * image.width + x * image.width / across;
                        let p = &image.rgba[4 * from..4 * from + 4];
                        let at = 3 * ((top + y) * width + left + x);
                        for (to, from) in pixels[at..at + 3].iter_mut().zip(p).filter(|_| p[3] != 0) {
                            *to = if inverts { 255 - *to } else { *from };
                        }
                    }
                }
                Layer::Text(t) => {
                    let (f, text) = (&t.format, t.pieces.iter().map(|p| p.1.as_str()).collect::<Vec<_>>());
                    println!(
                        "   text {},{} width {:.1} scale {:.2?} {} {} style {} {:?} clip {:?}{} {text:?}",
                        t.x,
                        t.y,
                        t.width,
                        t.scale,
                        f.font,
                        f.size,
                        writethen_core::style::style_bits(f),
                        f.color,
                        t.clip,
                        if t.inverts { " inverts" } else { "" },
                    );
                    for x in t.x as i64..(t.x + t.width) as i64 {
                        for y in (t.y - f64::from(f.size) * t.scale[1] / 2.0) as i64..t.y as i64 {
                            if (0..width as i64).contains(&x) && (0..height as i64).contains(&y) {
                                let at = 3 * (y as usize * width + x as usize);
                                pixels[at..at + 3].fill(160);
                            }
                        }
                    }
                }
            }
        }
        if let Ok(folder) = std::env::var("WNPICT_OUT") {
            let name = std::path::Path::new(&path).with_extension("ppm");
            let mut out = format!("P6 {width} {height} 255\n").into_bytes();
            out.extend(pixels);
            std::fs::write(std::path::Path::new(&folder).join(name.file_name().expect("a name")), out)
                .expect("a writable WNPICT_OUT");
        }
    }
}
