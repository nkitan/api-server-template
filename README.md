# API Server Template

<p align="center"><img src="https://www.rust-lang.org/static/images/rust-logo-blk.svg" height="64" alt="API Server Template"></p>

Clean API server template using Axum 0.8 (Rust), with PostgreSQL via sqlx
and Keycloak authentication.

<p align="center">
    <a href="https://github.com/nkitan/api-server-template/blob/master/LICENSE"><img src="https://img.shields.io/badge/license-AGPL-blue.svg" alt="GNU-AGPL License"></a>
    <a href="https://github.com/nkitan/api-server-template/issues"><img src="https://img.shields.io/badge/contributions-welcome-ff69b4.svg" alt="Contributions Are Welcome"></a>
</p>

## Features

- High-performance REST API (Axum 0.8, Tokio)
- Shared config state (`ConfigState`) for database pool and HTTP client
- Environment-variable configuration via `AXUM.env`
- Automatically generated and served OpenAPI JSON (`/api.json`, via `aide`)
- Prometheus metrics endpoint (`/metrics`)
- Structured logging with daily-rotated log files in `logs/`

A list of upcoming / in-progress features can be found in the
[docs/TODO.md](docs/TODO.md) file.

## Requirements

1. PostgreSQL running in standalone / cluster mode with replication
2. Rust (edition 2021; a current stable toolchain)
3. Keycloak ~23.0.6
4. `sqlx-cli` (for running migrations)

## Quick start

```sh
git clone https://github.com/nkitan/api-server-template
cd api-server-template

# 1. Configure the server (PostgreSQL + Keycloak connection details)
cp AXUM.env.template AXUM.env
#    then edit AXUM.env

# 2. Configure sqlx-cli's DATABASE_URL to match AXUM.env
cp .env.example .env
#    then edit .env

# 3. Run the database migrations
sqlx migrate run

# 4. Run the server
cargo run
```

The API is then served at `http://localhost:3000` (the `HOSTNAME`/`PORT`
values from `AXUM.env`; `PORT=3000` in the template).

## Usage

Public routes (no token required):

```sh
curl http://localhost:3000/          # root route
curl http://localhost:3000/api.json  # generated OpenAPI document
curl http://localhost:3000/metrics   # Prometheus metrics
```

Authenticated routes go through Keycloak — obtain a token from the
configured realm (`KC_LOGIN_PATH`, see `POST /login`) and send it as a
bearer token:

```sh
curl -X POST http://localhost:3000/login \
  -H 'Content-Type: application/json' \
  -d '{"username": "<user>", "password": "<password>"}'

curl http://localhost:3000/users/<user-id> \
  -H "Authorization: Bearer <keycloak-access-token>"
```

## Project structure

```
AXUM.env.template    # Example server configuration (copy to AXUM.env)
.env.example         # Example DATABASE_URL for sqlx-cli (copy to .env)
migrations/          # sqlx migrations (users table)
src/
├── main.rs          # Server bootstrap, tracing, routers
├── config/          # Environment config + shared ConfigState
├── database/        # PostgreSQL pool and user queries
├── definitions/     # Request/response types
├── routes/          # Route handlers (root, auth, users, public)
├── routers.rs       # Router assembly (public/private/metrics/openapi)
├── middleware/      # Middleware (e.g. log filtering)
└── custom/          # Extractors, validators, config macros
docs/
└── TODO.md
```

## Development

```sh
cargo test     # Unit tests (currently none; verifies the build)
cargo clippy   # Lint
cargo fmt      # Format
```

## Maintainers

* [Ankit Das](https://github.com/nkitan)

## License

This project is licensed under the GNU AGPLv3 License — see the
[LICENSE](LICENSE) file for details.
