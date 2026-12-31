use crate::error::Error;

#[utoipa::path(get, path = "/totals")]
pub async fn by_day() -> Result<String, Error> {
    let all = prices::count() + routes::count() + stamps::count() + vans::count();
    Ok(all.to_string())
}
