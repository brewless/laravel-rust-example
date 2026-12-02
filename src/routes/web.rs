use laravel::prelude::*;

use laravel::http::middleware::PreventRequestForgery;
use laravel::session::StartSession;

use crate::http::handlers::{hello, welcome};
use crate::http::middleware::HandleInertiaRequests;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // Public and the same for everybody, so the edge may keep it: without a session it sets no
    // cookie, and without Inertia's middleware it does not vary on `X-Inertia`.
    route
        .get("/hello", hello::show)
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>()
        .without_middleware::<HandleInertiaRequests>();

    route.fallback(async || laravel::abort(404));
}
