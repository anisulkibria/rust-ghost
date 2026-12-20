//! Tools → Tables: reading data in.
//!
//! Two readers, both returning plain rows of strings, cut to
//! `tables::MAX_ROWS` × `tables::MAX_COLS` and `tables::MAX_CELL`:
//!
//! * [`delimited`] — CSV, TSV or semicolon-separated text, the delimiter
//!   guessed from the first line (outside quotes). Quoted fields may hold the
//!   delimiter, doubled quotes and line breaks, as Excel and Google Sheets
//!   write them. This is also what a paste from a spreadsheet is.
//! * [`xlsx_sheet`] — the first worksheet of an `.xlsx` file, given the XML
//!   parts the caller took out of the zip. Shared and inline strings, numbers,
//!   booleans and dates (by the cell's number format) are read; formulas give
//!   their last calculated value.
//!
//! Neither runs anything: an entity other than the five XML ones stops the
//! read, and nothing here touches the network or the disk.

use crate::tables::{MAX_CELL, MAX_COLS, MAX_ROWS};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::collections::HashMap;

fn cut(rows: &mut Vec<Vec<String>>) {
    rows.truncate(MAX_ROWS + 1);
    for r in rows.iter_mut() {
        r.truncate(MAX_COLS);
        for c in r.iter_mut() {
            if c.chars().count() > MAX_CELL {
                *c = c.chars().take(MAX_CELL).collect();
            }
        }
    }
    // trailing empty rows and columns are noise from the sheet's used range
    while rows.last().is_some_and(|r| r.iter().all(|c| c.trim().is_empty())) {
        rows.pop();
    }
    let width = rows
        .iter()
        .map(|r| r.iter().rposition(|c| !c.trim().is_empty()).map(|i| i + 1).unwrap_or(0))
        .max()
        .unwrap_or(0);
    for r in rows.iter_mut() {
        r.truncate(width);
        while r.len() < width {
            r.push(String::new());
        }
    }
}

/// The delimiter a block of text uses: the one of tab, semicolon and comma
/// that appears most on its first line, outside quotes. Tab wins ties — a
/// paste from a spreadsheet.
pub fn sniff(text: &str) -> char {
    let first: String = {
        let mut quoted = false;
        let mut out = String::new();
        for c in text.chars() {
            if c == '"' {
                quoted = !quoted;
            } else if (c == '\n' || c == '\r') && !quoted {
                break;
            } else if !quoted {
                out.push(c);
            }
        }
        out
    };
    let count = |d: char| first.matches(d).count();
    let (tab, semi, comma) = (count('\t'), count(';'), count(','));
    if tab > 0 && tab >= semi && tab >= comma {
        '\t'
    } else if semi > comma {
        ';'
    } else {
        ','
    }
}

/// Rows from delimited text. See the module docs.
pub fn delimited(text: &str) -> Vec<Vec<String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let d = sniff(text);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut started = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => {
                quoted = true;
                started = true;
            }
            c if c == d => {
                row.push(std::mem::take(&mut field));
                started = true;
            }
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                started = false;
                if rows.len() > MAX_ROWS + 1 {
                    break;
                }
            }
            c => {
                field.push(c);
                started = true;
            }
        }
    }
    if started || !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    let mut rows: Vec<Vec<String>> =
        rows.into_iter().map(|r| r.into_iter().map(|c| c.replace("\r\n", "\n")).collect()).collect();
    cut(&mut rows);
    rows
}

/// Why an `.xlsx` could not be read, in words for the person importing it.
#[derive(Debug, PartialEq)]
pub struct XlsxError(pub &'static str);

fn attr(e: &BytesStart<'_>, name: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == name)
        .and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok().map(|v| v.into_owned()))
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Walk an XML part, calling `on` for each element start (with whether it is
/// self-closing), end, and run of text. Entities other than the XML five
/// stop the walk.
fn walk(xml: &str, mut on: impl FnMut(Ev<'_>)) -> Result<(), XlsxError> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().map_err(|_| XlsxError("The spreadsheet's contents could not be read."))? {
            Event::Start(ref e) => on(Ev::Start(e)),
            Event::Empty(ref e) => {
                on(Ev::Start(e));
                on(Ev::End(local(e.name().as_ref()).to_string()));
            }
            Event::End(ref e) => on(Ev::End(local(e.name().as_ref()).to_string())),
            Event::Text(t) => on(Ev::Text(t.xml_content(XmlVersion::Implicit1_0).to_string())),
            Event::CData(c) => on(Ev::Text(c.xml_content(XmlVersion::Implicit1_0).to_string())),
            Event::GeneralRef(r) => {
                let c = if r.is_char_ref() {
                    r.resolve_char_ref().ok().flatten()
                } else {
                    match &*r {
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "amp" => Some('&'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        _ => return Err(XlsxError("The spreadsheet uses something this import does not read.")),
                    }
                };
                if let Some(c) = c {
                    on(Ev::Text(c.to_string()));
                }
            }
            Event::DocType(_) => return Err(XlsxError("The spreadsheet uses something this import does not read.")),
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

enum Ev<'a> {
    Start(&'a BytesStart<'a>),
    End(String),
    Text(String),
}

/// Strings shared between cells (`xl/sharedStrings.xml`), in order. A string
/// split into formatted runs is joined back together; phonetic hints are
/// left out.
pub fn shared_strings(xml: &str) -> Result<Vec<String>, XlsxError> {
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    let mut in_t = false;
    let mut skip = 0usize;
    walk(xml, |ev| match ev {
        Ev::Start(e) => match local(e.name().as_ref()) {
            "si" => cur = Some(String::new()),
            "t" => in_t = true,
            "rPh" => skip += 1,
            _ => {}
        },
        Ev::End(n) => match n.as_str() {
            "si" => out.push(cur.take().unwrap_or_default()),
            "t" => in_t = false,
            "rPh" => skip = skip.saturating_sub(1),
            _ => {}
        },
        Ev::Text(t) => {
            if in_t && skip == 0 {
                if let Some(c) = cur.as_mut() {
                    c.push_str(&t);
                }
            }
        }
    })?;
    Ok(out)
}

/// Which cell styles (`s="…"` on a cell) are dates, from `xl/styles.xml`.
pub fn date_styles(xml: &str) -> Result<Vec<bool>, XlsxError> {
    let mut custom: HashMap<String, bool> = HashMap::new();
    let mut xfs = Vec::new();
    let mut in_cell_xfs = false;
    walk(xml, |ev| match ev {
        Ev::Start(e) => match local(e.name().as_ref()) {
            "numFmt" => {
                if let (Some(id), Some(code)) = (attr(e, "numFmtId"), attr(e, "formatCode")) {
                    // A date format has a day, month or year and is not
                    // merely a colour or literal text holding those letters.
                    let bare: String = {
                        let mut quoted = false;
                        code.chars()
                            .filter(|c| {
                                if *c == '"' {
                                    quoted = !quoted;
                                }
                                !quoted
                            })
                            .collect::<String>()
                            .to_lowercase()
                    };
                    let bare = bare.split(']').map(|s| s.split('[').next().unwrap_or("")).collect::<String>();
                    custom.insert(
                        id,
                        bare.contains('d') || bare.contains('y') || (bare.contains('m') && !bare.contains("0")),
                    );
                }
            }
            "cellXfs" => in_cell_xfs = true,
            "xf" if in_cell_xfs => {
                let id = attr(e, "numFmtId").unwrap_or_default();
                let n: u32 = id.parse().unwrap_or(0);
                xfs.push(
                    matches!(n, 14..=22 | 27..=36 | 45..=47 | 50..=58) || custom.get(&id).copied().unwrap_or(false),
                );
            }
            _ => {}
        },
        Ev::End(n) => {
            if n.as_str() == "cellXfs" {
                in_cell_xfs = false;
            }
        }
        Ev::Text(_) => {}
    })?;
    Ok(xfs)
}

/// The path of the first worksheet, from `xl/workbook.xml` and
/// `xl/_rels/workbook.xml.rels`; `None` when either cannot say.
pub fn first_sheet_path(workbook: &str, rels: &str) -> Option<String> {
    let mut rid: Option<String> = None;
    walk(workbook, |ev| {
        if let Ev::Start(e) = ev {
            if local(e.name().as_ref()) == "sheet" && rid.is_none() {
                rid = e
                    .attributes()
                    .flatten()
                    .find(|a| local(a.key.as_ref()) == "id")
                    .and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok().map(|v| v.into_owned()));
            }
        }
    })
    .ok()?;
    let rid = rid?;
    let mut target: Option<String> = None;
    walk(rels, |ev| {
        if let Ev::Start(e) = ev {
            if local(e.name().as_ref()) == "Relationship" && attr(e, "Id").as_deref() == Some(rid.as_str()) {
                target = attr(e, "Target");
            }
        }
    })
    .ok()?;
    let t = target?;
    let t = t.trim_start_matches('/');
    let path = if t.starts_with("xl/") { t.to_string() } else { format!("xl/{t}") };
    // only a worksheet inside the package, never a path that climbs out
    (path.starts_with("xl/") && !path.contains("..") && path.ends_with(".xml")).then_some(path)
}

/// `B12` → column 1 (zero-based).
fn col_of(r: &str) -> Option<usize> {
    let mut n = 0usize;
    let mut any = false;
    for c in r.chars() {
        if c.is_ascii_alphabetic() {
            n = n * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1);
            any = true;
        } else {
            break;
        }
    }
    (any && n > 0).then(|| n - 1)
}

/// A spreadsheet's day number as a date (1900 date system, with its leap-year
/// mistake), with the time when it has one.
fn serial_date(v: f64) -> Option<String> {
    if !(1.0..2_958_466.0).contains(&v) {
        return None;
    }
    let base = chrono::NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let days = v.trunc() as i64;
    let date = base.checked_add_signed(chrono::Duration::days(days))?;
    let secs = ((v - v.trunc()) * 86_400.0).round() as i64;
    if secs == 0 {
        Some(date.format("%Y-%m-%d").to_string())
    } else {
        let t = date.and_hms_opt(0, 0, 0)? + chrono::Duration::seconds(secs);
        Some(t.format("%Y-%m-%d %H:%M").to_string())
    }
}

/// A number as a person would type it: no trailing `.0`, no float noise.
fn tidy_number(v: &str) -> String {
    match v.parse::<f64>() {
        Ok(n) if n.is_finite() => {
            let r = (n * 1e10).round() / 1e10;
            if r.fract() == 0.0 && r.abs() < 1e15 {
                format!("{}", r as i64)
            } else {
                format!("{r}")
            }
        }
        _ => v.to_string(),
    }
}

/// Rows of one worksheet. See the module docs.
pub fn xlsx_sheet(sheet: &str, shared: &[String], dates: &[bool]) -> Result<Vec<Vec<String>>, XlsxError> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row_no: usize = 0;
    let mut cur: Option<(usize, String, Option<usize>)> = None; // col, type, style
    let mut value = String::new();
    let mut in_v = false;
    let mut in_is_t = false;
    let mut too_big = false;
    walk(sheet, |ev| match ev {
        Ev::Start(e) => match local(e.name().as_ref()) {
            "row" => {
                let r = attr(e, "r").and_then(|r| r.parse::<usize>().ok()).unwrap_or(row_no + 1);
                row_no = r.max(row_no + 1);
            }
            "c" => {
                let col = attr(e, "r")
                    .and_then(|r| col_of(&r))
                    .unwrap_or_else(|| rows.get(row_no.saturating_sub(1)).map(|r| r.len()).unwrap_or(0));
                let t = attr(e, "t").unwrap_or_else(|| "n".into());
                let s = attr(e, "s").and_then(|s| s.parse::<usize>().ok());
                cur = Some((col, t, s));
                value.clear();
            }
            "v" => in_v = true,
            "t" => in_is_t = cur.as_ref().is_some_and(|c| c.1 == "inlineStr"),
            _ => {}
        },
        Ev::End(n) => match n.as_str() {
            "v" => in_v = false,
            "t" => in_is_t = false,
            "c" => {
                if let Some((col, t, s)) = cur.take() {
                    if row_no == 0 || row_no > MAX_ROWS + 1 || col >= MAX_COLS {
                        too_big |= row_no > MAX_ROWS + 1;
                        return;
                    }
                    let v = std::mem::take(&mut value);
                    let text = match t.as_str() {
                        "s" => v.trim().parse::<usize>().ok().and_then(|i| shared.get(i)).cloned().unwrap_or_default(),
                        "b" => {
                            if v.trim() == "1" {
                                "TRUE".into()
                            } else {
                                "FALSE".into()
                            }
                        }
                        "e" => String::new(),
                        "str" | "inlineStr" => v,
                        _ => {
                            let is_date = s.and_then(|s| dates.get(s)).copied().unwrap_or(false);
                            match (is_date, v.trim().parse::<f64>()) {
                                (true, Ok(n)) => serial_date(n).unwrap_or_else(|| tidy_number(v.trim())),
                                _ => tidy_number(v.trim()),
                            }
                        }
                    };
                    while rows.len() < row_no {
                        rows.push(Vec::new());
                    }
                    let r = &mut rows[row_no - 1];
                    while r.len() <= col {
                        r.push(String::new());
                    }
                    r[col] = text;
                }
            }
            _ => {}
        },
        Ev::Text(t) => {
            if in_v || in_is_t {
                value.push_str(&t);
            }
        }
    })?;
    let _ = too_big;
    cut(&mut rows);
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_fields_keep_delimiters_quotes_and_line_breaks() {
        let rows = delimited("Name,Note\r\n\"Smith, J\",\"said \"\"hi\"\"\nthen left\"\r\nLee,\r\n");
        assert_eq!(rows, vec![vec!["Name", "Note"], vec!["Smith, J", "said \"hi\"\nthen left"], vec!["Lee", ""]]);
    }

    #[test]
    fn the_delimiter_is_guessed_from_the_first_line() {
        assert_eq!(sniff("a\tb\tc\n1,2"), '\t');
        assert_eq!(sniff("a;b;c\n"), ';');
        assert_eq!(sniff("\"x;y\",b,c"), ',');
        assert_eq!(delimited("a;b\n1;2")[1], vec!["1", "2"]);
    }

    #[test]
    fn ragged_rows_are_squared_and_empty_edges_trimmed() {
        let rows = delimited("a,b,,\n1\n\n\n");
        assert_eq!(rows, vec![vec!["a", "b"], vec!["1", ""]]);
    }

    #[test]
    fn a_worksheet_reads_shared_strings_numbers_dates_and_booleans() {
        let shared = shared_strings(r#"<sst><si><t>Name</t></si><si><r><t>Fish </t></r><r><t>&amp; chips</t></r></si><si><t>When</t></si></sst>"#).unwrap();
        assert_eq!(shared[1], "Fish & chips");
        let dates = date_styles(r#"<styleSheet><numFmts><numFmt numFmtId="164" formatCode="d mmm yyyy"/></numFmts><cellXfs><xf numFmtId="0"/><xf numFmtId="164"/><xf numFmtId="14"/></cellXfs></styleSheet>"#).unwrap();
        assert_eq!(dates, vec![false, true, true]);
        let sheet = r#"<worksheet><sheetData>
<row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="s"><v>2</v></c></row>
<row r="3"><c r="A3" t="s"><v>1</v></c><c r="B3"><v>12.5</v></c><c r="C3" s="1"><v>46361</v></c><c r="D3" t="b"><v>1</v></c><c r="E3" t="inlineStr"><is><t>inline</t></is></c><c r="F3"><f>1/3</f><v>0.33333333333333331</v></c></row>
</sheetData></worksheet>"#;
        let rows = xlsx_sheet(sheet, &shared, &dates).unwrap();
        assert_eq!(rows[0], vec!["Name", "", "When", "", "", ""]);
        assert!(rows[1].iter().all(|c| c.is_empty()), "the missing row 2 stays a row");
        assert_eq!(rows[2], vec!["Fish & chips", "12.5", "2026-12-05", "TRUE", "inline", "0.3333333333"]);
    }

    #[test]
    fn the_first_sheet_is_found_and_never_outside_the_package() {
        let wb = r#"<workbook xmlns:r="x"><sheets><sheet name="Data" sheetId="1" r:id="rId3"/></sheets></workbook>"#;
        let rels = r#"<Relationships><Relationship Id="rId3" Target="worksheets/sheet7.xml"/></Relationships>"#;
        assert_eq!(first_sheet_path(wb, rels).as_deref(), Some("xl/worksheets/sheet7.xml"));
        let bad = r#"<Relationships><Relationship Id="rId3" Target="../../etc/passwd.xml"/></Relationships>"#;
        assert_eq!(first_sheet_path(wb, bad), None);
    }

    #[test]
    fn an_undeclared_entity_stops_the_read() {
        assert!(shared_strings("<!DOCTYPE x [<!ENTITY e \"boom\">]><sst><si><t>&e;</t></si></sst>").is_err());
    }
}
