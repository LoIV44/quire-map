use std::{env, process};

type Pair = [Option<usize>; 2];

#[derive(Debug, PartialEq, Eq)]
struct Sheet {
    front: Pair,
    back: Pair,
}

#[derive(Debug, PartialEq, Eq)]
struct Signature {
    sheets: Vec<Sheet>,
}

fn plan(pages: usize, max_sheets: usize) -> Result<Vec<Signature>, &'static str> {
    if !(1..=100_000).contains(&pages) {
        return Err("page count must be between 1 and 100000");
    }
    if !(1..=250).contains(&max_sheets) {
        return Err("sheets per signature must be between 1 and 250");
    }
    let mut result = Vec::new();
    let mut start = 1;
    while start <= pages {
        let count = (pages - start + 1).min(max_sheets * 4);
        let sheet_count = (count + 3) / 4;
        let padded = sheet_count * 4;
        let page = |slot: usize| (slot <= count).then_some(start + slot - 1);
        let mut sheets = Vec::with_capacity(sheet_count);
        for i in 0..sheet_count {
            let outer = i * 2;
            sheets.push(Sheet {
                front: [page(padded - outer), page(1 + outer)],
                back: [page(2 + outer), page(padded - 1 - outer)],
            });
        }
        result.push(Signature { sheets });
        start += count;
    }
    Ok(result)
}

fn cell(page: Option<usize>) -> String {
    page.map(|p| p.to_string()).unwrap_or_else(|| "--".into())
}

fn display(signatures: &[Signature], pages: usize) -> String {
    let sheets: usize = signatures.iter().map(|s| s.sheets.len()).sum();
    let mut out = format!(
        "{pages} pages | {} signatures | {sheets} sheets | {} blank slots\n",
        signatures.len(),
        sheets * 4 - pages
    );
    for (i, signature) in signatures.iter().enumerate() {
        out.push_str(&format!("\nSignature {} (outside to inside)\n", i + 1));
        for (j, sheet) in signature.sheets.iter().enumerate() {
            out.push_str(&format!(
                "  Sheet {:>3}  front [{:>6} | {:<6}]  back [{:>6} | {:<6}]\n",
                j + 1,
                cell(sheet.front[0]),
                cell(sheet.front[1]),
                cell(sheet.back[0]),
                cell(sheet.back[1])
            ));
        }
    }
    out
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args == ["--help"] {
        println!("Usage: quire-map PAGES [MAX_SHEETS_PER_SIGNATURE]\nDefault: 4 sheets per signature. -- means a blank slot.");
        return Ok(());
    }
    if !(1..=2).contains(&args.len()) {
        return Err("usage: quire-map PAGES [MAX_SHEETS_PER_SIGNATURE]".into());
    }
    let pages = args[0].parse::<usize>().map_err(|_| "invalid page count")?;
    let max_sheets = args.get(1).map(|s| s.parse::<usize>())
        .transpose().map_err(|_| "invalid signature size")?.unwrap_or(4);
    let signatures = plan(pages, max_sheets)?;
    print!("{}", display(&signatures, pages));
    Ok(())
}

fn main() {
    if let Err(message) = run() {
        eprintln!("quire-map: {message}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_pages_outer_and_inner() {
        let p = plan(8, 4).unwrap();
        assert_eq!(p[0].sheets, vec![
            Sheet { front: [Some(8), Some(1)], back: [Some(2), Some(7)] },
            Sheet { front: [Some(6), Some(3)], back: [Some(4), Some(5)] },
        ]);
    }

    #[test]
    fn pad_only_at_end() {
        let p = plan(5, 4).unwrap();
        assert_eq!(p[0].sheets, vec![
            Sheet { front: [None, Some(1)], back: [Some(2), None] },
            Sheet { front: [None, Some(3)], back: [Some(4), Some(5)] },
        ]);
    }

    #[test]
    fn second_signature_continues_numbering() {
        let p = plan(9, 2).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(p[1].sheets, vec![Sheet {
            front: [None, Some(9)], back: [None, None]
        }]);
    }

    #[test]
    fn reject_invalid_bounds() {
        for (pages, capacity) in [(0, 1), (100001, 1), (1, 0), (1, 251)] {
            assert!(plan(pages, capacity).is_err());
        }
    }

    #[test]
    fn exhaustive_folded_reading_order() {
        for pages in 1..=256 {
            for size in 1..=16 {
                let plan = plan(pages, size).unwrap();
                let mut actual = Vec::new();
                let mut total_blank = 0;
                for signature in plan {
                    assert!(signature.sheets.len() <= size);
                    // The right front and left back advance down the nested stack;
                    // after the centerfold, the opposite leaves return in reverse.
                    let mut folded = Vec::new();
                    for sheet in &signature.sheets {
                        folded.extend([sheet.front[1], sheet.back[0]]);
                    }
                    for sheet in signature.sheets.iter().rev() {
                        folded.extend([sheet.back[1], sheet.front[0]]);
                    }
                    let mut seen_blank = false;
                    for p in folded {
                        if let Some(page) = p {
                            assert!(!seen_blank);
                            actual.push(page);
                        } else {
                            seen_blank = true;
                            total_blank += 1;
                        }
                    }
                }
                assert_eq!(actual, (1..=pages).collect::<Vec<_>>());
                assert_eq!(total_blank, (4 - pages % 4) % 4);
            }
        }
    }

    #[test]
    fn summary_and_blank_marker() {
        let text = display(&plan(10, 2).unwrap(), 10);
        assert!(text.starts_with("10 pages | 2 signatures | 3 sheets | 2 blank slots\n"));
        assert!(text.contains("Signature 2"));
        assert!(text.contains("--"));
    }
}
