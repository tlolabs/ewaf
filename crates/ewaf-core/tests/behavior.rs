use ewaf_core::*;
use std::fs;
fn request(start: &str, end: &str, weekday: u32) -> PlanRequest {
    PlanRequest {
        start: start.into(),
        end: end.into(),
        weekday,
    }
}
fn weekly() -> Plan {
    Plan::new(&request("09-03-2026", "09-17-2026", 5)).unwrap()
}
#[test]
fn malformed_and_calendar_validation() {
    for s in [
        "",
        "..",
        "../09-03-2026",
        "09-03-2026/child",
        "09-03-2026\0",
        "9-3-2026",
        "09-03-26",
        " 09-03-2026",
        "０９-０３-２０２６",
        "02-29-1900",
        "02-29-1500",
        "02-29-2100",
        "02-30-2024",
        "13-01-2024",
        "00-01-2024",
        "01-00-2024",
        "01-01-0000",
    ] {
        assert!(CivilDate::parse(s).is_err(), "{s}");
    }
    for s in ["02-29-2000", "02-29-2024", "01-01-0001", "12-31-9999"] {
        assert_eq!(CivilDate::parse(s).unwrap().name(), s);
    }
    assert!(CivilDate::new(i32::MAX, u32::MAX, u32::MAX).is_err());
    assert_eq!(
        Plan::new(&request("09-17-2026", "09-03-2026", 5))
            .unwrap_err()
            .code,
        "reversed_range"
    );
    for w in [0, 8, u32::MAX] {
        assert_eq!(
            Plan::new(&request("09-03-2026", "09-17-2026", w))
                .unwrap_err()
                .code,
            "invalid_weekday"
        );
    }
}
#[test]
fn civil_ordinals_and_large_components_do_not_wrap() {
    let mut ordinal = 1;
    for year in 1..=9999 {
        let start = CivilDate::new(year, 1, 1).unwrap();
        assert_eq!(start.ordinal(), ordinal);
        assert_eq!(CivilDate::from_ordinal(ordinal).unwrap(), start);
        assert_eq!(start.weekday(), (ordinal % 7 + 1) as u32);
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        ordinal += if leap { 366 } else { 365 };
        let end = CivilDate::new(year, 12, 31).unwrap();
        assert_eq!(end.ordinal(), ordinal - 1);
        assert_eq!(CivilDate::from_ordinal(ordinal - 1).unwrap(), end);
    }
    for invalid in [i32::MIN, 0, ordinal, i32::MAX] {
        assert!(CivilDate::from_ordinal(invalid).is_err());
    }
    for oversized in [257, u32::MAX] {
        assert!(CivilDate::new(2000, oversized, 1).is_err());
        assert!(CivilDate::new(2000, 1, oversized).is_err());
    }
}

#[test]
fn boundaries_ordering_and_weekdays() {
    let min = CivilDate::parse("01-01-0001").unwrap();
    let max = CivilDate::parse("12-31-9999").unwrap();
    assert_eq!(min.weekday(), 2);
    assert_eq!(max.weekday(), 6);
    assert!(min.adding(-1).is_none());
    assert!(min.adding(i32::MIN).is_none());
    assert!(max.adding(1).is_none());
    assert!(max.adding(i32::MAX).is_none());
    assert!(max.adding(i32::MIN).is_none());
    assert_eq!(
        Plan::new(&request("12-31-9999", "12-31-9999", 7))
            .unwrap()
            .dates
            .len(),
        0
    );
    for weekday in 1..=7 {
        let plan = Plan::new(&request("01-01-0001", "12-31-9999", weekday)).unwrap();
        assert!(plan.dates.iter().all(|d| d.weekday() == weekday));
        assert!(plan.dates.windows(2).all(|p| p[0].adding(7) == Some(p[1])));
        if weekday == 5 {
            assert_eq!(plan.dates.len(), 521_723);
            assert_eq!(plan.dates[0].name(), "01-04-0001");
            assert_eq!(plan.dates.last().unwrap().name(), "12-30-9999");
        }
    }
}
#[test]
fn preview_and_confirmation() {
    let start = CivilDate::parse("01-01-2026").unwrap();
    for (count, confirmation) in [(250, false), (251, true)] {
        let plan = Plan::new(&request(
            &start.name(),
            &start.adding(7 * (count - 1)).unwrap().name(),
            5,
        ))
        .unwrap();
        assert_eq!(plan.requires_confirmation(), confirmation);
        assert_eq!(plan.preview("", PREVIEW_LIMIT).len(), 200);
        assert!(plan.preview("nonsense", 200).is_empty());
        assert!(plan.preview("", 0).is_empty());
    }
    assert_eq!(weekly().preview("０９-１０", 200), vec!["09-10-2026"]);
    assert_eq!(weekly().preview("09-10", 200), vec!["09-10-2026"]);
    assert_eq!(weekly().dates.len(), 3);
}
#[test]
fn search_shape_filter_preserves_substrings_and_normalization() {
    let request = request("01-01-2024", "12-31-2026", 5);
    let plan = Plan::new(&request).unwrap();
    let names: Vec<_> = plan.dates.iter().map(|d| d.name()).collect();
    let mut queries = std::collections::BTreeSet::new();
    for name in &names {
        for start in 0..10 {
            for end in start + 1..=10 {
                queries.insert(&name[start..end]);
            }
        }
    }
    queries.extend(["--", "12345", "1234567890", "1-1", "-01-", "01--01"]);
    for query in queries {
        let expected: Vec<_> = names
            .iter()
            .filter(|s| s.contains(query))
            .take(200)
            .cloned()
            .collect();
        assert_eq!(plan.preview(query, 200), expected, "{query}");
        assert_eq!(
            Plan::preview_request(&request, query, 200).unwrap().dates,
            expected,
            "{query}"
        );
    }
    for query in ["１２３４５", "١٢٣٤٥", "\u{200e}12345", "－－"] {
        assert!(Plan::preview_request(&request, query, 200)
            .unwrap()
            .dates
            .is_empty());
    }
}
#[test]
fn exact_date_search_preserves_normalization_duplicates_and_limits() {
    let target = CivilDate::parse("09-10-2026").unwrap();
    // Plan's public dates may be supplied in a different order or repeated.
    let plan = Plan {
        dates: vec![
            CivilDate::parse("09-17-2026").unwrap(),
            target,
            CivilDate::parse("09-03-2026").unwrap(),
            target,
        ],
    };
    let input = request("09-03-2026", "09-17-2026", 5);
    for query in [
        "09-10-2026",
        "０９－１０－２０２６",
        "٠٩-١٠-٢٠٢٦",
        "09\u{200b}-10-2026",
    ] {
        for limit in [0, 1, 200] {
            let expected: Vec<_> = std::iter::repeat_n(target.name(), 2).take(limit).collect();
            assert_eq!(plan.preview(query, limit), expected, "{query} {limit}");
            let expected: Vec<_> = std::iter::once(target.name()).take(limit).collect();
            assert_eq!(
                Plan::preview_request(&input, query, limit).unwrap().dates,
                expected,
                "{query} {limit}"
            );
        }
    }
    for query in [
        "08-27-2026", // Before the first selected date.
        "09-11-2026", // Different weekday.
        "09-24-2026", // Outside the range.
        "02-30-2026", // Invalid civil date.
        "09-10-0000",
        "1234567890",
    ] {
        assert!(plan.preview(query, 200).is_empty(), "{query}");
        assert!(
            Plan::preview_request(&input, query, 200)
                .unwrap()
                .dates
                .is_empty(),
            "{query}"
        );
    }
    for (query, weekday) in [("01-01-0001", 2), ("12-31-9999", 6)] {
        let matching = Plan::preview_request(&request(query, query, weekday), query, 200).unwrap();
        assert_eq!(matching.count, 1);
        assert_eq!(matching.dates, [query]);
        let empty = Plan::preview_request(&request(query, query, 5), query, 200).unwrap();
        assert_eq!(empty.count, 0);
        assert!(empty.dates.is_empty());
    }
}
#[test]
fn create_preserve_retry_and_file_conflict() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("09-03-2026")).unwrap();
    fs::write(dir.path().join("09-03-2026/keep"), b"keep my work").unwrap();
    fs::write(dir.path().join("09-10-2026"), b"collision").unwrap();
    let result = Creation::begin(weekly(), dir.path()).unwrap().step(false);
    assert_eq!(result.existing, 1);
    assert_eq!(result.created, 0);
    assert_eq!(result.error_code.as_deref(), Some("conflict"));
    assert!(!dir.path().join("09-17-2026").exists());
    assert_eq!(
        fs::read(dir.path().join("09-10-2026")).unwrap(),
        b"collision"
    );
    fs::rename(dir.path().join("09-10-2026"), dir.path().join("saved-file")).unwrap();
    let result = Creation::begin(weekly(), dir.path()).unwrap().step(false);
    assert_eq!(result.existing, 1);
    assert_eq!(result.created, 2);
    assert!(result.done);
    assert_eq!(
        fs::read(dir.path().join("09-03-2026/keep")).unwrap(),
        b"keep my work"
    );
    assert_eq!(
        Creation::begin(weekly(), dir.path())
            .unwrap()
            .step(false)
            .existing,
        3
    );
}
#[test]
fn cancellation_terminal_state_and_retry() {
    let dir = tempfile::tempdir().unwrap();
    let plan = Plan::new(&request("01-01-2020", "12-31-2030", 5)).unwrap();
    let mut creation = Creation::begin(plan.clone(), dir.path()).unwrap();
    assert_eq!(creation.step(false).created, 25);
    let cancelled = creation.step(true);
    assert_eq!(cancelled.created, 25);
    assert!(cancelled.cancelled && cancelled.done);
    assert_eq!(creation.step(false), cancelled);
    let mut retry = Creation::begin(plan.clone(), dir.path()).unwrap();
    let mut result = retry.step(false);
    while !result.done {
        result = retry.step(false);
    }
    assert_eq!(result.existing, 25);
    assert_eq!(result.processed(), plan.dates.len());
    let empty = tempfile::tempdir().unwrap();
    assert!(
        Creation::begin(weekly(), empty.path())
            .unwrap()
            .step(true)
            .cancelled
    );
    assert_eq!(fs::read_dir(empty.path()).unwrap().count(), 0);
}
#[test]
fn destination_and_empty_plan() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        Creation::begin(weekly(), &dir.path().join("missing"))
            .err()
            .unwrap()
            .code,
        "destination_unavailable"
    );
    fs::write(dir.path().join("file"), b"").unwrap();
    assert_eq!(
        Creation::begin(weekly(), &dir.path().join("file"))
            .err()
            .unwrap()
            .code,
        "destination_unavailable"
    );
    let plan = Plan::new(&request("09-03-2026", "09-03-2026", 6)).unwrap();
    let result = Creation::begin(plan, dir.path()).unwrap().step(false);
    assert!(result.done);
    assert_eq!(result.processed(), 0);
}
#[cfg(unix)]
#[test]
fn inaccessible_destination_reports_permission_denied() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let restricted_parent = dir.path().join("restricted");
    let destination = restricted_parent.join("destination");
    fs::create_dir_all(&destination).unwrap();
    let original_permissions = fs::metadata(&restricted_parent).unwrap().permissions();
    // Linux opens destination capabilities with O_PATH, which does not require
    // read access to the final directory. Deny traversal through its parent.
    fs::set_permissions(&restricted_parent, fs::Permissions::from_mode(0o0)).unwrap();
    let access_error = fs::read_dir(&destination).err();
    let result = Creation::begin(weekly(), &destination);
    // Restore access before assertions so even a failing test cleans up its fixture.
    fs::set_permissions(&restricted_parent, original_permissions).unwrap();
    if access_error.is_none() {
        eprintln!("Permissions are bypassed by this environment; permission test skipped.");
        return;
    }
    assert_eq!(
        access_error.unwrap().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    let error = result.err().expect("an inaccessible destination must fail");
    assert_eq!(error.code, "permission_denied");
    assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
}
#[test]
fn concurrent_creators() {
    let dir = tempfile::tempdir().unwrap();
    let a = Creation::begin(weekly(), dir.path()).unwrap();
    let b = Creation::begin(weekly(), dir.path()).unwrap();
    let a = std::thread::spawn(move || {
        let mut a = a;
        a.step(false)
    });
    let b = std::thread::spawn(move || {
        let mut b = b;
        b.step(false)
    });
    let (a, b) = (a.join().unwrap(), b.join().unwrap());
    assert_eq!(a.created + b.created, 3);
    assert_eq!(a.existing + b.existing, 3);
    assert!(a.failure_reason.is_none() && b.failure_reason.is_none());
}
#[cfg(unix)]
#[test]
fn destination_rename_and_symlink_collisions() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    for target in [external.path().to_owned(), external.path().join("missing")] {
        symlink(target, dir.path().join("09-03-2026")).unwrap();
        let result = Creation::begin(weekly(), dir.path()).unwrap().step(false);
        assert_eq!(result.processed(), 0);
        assert_eq!(result.error_code.as_deref(), Some("conflict"));
        fs::remove_file(dir.path().join("09-03-2026")).unwrap();
    }
    let old = dir.path().join("old");
    let moved = dir.path().join("moved");
    fs::create_dir(&old).unwrap();
    let mut operation = Creation::begin(weekly(), &old).unwrap();
    fs::rename(&old, &moved).unwrap();
    symlink(external.path(), &old).unwrap();
    assert_eq!(operation.step(false).created, 3);
    assert_eq!(fs::read_dir(&moved).unwrap().count(), 3);
    assert_eq!(fs::read_dir(external.path()).unwrap().count(), 0);
}

#[test]
fn independent_cancellation_signal_is_terminal() {
    use std::sync::atomic::Ordering;
    let dir = tempfile::tempdir().unwrap();
    let mut creation = Creation::begin(weekly(), dir.path()).unwrap();
    let cancellation = creation.cancellation();
    std::thread::spawn(move || cancellation.store(true, Ordering::Relaxed))
        .join()
        .unwrap();
    let result = creation.step(false);
    assert!(result.cancelled && result.done);
    assert_eq!(result.processed(), 0);
    assert_eq!(creation.step(false), result);
}
#[cfg(windows)]
#[test]
fn windows_directory_junction_is_a_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    let result = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(dir.path().join("09-03-2026"))
        .arg(target.path())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let result = Creation::begin(weekly(), dir.path()).unwrap().step(false);
    assert_eq!(result.processed(), 0);
    assert_eq!(result.error_code.as_deref(), Some("conflict"));
    assert_eq!(std::fs::read_dir(target.path()).unwrap().count(), 0);
}

#[test]
fn localized_search_regressions() {
    for query in ["０９－１０", "٠٩-١٠", "०९-१०", "09\u{200b}-10"] {
        assert_eq!(weekly().preview(query, 200), vec!["09-10-2026"]);
    }
    for query in ["²", "①", "𝟚", "\u{200b}"] {
        assert!(weekly().preview(query, 200).is_empty(), "{query}");
    }
    assert_eq!(weekly().preview("\u{ad}2026", 200).len(), 3);
}

#[test]
fn exhaustive_lut_and_formatting() {
    for year in [
        1, 4, 100, 400, 1600, 1900, 1999, 2000, 2024, 2025, 2100, 9999,
    ] {
        for month in 1..=12 {
            let max_day = match month {
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                4 | 6 | 9 | 11 => 30,
                2 => {
                    if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                        29
                    } else {
                        28
                    }
                }
                _ => unreachable!(),
            };
            for day in [1, max_day] {
                let date = CivilDate::new(year, month, day).unwrap();
                let expected = format!("{:02}-{:02}-{:04}", month, day, year);
                assert_eq!(date.name(), expected);
                assert_eq!(&date.format_ascii(), expected.as_bytes());
                assert_eq!(CivilDate::parse(&expected).unwrap(), date);
            }
        }
    }
}

#[test]
fn range_stepping_and_cycle_consistency() {
    // 400-year Gregorian cycle: 1600-01-01 to 2000-01-01 (146,097 days, ~20,871 weeks)
    let start = CivilDate::parse("01-01-1600").unwrap();
    let end = CivilDate::parse("01-01-2000").unwrap();
    let mut current = start;
    let mut ord = start.ordinal();
    while current < end {
        let next = current.adding(7).unwrap();
        ord += 7;
        let expected = CivilDate::from_ordinal(ord).unwrap();
        assert_eq!(next, expected);
        assert_eq!(next.adding(-7).unwrap(), current);
        current = next;
    }
}

#[test]
fn bounded_request_preview_matches_full_plan_for_all_weekdays_and_searches() {
    for (start, end) in [
        ("01-01-0001", "01-01-0002"),
        ("12-20-9999", "12-31-9999"),
        ("02-01-2000", "03-01-2000"),
        ("01-01-2026", "12-31-2030"),
    ] {
        for weekday in 1..=7 {
            let input = request(start, end, weekday);
            let full = Plan::new(&input).unwrap();
            for query in [
                "",
                "02-29",
                "２０２６",
                "٠٢",
                "\u{200e}",
                "nonsense",
                "99999999999",
            ] {
                for limit in [0, 1, 200] {
                    let preview = Plan::preview_request(&input, query, limit).unwrap();
                    assert_eq!(preview.count, full.dates.len());
                    assert_eq!(preview.requires_confirmation, full.requires_confirmation());
                    assert_eq!(
                        preview.dates,
                        full.preview(query, limit),
                        "{start} {end} {weekday} {query}"
                    );
                }
            }
        }
    }
    for input in [
        request("bad", "12-31-9999", 5),
        request("02-01-2026", "01-01-2026", 0),
        request("01-01-2026", "12-31-2026", 0),
        request("01-01-2026", "12-31-2026", 8),
    ] {
        assert_eq!(
            Plan::preview_request(&input, "", 200).unwrap_err(),
            Plan::new(&input).unwrap_err()
        );
    }
}
