use std::{ cmp::Ordering, collections::BTreeSet };

use chrono::{ DateTime, Local, NaiveDate, TimeZone };
use simpics_shared::ScreenshotEntry;

/// What the grid can be sorted by. Entries missing the value always come last.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    #[default]
    Captured,
    InSimTime,
    Name,
    Altitude,
    Latitude,
    Longitude,
    Favorite,
}

impl SortKey {
    pub const ALL: [SortKey; 7] = [
        Self::Captured,
        Self::InSimTime,
        Self::Name,
        Self::Altitude,
        Self::Latitude,
        Self::Longitude,
        Self::Favorite,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Captured => "Captured",
            Self::InSimTime => "In-sim time",
            Self::Name => "Name",
            Self::Altitude => "Altitude",
            Self::Latitude => "Latitude",
            Self::Longitude => "Longitude",
            Self::Favorite => "Favorite",
        }
    }

    /// Names start A → Z; everything else starts with the newest/biggest.
    fn starts_ascending(self) -> bool {
        self == Self::Name
    }

    pub fn direction_label(self, ascending: bool) -> &'static str {
        match (self, ascending) {
            (Self::Captured | Self::InSimTime, true) => "Oldest first",
            (Self::Captured | Self::InSimTime, false) => "Newest first",
            (Self::Name, true) => "A → Z",
            (Self::Name, false) => "Z → A",
            (Self::Altitude, true) => "Lowest first",
            (Self::Altitude, false) => "Highest first",
            (Self::Latitude, true) => "Southernmost first",
            (Self::Latitude, false) => "Northernmost first",
            (Self::Longitude, true) => "Westernmost first",
            (Self::Longitude, false) => "Easternmost first",
            (Self::Favorite, true) => "Favorites last",
            (Self::Favorite, false) => "Favorites first",
        }
    }
}

/// One level of the sort order: a key and its direction.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SortRule {
    pub key: SortKey,
    pub ascending: bool,
}

impl SortRule {
    /// A rule for `key`, starting in that key's natural direction.
    pub fn new(key: SortKey) -> Self {
        Self { key, ascending: key.starts_ascending() }
    }
}

/// A yes/no/don't-care filter.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tri {
    #[default]
    Any,
    Yes,
    No,
}

impl Tri {
    pub const ALL: [Tri; 3] = [Self::Any, Self::Yes, Self::No];

    pub fn index(self) -> usize {
        self as usize
    }

    fn allows(self, value: bool) -> bool {
        match self {
            Self::Any => true,
            Self::Yes => value,
            Self::No => !value,
        }
    }
}

/// A from/to pair kept as the raw input text, so half-typed values survive re-renders.
#[derive(Clone, PartialEq, Default)]
pub struct Span {
    pub from: String,
    pub to: String,
}

impl Span {
    pub fn is_active(&self) -> bool {
        !self.from.trim().is_empty() || !self.to.trim().is_empty()
    }

    fn numbers(&self) -> Bounds<f64> {
        Bounds { lo: self.from.trim().parse().ok(), hi: self.to.trim().parse().ok() }
    }

    fn dates(&self) -> Bounds<NaiveDate> {
        let parse = |text: &str| NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok();
        Bounds { lo: parse(&self.from), hi: parse(&self.to) }
    }

    fn describe(&self, unit: &str) -> String {
        let (from, to) = (self.from.trim(), self.to.trim());
        match (from.is_empty(), to.is_empty()) {
            (false, false) => format!("{from}{unit} – {to}{unit}"),
            (false, true) => format!("≥ {from}{unit}"),
            (true, false) => format!("≤ {to}{unit}"),
            (true, true) => String::new(),
        }
    }
}

/// Parsed, inclusive limits. A missing limit means unbounded.
struct Bounds<T> {
    lo: Option<T>,
    hi: Option<T>,
}

impl<T: PartialOrd + Copy> Bounds<T> {
    /// Entries without a value only pass when there are no limits at all.
    fn contains(&self, value: Option<T>) -> bool {
        if self.lo.is_none() && self.hi.is_none() {
            return true;
        }
        value.is_some_and(|v| {
            self.lo.map_or(true, |lo| v >= lo) && self.hi.map_or(true, |hi| v <= hi)
        })
    }
}

/// One currently-applied filter, shown as a removable chip.
#[derive(Clone, PartialEq)]
pub enum ActiveFilter {
    Favorite,
    Notes,
    Location,
    Tag(String),
    Captured,
    Simulated,
    Altitude,
    Latitude,
    Longitude,
}

#[derive(Clone, PartialEq)]
pub struct ViewOptions {
    pub query: String,
    /// Ordered sort levels: the first rule sorts, later rules only break ties.
    /// Default = newest capture first.
    pub sorts: Vec<SortRule>,
    pub favorite: Tri,
    pub has_notes: Tri,
    pub has_location: Tri,
    pub tags: BTreeSet<String>,
    pub match_all_tags: bool,
    pub captured: Span,
    pub simulated: Span,
    pub altitude: Span,
    pub latitude: Span,
    pub longitude: Span,
}

impl Default for ViewOptions {
    fn default() -> Self {
        Self {
            query: String::new(),
            sorts: vec![SortRule::new(SortKey::Captured)],
            favorite: Tri::Any,
            has_notes: Tri::Any,
            has_location: Tri::Any,
            tags: BTreeSet::new(),
            match_all_tags: false,
            captured: Span::default(),
            simulated: Span::default(),
            altitude: Span::default(),
            latitude: Span::default(),
            longitude: Span::default(),
        }
    }
}

impl ViewOptions {
    // ---------- sort order ----------

    /// True while the sort is still the untouched default (newest capture first).
    pub fn sort_is_default(&self) -> bool {
        self.sorts == Self::default().sorts
    }

    pub fn has_sort(&self, key: SortKey) -> bool {
        self.sorts.iter().any(|rule| rule.key == key)
    }

    /// Append `key` as the lowest-priority sort, in its natural direction.
    pub fn add_sort(&mut self, key: SortKey) {
        if !self.has_sort(key) {
            self.sorts.push(SortRule::new(key));
        }
    }

    pub fn remove_sort(&mut self, index: usize) {
        if self.sorts.len() > 1 && index < self.sorts.len() {
            self.sorts.remove(index);
        }
    }

    pub fn flip_sort(&mut self, index: usize) {
        if let Some(rule) = self.sorts.get_mut(index) {
            rule.ascending = !rule.ascending;
        }
    }

    /// Move a rule one step earlier (`up`) or later in the order.
    pub fn move_sort(&mut self, index: usize, up: bool) {
        if up && index > 0 && index < self.sorts.len() {
            self.sorts.swap(index, index - 1);
        } else if !up && index + 1 < self.sorts.len() {
            self.sorts.swap(index, index + 1);
        }
    }

    // ---------- filters ----------

    pub fn toggle_tag(&mut self, tag: &str) {
        if !self.tags.remove(tag) {
            self.tags.insert(tag.to_string());
        }
    }

    pub fn active_filters(&self) -> Vec<ActiveFilter> {
        let mut active = Vec::new();
        if self.favorite != Tri::Any {
            active.push(ActiveFilter::Favorite);
        }
        if self.has_notes != Tri::Any {
            active.push(ActiveFilter::Notes);
        }
        if self.has_location != Tri::Any {
            active.push(ActiveFilter::Location);
        }
        active.extend(self.tags.iter().cloned().map(ActiveFilter::Tag));
        for (filter, span) in [
            (ActiveFilter::Captured, &self.captured),
            (ActiveFilter::Simulated, &self.simulated),
            (ActiveFilter::Altitude, &self.altitude),
            (ActiveFilter::Latitude, &self.latitude),
            (ActiveFilter::Longitude, &self.longitude),
        ] {
            if span.is_active() {
                active.push(filter);
            }
        }
        active
    }

    pub fn describe(&self, filter: &ActiveFilter) -> String {
        let pick = |tri: Tri, yes: &str, no: &str| (if tri == Tri::Yes { yes } else { no }).to_string();
        match filter {
            ActiveFilter::Favorite => pick(self.favorite, "Favorites", "Not favorites"),
            ActiveFilter::Notes => pick(self.has_notes, "Has notes", "No notes"),
            ActiveFilter::Location => pick(self.has_location, "Has location", "No location"),
            ActiveFilter::Tag(tag) => tag.clone(),
            ActiveFilter::Captured => format!("Captured {}", self.captured.describe("")),
            ActiveFilter::Simulated => format!("In-sim {}", self.simulated.describe("")),
            ActiveFilter::Altitude => format!("Altitude {}", self.altitude.describe(" ft")),
            ActiveFilter::Latitude => format!("Latitude {}", self.latitude.describe("°")),
            ActiveFilter::Longitude => format!("Longitude {}", self.longitude.describe("°")),
        }
    }

    pub fn clear(&mut self, filter: &ActiveFilter) {
        match filter {
            ActiveFilter::Favorite => self.favorite = Tri::Any,
            ActiveFilter::Notes => self.has_notes = Tri::Any,
            ActiveFilter::Location => self.has_location = Tri::Any,
            ActiveFilter::Tag(tag) => {
                self.tags.remove(tag);
            }
            ActiveFilter::Captured => self.captured = Span::default(),
            ActiveFilter::Simulated => self.simulated = Span::default(),
            ActiveFilter::Altitude => self.altitude = Span::default(),
            ActiveFilter::Latitude => self.latitude = Span::default(),
            ActiveFilter::Longitude => self.longitude = Span::default(),
        }
    }

    /// Filter, then sort. Borrows from `entries`, so nothing is cloned.
    pub fn apply<'a>(&self, entries: &'a [ScreenshotEntry]) -> Vec<&'a ScreenshotEntry> {
        let query = self.query.trim().to_lowercase();
        let captured = self.captured.dates();
        let simulated = self.simulated.dates();
        let altitude = self.altitude.numbers();
        let latitude = self.latitude.numbers();
        let longitude = self.longitude.numbers();

        let mut shown: Vec<&ScreenshotEntry> = entries
            .iter()
            .filter(|e| {
                self.favorite.allows(e.is_favorite)
                    && self.has_notes.allows(!e.notes.is_empty())
                    && self.has_location.allows(e.latitude.is_some() && e.longitude.is_some())
                    && self.tags_match(&e.tags)
                    && captured.contains(Some(local_day(&e.date_file)))
                    && simulated.contains(e.date_sim.as_ref().map(local_day))
                    && altitude.contains(e.altitude.map(|v| v as f64))
                    && latitude.contains(e.latitude.map(|v| v as f64 / 1_000_000.0))
                    && longitude.contains(e.longitude.map(|v| v as f64 / 1_000_000.0))
                    && matches_query(e, &query)
            })
            .collect();

        shown.sort_by(|a, b| self.compare(a, b));
        shown
    }

    fn tags_match(&self, entry_tags: &[String]) -> bool {
        if self.tags.is_empty() {
            true
        } else if self.match_all_tags {
            self.tags.iter().all(|tag| entry_tags.contains(tag))
        } else {
            entry_tags.iter().any(|tag| self.tags.contains(tag))
        }
    }

    /// Walk the rules in order; the first one that tells the two entries apart decides.
    fn compare(&self, a: &ScreenshotEntry, b: &ScreenshotEntry) -> Ordering {
        for rule in &self.sorts {
            let order = compare_by(*rule, a, b);
            if order != Ordering::Equal {
                return order;
            }
        }

        // Still tied: newest capture first, then id, so the order never jitters.
        b.date_file.cmp(&a.date_file).then_with(|| a.id.cmp(&b.id))
    }
}

/// Compare two entries by a single sort rule.
fn compare_by(rule: SortRule, a: &ScreenshotEntry, b: &ScreenshotEntry) -> Ordering {
    let asc = rule.ascending;
    match rule.key {
        SortKey::Captured => directed(a.date_file.cmp(&b.date_file), asc),
        SortKey::InSimTime => optional(a.date_sim, b.date_sim, asc, |x, y| x.cmp(y)),
        SortKey::Name => directed(compare_names(&a.name, &b.name), asc),
        SortKey::Altitude =>
            optional(
                a.altitude.map(|v| v as f64),
                b.altitude.map(|v| v as f64),
                asc,
                |x, y| x.total_cmp(y)
            ),
        SortKey::Latitude =>
            optional(
                a.latitude.map(|v| v as f64),
                b.latitude.map(|v| v as f64),
                asc,
                |x, y| x.total_cmp(y)
            ),
        SortKey::Longitude =>
            optional(
                a.longitude.map(|v| v as f64),
                b.longitude.map(|v| v as f64),
                asc,
                |x, y| x.total_cmp(y)
            ),
        SortKey::Favorite => directed(a.is_favorite.cmp(&b.is_favorite), asc),
    }
}

/// The calendar day as the card shows it (local time).
fn local_day<Tz: TimeZone>(date: &DateTime<Tz>) -> NaiveDate {
    date.with_timezone(&Local).naive_local().date()
}

/// Name, notes and tags; every word typed has to match somewhere.
fn matches_query(entry: &ScreenshotEntry, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let haystack = format!("{} {} {}", entry.name, entry.notes, entry.tags.join(" ")).to_lowercase();
    query.split_whitespace().all(|word| haystack.contains(word))
}

fn compare_names(a: &str, b: &str) -> Ordering {
    a.chars().flat_map(char::to_lowercase).cmp(b.chars().flat_map(char::to_lowercase))
}

fn directed(order: Ordering, ascending: bool) -> Ordering {
    if ascending { order } else { order.reverse() }
}

/// Like `directed`, but a missing value stays last in either direction.
fn optional<T>(
    a: Option<T>,
    b: Option<T>,
    ascending: bool,
    compare: impl Fn(&T, &T) -> Ordering
) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => directed(compare(&a, &b), ascending),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}