//! A formula of Word as text in a line: as one types it for Word to build it up, a/b and x^2.

/// What the part of a formula with this name says, from its own parts and from the signs that its settings name. The
/// names are those of a .docx; RTF has an m before them.
pub(crate) fn in_a_line(name: &str, parts: Vec<(&str, String)>, signs: &[(&str, String)]) -> String {
    let of = |name: &str| parts.iter().find(|(n, _)| *n == name).map_or("", |(_, p)| p.as_str());
    let sign = |name: &str, usual: &'static str| -> String {
        signs.iter().find(|(n, _)| *n == name).map_or(usual, |(_, s)| s.as_str()).to_owned()
    };
    // What is longer than a letter or a number needs brackets.
    let whole = |s: &str| {
        let one = s.chars().count() < 2 || s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ','));
        if one { s.to_owned() } else { format!("({s})") }
    };
    let behind =
        |mark: &str, s: &str| if s.is_empty() { String::new() } else { format!("{mark}{}", whole(s)) };
    let several = |name: &str, between: &str| {
        let all: Vec<&str> = parts.iter().filter(|(n, _)| *n == name).map(|(_, p)| p.as_str()).collect();
        all.join(between)
    };
    let low_high = || behind("_", of("sub")) + &behind("^", of("sup"));
    match name {
        "f" => format!("{}/{}", whole(of("num")), whole(of("den"))),
        "sSup" | "sSub" | "sSubSup" => whole(of("e")) + &low_high(),
        "sPre" => low_high() + &whole(of("e")),
        "rad" => format!("{}√{}", of("deg"), whole(of("e"))),
        "d" => sign("begChr", "(") + &several("e", &sign("sepChr", "|")) + &sign("endChr", ")"),
        "nary" => sign("chr", "∫") + &low_high() + " " + of("e"),
        "limLow" | "limlow" => of("e").to_owned() + &behind("_", of("lim")),
        "limUpp" => of("e").to_owned() + &behind("^", of("lim")),
        "func" => format!("{} {}", of("fName"), of("e")),
        "mr" => several("e", ", "),
        "m" => format!("({})", several("mr", "; ")),
        "eqArr" => several("e", "; "),
        "oMathPara" => several("oMath", "; "),
        _ => parts.into_iter().map(|(_, p)| p).collect(),
    }
}
