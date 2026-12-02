# Laravel for Rust on Brewless: an example

A small [Laravel for Rust](https://laravel.com/rust/docs) application, set up to run on
[Brewless](https://brewless.eu): serverless in your own Scaleway project, behind bunny.net.
It is the framework's starter application with three changes:

- `Cargo.toml` depends on [`brewless-laravel`](https://crates.io/crates/brewless-laravel).
- `src/app.rs` registers `brewless_laravel::BrewlessServiceProvider`, and `src/main.rs` starts
  with `brewless_laravel::run(app::configure())`.
- `brewless.yml` names the framework, the release command and one production environment.

`/hello` is a public page without a session, which the edge keeps; `/` is the starter's own page.

## Deploy it

[![Deploy to Brewless](https://brewless.eu/img/deploy-to-brewless.svg)](https://brewless.eu/deploy?repository=github.com/brewless/laravel-rust-example)

Or from a clone, with the [command line client](https://docs.brewless.eu/cli/commands):

```bash
brewless init
brewless deploy production
```

A first build compiles the framework and takes several minutes; later builds use a cache.
See [Laravel for Rust on Brewless](https://docs.brewless.eu/getting-started/laravel-for-rust).

## Locally

It needs a `.env` as the framework's own starter has one; see its
[installation guide](https://laravel.com/rust/docs/installation).

## Licence

MIT, see [LICENSE.md](LICENSE.md). The starter application is by Laravel Holdings Inc.
Brewless is not affiliated with Laravel; Laravel is a trademark of Laravel Holdings Inc.
