use ewaf_core::{Plan, PlanRequest};
use std::{hint::black_box, time::Instant};

fn range() -> PlanRequest {
    PlanRequest {
        start: "01-01-2025".into(),
        end: "12-31-2027".into(),
        weekday: 5,
    }
}

#[test]
fn localized_paste_keeps_existing_date_layout_and_empty_rules() {
    let preview = |query| Plan::preview_request(&range(), query, 4).unwrap();
    assert_eq!(preview("２０２６"), preview("2026"));
    assert_eq!(preview("٢٠٢٦"), preview("2026"));
    assert_eq!(preview("２０\u{200f}٢٦"), preview("2026"));
    assert_eq!(preview("０１－０１－２０２６"), preview("01-01-2026"));
    let decorated = format!("２０{}２６", "\u{0301}".repeat(4096));
    assert_eq!(preview(&decorated), preview("2026"));
    for query in [
        "\u{200f}\u{0301}",
        "𝟚𝟘𝟚𝟞",
        "２０２６X",
        "02020202020",
        "０２０２０２０２０２０",
    ] {
        assert!(preview(query).dates.is_empty(), "{query:?}");
    }
    assert!(!preview("").dates.is_empty());
}

#[test]
#[ignore = "opt-in paste size comparison"]
fn localized_paste_measurement() {
    let request = range();
    let oversized = "夏".repeat(32000);
    let decorated = format!("２０{}２６", "\u{0301}".repeat(4096));
    for (name, input, count) in [
        ("oversized", oversized.as_str(), 40),
        ("decorated", decorated.as_str(), 40),
        ("normal", "２０２６", 2000),
    ] {
        let mut samples = Vec::new();
        let expected = Plan::preview_request(&request, input, 4).unwrap();
        for _ in 0..9 {
            let now = Instant::now();
            for _ in 0..count {
                let out = Plan::preview_request(black_box(&request), black_box(input), 4).unwrap();
                assert_eq!(out, expected);
                black_box(out);
            }
            samples.push(now.elapsed().as_secs_f64() * 1_000_000.0 / f64::from(count));
        }
        samples.sort_by(f64::total_cmp);
        println!("EWAF_PASTE {name} median_us={:.5}", samples[4]);
    }
}
