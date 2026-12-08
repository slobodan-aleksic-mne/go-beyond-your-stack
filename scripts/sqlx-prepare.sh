#!/usr/bin/env bash
# Refreshes backend/.sqlx/, the schema `query!` checks SQL against when the project compiles.
# Run it after changing a query or a migration, then commit backend/.sqlx/.
# Needs: docker compose up -d db; cargo install sqlx-cli
set -euo pipefail
cd "$(git rev-parse --show-toplevel)/backend"

# Its own database, so it never touches the app's data.
export DATABASE_URL="postgres://app:app@localhost:5432/sqlx_prepare"
cargo sqlx database create
cargo sqlx migrate run
cargo sqlx prepare
cargo sqlx database drop -y
