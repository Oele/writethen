//! What a file from Word says of itself, as File ▸ Properties shows it there (ECMA-376 part 2, 11, and part 1, 22.2 and
//! 22.3).

use std::fmt::Write;

use super::{HEAD, PROGRAM, escape};
use crate::of_word::Properties;

/// One of these parts: its name, how it belongs to the package, its type, and what is in it.
pub(super) struct Said {
    pub(super) name: &'static str,
    pub(super) kind: &'static str,
    pub(super) content: &'static str,
    pub(super) text: String,
}

const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006/metadata/core-properties";

/// The parts for what is said of a document, of which there may be nothing.
pub(super) fn parts(of: Option<&Properties>) -> Vec<Said> {
    let nothing = Properties::default();
    let Properties { core, company, own, labels } = of.unwrap_or(&nothing);
    let mut text = format!("{HEAD}<Properties xmlns=\"{OFFICE}/extended-properties\">");
    element("Application", PROGRAM, &mut text);
    company.iter().for_each(|(name, says)| element(name, says, &mut text));
    text.push_str("</Properties>");
    let mut parts = vec![Said {
        name: "docProps/app.xml",
        kind: "extended-properties",
        content: "application/vnd.openxmlformats-officedocument.extended-properties+xml",
        text,
    }];
    if !core.is_empty() {
        let mut text = format!(
            "{HEAD}<cp:coreProperties xmlns:cp=\"{PACKAGE}\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" \
             xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">"
        );
        core.iter().for_each(|(name, says)| element(name, says, &mut text));
        text.push_str("</cp:coreProperties>");
        parts.push(Said {
            name: "docProps/core.xml",
            kind: "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties",
            content: "application/vnd.openxmlformats-package.core-properties+xml",
            text,
        });
    }
    if !own.is_empty() {
        let mut text = format!(
            "{HEAD}<Properties xmlns=\"{OFFICE}/custom-properties\" xmlns:vt=\"{OFFICE}/docPropsVTypes\">"
        );
        for ((name, kind, says), n) in own.iter().zip(2..) {
            // What Office gives to each of them; they are counted from 2.
            write!(text, "<property fmtid=\"{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}\" pid=\"{n}\" name=\"")
                .unwrap();
            escape(name, &mut text);
            text.push_str("\">");
            element(&format!("vt:{kind}"), says, &mut text);
            text.push_str("</property>");
        }
        text.push_str("</Properties>");
        parts.push(Said {
            name: "docProps/custom.xml",
            kind: "custom-properties",
            content: "application/vnd.openxmlformats-officedocument.custom-properties+xml",
            text,
        });
    }
    if !labels.is_empty() {
        let mut text = format!(
            "{HEAD}<clbl:labelList xmlns:clbl=\"http://schemas.microsoft.com/office/2020/mipLabelMetadata\">"
        );
        for label in labels {
            text.push_str("<clbl:label");
            for (name, says) in label {
                write!(text, " {name}=\"").unwrap();
                escape(says, &mut text);
                text.push('"');
            }
            text.push_str("/>");
        }
        text.push_str("</clbl:labelList>");
        parts.push(Said {
            name: "docMetadata/LabelInfo.xml",
            kind: "http://schemas.microsoft.com/office/2020/02/relationships/classificationlabels",
            content: "application/vnd.ms-office.classificationlabels+xml",
            text,
        });
    }
    parts
}

fn element(name: &str, says: &str, out: &mut String) {
    // The time is in a form that it has to be told of.
    let kind = if name == "dcterms:created" { " xsi:type=\"dcterms:W3CDTF\"" } else { "" };
    write!(out, "<{name}{kind}>").unwrap();
    for (i, line) in says.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        escape(line, out);
    }
    write!(out, "</{name}>").unwrap();
}
