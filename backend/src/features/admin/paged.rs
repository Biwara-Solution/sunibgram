use crate::platform::http::Page;
use serde::Serialize;

/// One page of a list that admins work through.
#[derive(Serialize)]
pub struct Paged<T> {
    data: Vec<T>,
    meta: Meta,
}

#[derive(Serialize)]
struct Meta {
    total: i64,
    page: i64,
    limit: i64,
}

impl<T> Paged<T> {
    pub fn new(data: Vec<T>, total: i64, page: &Page) -> Self {
        Self { data, meta: Meta { total, page: page.page, limit: page.limit } }
    }
}
