// SPDX-FileCopyrightText: Thomas Lothian
// SPDX-License-Identifier: GPL-3.0-or-later
//! Authoritative EWAF behavior. No presentation state or platform UI lives here.
use cap_std::{ambient_authority, fs::Dir};
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{
    io,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
use unicode_general_category::{get_general_category, GeneralCategory};
use unicode_normalization::{
    char::{decompose_canonical, is_combining_mark},
    UnicodeNormalization,
};

pub const PREVIEW_LIMIT: usize = 200;
pub const CONFIRM_THRESHOLD: usize = 250;
pub const PROGRESS_BATCH: usize = 25;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Error {
    pub code: String,
    pub message: String,
}
impl Error {
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
    pub fn invalid_date() -> Self {
        Self::new(
            "invalid_date",
            "Choose a valid date between the years 1 and 9999.",
        )
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CivilDate(NaiveDate);
impl CivilDate {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Self, Error> {
        if !(1..=9999).contains(&year) {
            return Err(Error::invalid_date());
        }
        NaiveDate::from_ymd_opt(year, month, day)
            .map(Self)
            .ok_or_else(Error::invalid_date)
    }
    pub fn parse(value: &str) -> Result<Self, Error> {
        let b = value.as_bytes();
        if b.len() != 10
            || b[2] != b'-'
            || b[5] != b'-'
            || !b[0].is_ascii_digit()
            || !b[1].is_ascii_digit()
            || !b[3].is_ascii_digit()
            || !b[4].is_ascii_digit()
            || !b[6].is_ascii_digit()
            || !b[7].is_ascii_digit()
            || !b[8].is_ascii_digit()
            || !b[9].is_ascii_digit()
        {
            return Err(Error::invalid_date());
        }
        let month = ((b[0] - b'0') as u32) * 10 + ((b[1] - b'0') as u32);
        let day = ((b[3] - b'0') as u32) * 10 + ((b[4] - b'0') as u32);
        let year = ((b[6] - b'0') as i32) * 1000
            + ((b[7] - b'0') as i32) * 100
            + ((b[8] - b'0') as i32) * 10
            + ((b[9] - b'0') as i32);
        Self::new(year, month, day)
    }
    pub fn from_ordinal(ordinal: i32) -> Result<Self, Error> {
        // Ordinal 1 is 0001-01-01, ordinal 3,652,059 is 9999-12-31.
        if !(1..=3_652_059).contains(&ordinal) {
            return Err(Error::invalid_date());
        }
        NaiveDate::from_num_days_from_ce_opt(ordinal)
            .map(Self)
            .ok_or_else(Error::invalid_date)
    }
    pub fn ordinal(self) -> i32 {
        self.0.num_days_from_ce()
    }
    pub fn year(self) -> i32 {
        self.0.year()
    }
    pub fn month(self) -> u32 {
        self.0.month()
    }
    pub fn day(self) -> u32 {
        self.0.day()
    }
    /// Persisted compatibility numbering: Sunday=1, Monday=2, … Saturday=7.
    pub fn weekday(self) -> u32 {
        self.0.weekday().number_from_sunday()
    }
    #[inline]
    pub fn format_ascii(self) -> [u8; 10] {
        const DIGITS_LUT: &[u8; 200] = b"\
00010203040506070809\
10111213141516171819\
20212223242526272829\
30313233343536373839\
40414243444546474849\
50515253545556575859\
60616263646566676869\
70717273747576777879\
80818283848586878889\
90919293949596979899";
        let m = (self.month() as usize) * 2;
        let d = (self.day() as usize) * 2;
        let y = self.year() as usize;
        let y_hi = (y / 100) * 2;
        let y_lo = (y % 100) * 2;
        [
            DIGITS_LUT[m],
            DIGITS_LUT[m + 1],
            b'-',
            DIGITS_LUT[d],
            DIGITS_LUT[d + 1],
            b'-',
            DIGITS_LUT[y_hi],
            DIGITS_LUT[y_hi + 1],
            DIGITS_LUT[y_lo],
            DIGITS_LUT[y_lo + 1],
        ]
    }
    #[inline]
    pub fn name(self) -> String {
        let buf = self.format_ascii();
        // SAFETY: format_ascii produces only ASCII digits '0'..='9' and '-'
        unsafe { String::from_utf8_unchecked(buf.to_vec()) }
    }
    pub fn adding(self, days: i32) -> Option<Self> {
        let abs_days = (days as i64).unsigned_abs();
        let date = if days >= 0 {
            self.0.checked_add_days(chrono::Days::new(abs_days))?
        } else {
            self.0.checked_sub_days(chrono::Days::new(abs_days))?
        };
        if !(1..=9999).contains(&date.year()) {
            return None;
        }
        Some(Self(date))
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PlanRequest {
    pub start: String,
    pub end: String,
    pub weekday: u32,
}
#[derive(Debug, Clone)]
pub struct Plan {
    pub dates: Vec<CivilDate>,
}
impl Plan {
    pub fn new(request: &PlanRequest) -> Result<Self, Error> {
        let (first, count) = validated_range(request)?;
        let mut dates = Vec::with_capacity(count);
        let mut current = first;
        for _ in 0..count {
            dates.push(current);
            let Some(next) = current.0.checked_add_days(chrono::Days::new(7)) else {
                break;
            };
            if next.year() > 9999 {
                break;
            }
            current = CivilDate(next);
        }
        Ok(Self { dates })
    }
    /// Count and filter an input range without materializing all planned dates.
    /// Creation still uses a complete Plan; this path is for bounded previews.
    pub fn preview_request(
        request: &PlanRequest,
        search: &str,
        limit: usize,
    ) -> Result<PlanPreview, Error> {
        let (first, count) = validated_range(request)?;
        Ok(PlanPreview {
            count,
            requires_confirmation: count > CONFIRM_THRESHOLD,
            dates: preview_dates(
                range_dates(first, count),
                count,
                search,
                limit,
                |target| {
                    // A validated weekly range contains at most one match for an exact date.
                    let offset = target.ordinal() - first.ordinal();
                    if offset >= 0 && offset % 7 == 0 && ((offset / 7) as usize) < count {
                        vec![target.name()]
                    } else {
                        Vec::new()
                    }
                },
                |search| preview_year(first, count, search, limit),
            ),
        })
    }
    pub fn requires_confirmation(&self) -> bool {
        self.dates.len() > CONFIRM_THRESHOLD
    }
    pub fn preview(&self, search: &str, limit: usize) -> Vec<String> {
        let dates = self.dates.iter().copied();
        preview_dates(
            dates.clone(),
            self.dates.len(),
            search,
            limit,
            |target| {
                dates
                    .filter(|date| *date == target)
                    .take(limit)
                    .map(CivilDate::name)
                    .collect()
            },
            |_| None,
        )
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlanPreview {
    pub count: usize,
    pub requires_confirmation: bool,
    pub dates: Vec<String>,
}

fn validated_range(request: &PlanRequest) -> Result<(CivilDate, usize), Error> {
    let start = CivilDate::parse(&request.start)?;
    let end = CivilDate::parse(&request.end)?;
    if start > end {
        return Err(Error::new(
            "reversed_range",
            "The end date must be on or after the start date.",
        ));
    }
    if !(1..=7).contains(&request.weekday) {
        return Err(Error::new(
            "invalid_weekday",
            "Choose a weekday from Sunday (1) through Saturday (7).",
        ));
    }
    let delta = ((request.weekday + 7 - start.weekday()) % 7) as i32;
    let Some(first) = start.adding(delta).filter(|first| *first <= end) else {
        return Ok((start, 0));
    };
    let count = ((end.ordinal() - first.ordinal()) / 7 + 1) as usize;
    Ok((first, count))
}

fn range_dates(first: CivilDate, count: usize) -> impl Iterator<Item = CivilDate> {
    (0..count).scan(Some(first), |next, _| {
        let date = (*next)?;
        *next = date.adding(7);
        Some(date)
    })
}

// A run of four ASCII digits can only match the year in MM-DD-YYYY.
fn preview_year(first: CivilDate, count: usize, search: &str, limit: usize) -> Option<Vec<String>> {
    if search.len() != 4 || !search.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year = search.parse::<i32>().ok()?;
    if year == 0 || count == 0 {
        return Some(Vec::new());
    }
    let first_ordinal = first.ordinal();
    let jan_1 = CivilDate::new(year, 1, 1).ok()?.ordinal();
    let dec_31 = CivilDate::new(year, 12, 31).ok()?.ordinal();
    if dec_31 < first_ordinal {
        return Some(Vec::new());
    }
    let begin = ((jan_1 - first_ordinal).max(0) as usize).div_ceil(7);
    let end = count.min(((dec_31 - first_ordinal) / 7 + 1) as usize);
    if begin >= end {
        return Some(Vec::new());
    }
    let first_in_year = first.adding((begin * 7) as i32)?;
    Some(
        range_dates(first_in_year, (end - begin).min(limit))
            .map(CivilDate::name)
            .collect(),
    )
}

fn preview_dates(
    dates: impl Iterator<Item = CivilDate>,
    count: usize,
    search: &str,
    limit: usize,
    exact_matches: impl FnOnce(CivilDate) -> Vec<String>,
    year_matches: impl FnOnce(&str) -> Option<Vec<String>>,
) -> Vec<String> {
    if limit == 0 {
        return Vec::new();
    }
    // Foundation's width-insensitive search is useful for full-width keyboard input.
    let original_search = search;
    let mut normalized = [0; 10];
    let Some(search) = normalize_search(search, &mut normalized) else {
        return Vec::new();
    };
    if !original_search.is_empty() && search.is_empty() {
        return Vec::new();
    }
    if let Some(results) = year_matches(search) {
        return results;
    }
    let search_bytes = search.as_bytes();
    let n = search_bytes.len();
    if n == 10 {
        return CivilDate::parse(search).map_or_else(|_| Vec::new(), exact_matches);
    }
    if n > 10 {
        return Vec::new();
    }
    if search_bytes
        .iter()
        .any(|&b| !b.is_ascii_digit() && b != b'-')
    {
        return Vec::new();
    }
    if search_bytes.is_empty() {
        return dates.take(limit).map(|d| d.name()).collect();
    }
    // Only compare offsets that fit the fixed digit/hyphen layout of MM-DD-YYYY.
    let mut offsets = [0; 10];
    let mut offset_count = 0;
    for offset in 0..=10 - n {
        if search_bytes
            .iter()
            .enumerate()
            .all(|(i, &b)| (b == b'-') == matches!(offset + i, 2 | 5))
        {
            offsets[offset_count] = offset;
            offset_count += 1;
        }
    }
    let offsets = &offsets[..offset_count];
    if offsets.is_empty() {
        return Vec::new();
    }
    let first = search_bytes[0];
    let mut results = Vec::with_capacity(limit.min(count));
    for d in dates {
        let ascii = d.format_ascii();
        if offsets
            .iter()
            .any(|&i| ascii[i] == first && &ascii[i..i + n] == search_bytes)
        {
            results.push(unsafe { String::from_utf8_unchecked(ascii.to_vec()) });
            if results.len() == limit {
                break;
            }
        }
    }
    results
}

/// Date names contain only digits and hyphens. Match Foundation's useful
/// localized-search behavior without treating superscript/circled numbers as digits.
fn normalize_search<'a>(value: &'a str, normalized: &'a mut [u8; 10]) -> Option<&'a str> {
    if value.len() <= 10 && value.is_ascii() {
        return Some(value);
    }
    let mut len = 0;
    for scalar in value.chars() {
        let mut invalid = false;
        // Canonical reordering is unnecessary: we discard combining marks
        // and only retain ASCII digits and hyphens, all with combining class 0.
        decompose_canonical(scalar, |c| {
            if invalid || is_combining_mark(c) {
                return;
            }
            let category = get_general_category(c);
            if category == GeneralCategory::Format {
                return;
            }
            let byte = if c.is_ascii_digit() || c == '-' {
                c as u8
            } else if category == GeneralCategory::DecimalNumber {
                // Keep styled mathematical digits distinct from localized digits.
                let mut utf8 = [0; 4];
                if !('０'..='９').contains(&c)
                    && !c.encode_utf8(&mut utf8).nfkc().eq(std::iter::once(c))
                {
                    invalid = true;
                    return;
                }
                let mut first = c as u32;
                while first > 0
                    && char::from_u32(first - 1)
                        .is_some_and(|p| get_general_category(p) == GeneralCategory::DecimalNumber)
                {
                    first -= 1;
                }
                b'0' + (((c as u32) - first) % 10) as u8
            } else if c == '－' {
                b'-'
            } else {
                invalid = true;
                return;
            };
            if let Some(slot) = normalized.get_mut(len) {
                *slot = byte;
                len += 1;
            } else {
                invalid = true;
            }
        });
        if invalid {
            return None;
        }
    }
    std::str::from_utf8(&normalized[..len]).ok()
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreationResult {
    pub created: usize,
    pub existing: usize,
    pub cancelled: bool,
    pub failed_name: Option<String>,
    pub failure_reason: Option<String>,
    pub error_code: Option<String>,
    pub done: bool,
}
impl CreationResult {
    pub fn processed(&self) -> usize {
        self.created + self.existing
    }
}

/// Owns the open destination for the entire operation, even if its path is renamed.
/// Each step is bounded. Native executors run steps off the UI thread and may cancel
/// between steps; committed directories are preserved and retries are idempotent.
pub struct Creation {
    cancellation: Arc<AtomicBool>,
    destination: Dir,
    plan: Plan,
    result: CreationResult,
}
impl Creation {
    pub fn begin(plan: Plan, destination: &Path) -> Result<Self, Error> {
        let destination =
            Dir::open_ambient_dir(destination, ambient_authority()).map_err(|error| match error.kind() {
                io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => Error::new(
                    "permission_denied",
                    "The destination does not allow access. Check its permissions or choose another folder.",
                ),
                _ => Error::new(
                    "destination_unavailable",
                    "The destination is unavailable. Choose an existing folder you can write to.",
                ),
            })?;
        Ok(Self {
            cancellation: Arc::new(AtomicBool::new(false)),
            destination,
            plan,
            result: CreationResult::default(),
        })
    }
    pub fn cancellation(&self) -> Arc<AtomicBool> {
        self.cancellation.clone()
    }
    pub fn step(&mut self, cancelled: bool) -> CreationResult {
        if self.result.done {
            return self.result.clone();
        }
        if cancelled {
            self.cancellation.store(true, Ordering::Relaxed);
        }
        if self.cancellation.load(Ordering::Relaxed) {
            self.result.cancelled = true;
            self.result.done = true;
            return self.result.clone();
        }
        for _ in 0..PROGRESS_BATCH {
            if self.cancellation.load(Ordering::Relaxed) {
                self.result.cancelled = true;
                self.result.done = true;
                break;
            }
            let Some(date) = self.plan.dates.get(self.result.processed()) else {
                break;
            };
            let ascii = date.format_ascii();
            // SAFETY: format_ascii produces only ASCII digits '0'..='9' and '-'
            let name_str = unsafe { std::str::from_utf8_unchecked(&ascii) };
            match self.destination.create_dir(name_str) {
                Ok(()) => self.result.created += 1,
                Err(e)
                    if e.kind() == io::ErrorKind::AlreadyExists
                        && self
                            .destination
                            .symlink_metadata(name_str)
                            .is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()) =>
                {
                    self.result.existing += 1
                }
                Err(e) => {
                    let name = name_str.to_string();
                    let (code, reason) = match e.kind() {
                        io::ErrorKind::AlreadyExists => ("conflict", "a file or symbolic link already uses this name. Move it or choose another destination, then retry."),
                        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => ("permission_denied", "the destination does not allow changes. Check its permissions or choose another folder."),
                        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => ("storage_full", "the drive is full. Free some space, then retry."),
                        _ => ("io_failure", "the folder could not be created. Check that the drive is connected and writable, then retry."),
                    };
                    self.result.failure_reason = Some(format!("Stopped at {name}: {reason}"));
                    self.result.failed_name = Some(name);
                    self.result.error_code = Some(code.into());
                    self.result.done = true;
                    break;
                }
            }
        }
        if self.result.processed() == self.plan.dates.len() {
            self.result.done = true;
        }
        self.result.clone()
    }
}
