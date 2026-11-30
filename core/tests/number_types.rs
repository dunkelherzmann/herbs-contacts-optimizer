//! Number types against libphonenumber's own answers: `data/number_types.tsv` (made by
//! `scripts/number_types_reference.py`), or a bigger file named by HCO_NUMBER_VECTORS. Each line: the
//! number as written, the country it is read from, and "country:kind:number in full", or UNKNOWN or ERR.

use hco_core::numbers::{read, Detail};

fn word(detail: Detail) -> &'static str {
    match detail {
        Detail::Premium => "PREMIUM_RATE",
        Detail::TollFree => "TOLL_FREE",
        Detail::SharedCost => "SHARED_COST",
        Detail::Voip => "VOIP",
        Detail::Personal => "PERSONAL_NUMBER",
        Detail::Pager => "PAGER",
        Detail::CompanyWide => "UAN",
        Detail::Voicemail => "VOICEMAIL",
        Detail::Fixed => "FIXED_LINE",
        Detail::Mobile => "MOBILE",
        Detail::FixedOrMobile => "FIXED_LINE_OR_MOBILE",
    }
}

#[test]
fn types_agree_with_libphonenumber() {
    let path = std::env::var("HCO_NUMBER_VECTORS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/number_types.tsv").into());
    let text = std::fs::read_to_string(&path).unwrap();
    let (mut lines, mut wrong) = (0, Vec::new());
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let [number, country, expected] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        let got = read(number, Some(country)).map_or("none".to_string(), |r| format!("{}:{}:{}", r.iso, word(r.detail), r.full));
        // A number whose type can't be told is one to the app, however the library words it.
        let expected = if matches!(expected, "UNKNOWN" | "ERR") { "none" } else { expected };
        lines += 1;
        if got != expected {
            wrong.push(format!("{number} from {country}: {got}, expected {expected}"));
        }
    }
    assert!(lines > 1000, "only {lines} lines in {path}");
    assert!(wrong.is_empty(), "{} of {lines} differ:\n{}", wrong.len(), wrong[..wrong.len().min(25)].join("\n"));
}
