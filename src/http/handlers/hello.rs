use laravel::db;

/// A public page for the edge: no session, no cookie, one value from the database.
///
/// The same for every visitor, so `brewless-laravel` lets the edge keep it. Nothing of the request
/// is printed: what one visitor sent would be served to the next.
pub async fn show() -> laravel::Result<String> {
    let users = db::table("users").count().await?;

    Ok(format!(
        "Hello from Laravel for Rust {}, on Brewless.\nusers in the database: {users}\n",
        laravel::VERSION,
    ))
}
