//! An in-memory Grand Comics Database API v2 for tests.
//!
//! Folio's GCD client asks v2 list routes with filters (`series`,
//! `number`, `variant_of`, `barcode`, `search`, `year_began`, `page`), so a
//! canned body per route would have to repeat GCD's filtering in every
//! test. [`FakeGcd`] holds rows in the v2 wire shape and answers those
//! filters the way comics.org does: exact `number`, `search` ranked exact
//! → prefix → substring, `variant_of=false` = base issues only.
//!
//! `/api/` (v1) routes are not served, so they 404 like a retired v1.

use serde_json::{Value, json};
use std::collections::HashMap;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate, matchers::path_regex};

#[derive(Default, Clone)]
pub struct FakeGcd {
    series: Vec<Value>,
    issues: Vec<Value>,
    bonds: Vec<Value>,
    /// `"stories/9"` → record, for routes the fake has no model of.
    records: HashMap<String, Value>,
}

/// A `/series/` row.
pub fn series_row(id: u32, name: &str, year_began: i32, issue_count: usize) -> Value {
    json!({
        "id": id,
        "name": name,
        "sort_name": name,
        "year_began": year_began,
        "year_ended": null,
        "publisher": {"id": 78, "name": "Marvel"},
        "language": "en",
        "country": "us",
        "publishing_format": "ongoing series",
        "binding": "",
        "issue_count": issue_count,
        "keywords": [],
        "notes": "",
    })
}

/// An `/issues/` row. `key_date` is `YYYY-MM-DD`.
pub fn issue_row(series: &Value, id: u32, number: &str, key_date: &str) -> Value {
    json!({
        "id": id,
        "series": {"id": series["id"], "name": series["name"]},
        "number": number,
        "volume": "",
        "descriptor": number,
        "variant_name": "",
        "title": "",
        "publication_date": "",
        "key_date": key_date,
        "on_sale_date": key_date,
        "variant_of": null,
        "barcode": "",
        "isbn": "",
        "cover_url": null,
        "editing_credits": [],
        "keywords": [],
    })
}

impl FakeGcd {
    pub fn new() -> Self {
        Self::default()
    }

    /// A series with one base issue per `(number, key date)`, ids counting
    /// up from `id_base`.
    pub fn with_series(
        self,
        id: u32,
        name: &str,
        year_began: i32,
        issues: &[(String, String)],
        id_base: u32,
    ) -> Self {
        let row = series_row(id, name, year_began, issues.len());
        let rows = issues
            .iter()
            .enumerate()
            .map(|(i, (n, d))| issue_row(&row, id_base + i as u32, n, d))
            .collect();
        self.with_rows(row, rows)
    }

    /// Rows already in the v2 shape (recorded fixtures, variants, …).
    pub fn with_rows(mut self, series: Value, issues: Vec<Value>) -> Self {
        self.series.push(series);
        self.issues.extend(issues);
        self
    }

    pub fn with_bond(mut self, origin: u32, target: u32, bond_type: &str) -> Self {
        let side = |id: u32| {
            self.series
                .iter()
                .find(|s| s["id"] == id)
                .cloned()
                .unwrap_or_else(|| panic!("bond names unknown series {id}"))
        };
        let bond = json!({
            "id": origin * 10_000 + target,
            "origin": side(origin),
            "target": side(target),
            "bond_type": {"id": 1, "name": bond_type},
        });
        self.bonds.push(bond);
        self
    }

    /// Serve `body` at `/api/v2/<route>/` (`"stories/9"`), over the row the
    /// fake would otherwise answer with.
    pub fn with_record(mut self, route: &str, body: Value) -> Self {
        self.records.insert(route.to_owned(), body);
        self
    }

    pub async fn mount(self, server: &MockServer) {
        Mock::given(path_regex("^/api/v2/"))
            .respond_with(self)
            .mount(server)
            .await;
    }

    fn list(&self, collection: &str, q: &HashMap<String, String>) -> Option<Vec<Value>> {
        let get = |k: &str| q.get(k).map(String::as_str);
        let id_is = |v: &Value, want: Option<&str>| want.is_none_or(|w| id_eq(v, w));
        let text_is = |v: &Value, want: Option<&str>| want.is_none_or(|w| v.as_str() == Some(w));
        Some(match collection {
            "series" => {
                let term = get("search").unwrap_or_default().to_lowercase();
                let mut hits: Vec<(u8, &Value)> = self
                    .series
                    .iter()
                    .filter(|s| id_is(&s["year_began"], get("year_began")))
                    .filter_map(|s| {
                        let name = s["name"].as_str()?.to_lowercase();
                        let rank = match name {
                            n if n == term => 0,
                            n if n.starts_with(&term) => 1,
                            n if n.contains(&term) => 2,
                            _ => return None,
                        };
                        Some((rank, s))
                    })
                    .collect();
                hits.sort_by_key(|(rank, _)| *rank);
                hits.into_iter().map(|(_, s)| s.clone()).collect()
            }
            "issues" => self
                .issues
                .iter()
                .filter(|i| id_is(&i["series"]["id"], get("series")))
                .filter(|i| text_is(&i["number"], get("number")))
                .filter(|i| text_is(&i["barcode"], get("barcode")))
                .filter(|i| match get("variant_of") {
                    Some("false") => i["variant_of"].is_null(),
                    Some("true") => !i["variant_of"].is_null(),
                    _ => true,
                })
                .cloned()
                .collect(),
            "series-bonds" => self
                .bonds
                .iter()
                .filter(|b| id_is(&b["origin"]["id"], get("origin")))
                .filter(|b| id_is(&b["target"]["id"], get("target")))
                .cloned()
                .collect(),
            "reprints" => Vec::new(),
            _ => return None,
        })
    }

    fn record(&self, collection: &str, id: &str) -> Option<Value> {
        if let Some(r) = self.records.get(&format!("{collection}/{id}")) {
            return Some(r.clone());
        }
        let rows = match collection {
            "series" => &self.series,
            "issues" => &self.issues,
            _ => return None,
        };
        rows.iter().find(|r| id_eq(&r["id"], id)).cloned()
    }
}

/// A JSON number equals a query-string value.
fn id_eq(v: &Value, want: &str) -> bool {
    v.as_i64().is_some_and(|n| want.parse() == Ok(n))
}

impl Respond for FakeGcd {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        let q: HashMap<String, String> = req.url.query_pairs().into_owned().collect();
        let route = req.url.path().trim_start_matches("/api/v2/");
        let parts: Vec<&str> = route.split('/').filter(|s| !s.is_empty()).collect();
        let body = match parts.as_slice() {
            [collection] => self.list(collection, &q).map(|rows| {
                let num = |k: &str, d: usize| q.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
                let (page, size) = (num("page", 1), num("page_size", 50).min(200));
                let end = page * size;
                json!({
                    "count": rows.len(),
                    "next": (end < rows.len())
                        .then(|| format!("https://www.comics.org/api/v2/{collection}/?page={}", page + 1)),
                    "previous": null,
                    "results": rows.iter().skip(end - size).take(size).collect::<Vec<_>>(),
                })
            }),
            [collection, id] => self.record(collection, id),
            _ => None,
        };
        match body {
            Some(b) => ResponseTemplate::new(200).set_body_json(b),
            None => ResponseTemplate::new(404).set_body_json(json!({"detail": "Not found."})),
        }
    }
}

/// `path?query` of every v2 request the server got, in order.
pub async fn v2_requests(server: &MockServer) -> Vec<String> {
    server
        .received_requests()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| {
            let route = r.url.path().strip_prefix("/api/v2/")?.to_owned();
            Some(match r.url.query() {
                Some(q) => format!("{route}?{q}"),
                None => route,
            })
        })
        .collect()
}
