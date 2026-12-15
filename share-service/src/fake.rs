//! The stand-in of the runtime for the unit tests: a bucket in memory that
//! can fail, rate limits that count exactly (14b, "Tests", 3), assets in
//! memory, a fixed random source, and a log that the test reads (14f).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use crate::platform::{Asset, Incoming, Limit, Listing, Meta, Platform};

/// Runs a future of the stand-in to its end: each of its futures is
/// ready at once.
pub fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

/// The stand-in platform.
#[derive(Default)]
pub struct Fake {
    pub objects: RefCell<BTreeMap<String, (Meta, Vec<u8>)>>,
    pub assets: RefCell<BTreeMap<String, Vec<u8>>>,
    /// The keys given to each binding, in order.
    pub limited: RefCell<Vec<(Limit, String)>>,
    /// The limit of a binding in one minute; none: no limit.
    pub limits: RefCell<BTreeMap<&'static str, usize>>,
    /// Each call of the bucket fails with this text.
    pub failing: RefCell<Option<String>>,
    pub log: RefCell<Vec<String>>,
    pub calls: Cell<usize>,
    pub next_random: Cell<u8>,
    /// The size of a page of `list`.
    pub page: Cell<usize>,
}

impl Fake {
    pub fn new() -> Fake {
        let fake = Fake::default();
        fake.page.set(1000);
        fake
    }

    /// A view of a version in the assets.
    pub fn with_view(self, version: &str) -> Fake {
        for file in ["view.html", "ground.js", "view.css", "view.js"] {
            self.assets.borrow_mut().insert(
                format!("/v/{version}/{file}"),
                format!("{version} {file}").into_bytes(),
            );
        }
        self
    }

    fn bucket_call(&self) -> Result<(), String> {
        self.calls.set(self.calls.get() + 1);
        match &*self.failing.borrow() {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }
}

impl Platform for Fake {
    async fn put(&self, key: &str, body: Vec<u8>, meta: &Meta) -> Result<(), String> {
        self.bucket_call()?;
        self.objects
            .borrow_mut()
            .insert(key.to_owned(), (meta.clone(), body));
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Option<(Meta, Vec<u8>)>, String> {
        self.bucket_call()?;
        Ok(self.objects.borrow().get(key).cloned())
    }

    async fn head(&self, key: &str) -> Result<Option<Meta>, String> {
        self.bucket_call()?;
        Ok(self.objects.borrow().get(key).map(|(meta, _)| meta.clone()))
    }

    async fn delete(&self, key: &str) -> Result<(), String> {
        self.bucket_call()?;
        self.objects.borrow_mut().remove(key);
        Ok(())
    }

    async fn list(&self, cursor: Option<String>) -> Result<Listing, String> {
        self.bucket_call()?;
        let objects = self.objects.borrow();
        let items: Vec<(String, Meta)> = objects
            .iter()
            .filter(|(key, _)| key.starts_with("shares/"))
            .filter(|(key, _)| cursor.as_ref().is_none_or(|after| *key > after))
            .take(self.page.get())
            .map(|(key, (meta, _))| (key.clone(), meta.clone()))
            .collect();
        let last = items.last().map(|(key, _)| key.clone());
        let more = last.as_ref().is_some_and(|last| {
            objects
                .keys()
                .any(|key| key.starts_with("shares/") && key > last)
        });
        Ok(Listing {
            items,
            cursor: if more { last } else { None },
        })
    }

    async fn delete_many(&self, keys: Vec<String>) -> Result<(), String> {
        self.bucket_call()?;
        assert!(keys.len() <= 1000, "a delete call has at most 1000 keys");
        for key in keys {
            self.objects.borrow_mut().remove(&key);
        }
        Ok(())
    }

    async fn limit(&self, limit: Limit, key: &str) -> Result<bool, String> {
        let mut limited = self.limited.borrow_mut();
        limited.push((limit, key.to_owned()));
        let count = limited
            .iter()
            .filter(|(l, k)| *l == limit && k == key)
            .count();
        Ok(self
            .limits
            .borrow()
            .get(limit.binding())
            .is_none_or(|&most| count <= most))
    }

    async fn asset(&self, path: &str) -> Result<Option<Asset>, String> {
        Ok(self.assets.borrow().get(path).map(|bytes| Asset {
            bytes: bytes.clone(),
        }))
    }

    fn random(&self) -> Result<[u8; 16], String> {
        let next = self.next_random.get();
        self.next_random.set(next.wrapping_add(1));
        Ok([next; 16])
    }

    fn log(&self, line: &str) {
        self.log.borrow_mut().push(line.to_owned());
    }
}

/// A request of the tests.
pub struct Sent {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
}

impl Sent {
    pub fn new(method: &str, path: &str) -> Sent {
        Sent {
            method: method.to_owned(),
            path: path.to_owned(),
            headers: Vec::new(),
            body: None,
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Sent {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    /// A body, with its `Content-Length`.
    pub fn body(self, body: Vec<u8>) -> Sent {
        let length = body.len().to_string();
        let mut sent = self.header("Content-Length", &length);
        sent.body = Some(body);
        sent
    }
}

impl Incoming for Sent {
    fn method(&self) -> &str {
        &self.method
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn origin(&self) -> &str {
        "https://share.example"
    }

    fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    }

    async fn body(&mut self) -> Result<Vec<u8>, String> {
        self.body.take().ok_or_else(|| "no body".to_owned())
    }
}
