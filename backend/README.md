# Backend

Rust, axum, PostgreSQL.

## Dependencies (Debian / Ubuntu)

```sh
sudo apt install build-essential pkg-config libssl-dev postgresql
```

- `build-essential` - C compiler and linker, needed by rustc and some crates
- `pkg-config`, `libssl-dev` - system OpenSSL, used for TLS (Postgres, R2, SMTP)
- `postgresql` - database server

Rust is installed with rustup, not apt (the apt version is usually too old):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Database

Create a user and a database:

```sh
sudo -u postgres psql -c "CREATE USER rc WITH PASSWORD 'rc';"
sudo -u postgres createdb -O rc rc
```

Check the connection:

```sh
psql postgres://rc:rc@localhost:5432/rc -c 'SELECT 1'
```

Local settings live in `.env` (not committed):

```sh
cp .env.example .env
```

## Run

```sh
cargo run
```

The server listens on http://127.0.0.1:3000.
