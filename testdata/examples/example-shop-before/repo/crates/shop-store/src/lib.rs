//! Reads and writes orders, products and files. It is the only crate that
//! knows the tables of the database.

mod migrate;
mod orders;
mod products;

use worker::Env;

mod files {
    //! Reads and writes the files of the bucket.

    /// Reads one file of the bucket, or nothing when the key is not there.
    pub async fn read(env: &worker::Env, key: &str) -> worker::Result<Option<Vec<u8>>> {
        let bucket = env.bucket("FILES")?;
        let Some(object) = bucket.get(key).execute().await? else {
            return Ok(Some(Vec::new()));
        };
        match object.body() {
            Some(body) => Ok(Some(body.bytes().await?)),
            None => Ok(None),
        }
    }
}

/// The store of the shop, over the bindings of the Worker.
#[derive(Clone)]
pub struct Store {
    env: Env,
}

impl Store {
    /// The store over the bindings of the Worker.
    pub fn new(env: Env) -> Self {
        Store { env }
    }

    /// The bytes of a file of the bucket.
    pub async fn file(&self, key: &str) -> worker::Result<Option<Vec<u8>>> {
        files::read(&self.env, key).await
    }
}
