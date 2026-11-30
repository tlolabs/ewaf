use ewaf_core::{Plan, PlanRequest};

#[test]
fn year_preview_matches_full_plan_across_partial_and_boundary_years() {
    for (start, end, years) in [
        ("06-01-2023", "03-01-2026", ["0000", "2023", "2024", "2026"]),
        ("01-01-0001", "01-01-0002", ["0000", "0001", "0002", "0003"]),
        ("12-20-9998", "12-31-9999", ["0000", "9997", "9998", "9999"]),
        ("12-31-9999", "12-31-9999", ["0000", "9997", "9998", "9999"]),
    ] {
        for weekday in 1..=7 {
            let request = PlanRequest {
                start: start.into(),
                end: end.into(),
                weekday,
            };
            let full = Plan::new(&request).unwrap();
            for year in years {
                for limit in [0, 1, 200] {
                    let expected: Vec<_> = full
                        .dates
                        .iter()
                        .map(|date| date.name())
                        .filter(|name| name.contains(year))
                        .take(limit)
                        .collect();
                    let actual = Plan::preview_request(&request, year, limit).unwrap();
                    assert_eq!(actual.dates, expected, "{start} {end} {weekday} {year}");
                    assert_eq!(actual.count, full.dates.len());
                    assert_eq!(actual.requires_confirmation, full.requires_confirmation());
                }
            }
        }
    }
}

#[test]
fn localized_year_search_and_year_search_have_identical_results() {
    let request = PlanRequest {
        start: "01-01-2017".into(),
        end: "12-31-2026".into(),
        weekday: 5,
    };
    let expected = Plan::preview_request(&request, "2026", 200).unwrap();
    for query in ["２０２６", "٢٠٢٦", "20\u{200f}26"] {
        assert_eq!(
            Plan::preview_request(&request, query, 200).unwrap(),
            expected
        );
    }
}
