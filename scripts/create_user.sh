#!/usr/bin/env bash

set -euo pipefail

USERNAME="${1:?usage: $0 <username> [DATABASE_URL]}"
DB_URL="${2:-${DATABASE_URL:-}}"
PG_CONTAINER="${PG_CONTAINER:-rs-analytics-pg}"

if [ -z "$DB_URL" ] && [ -f .env ]; then
  DB_URL="$(grep -E '^DATABASE_URL=' .env | head -n1 | cut -d= -f2-)"
fi

if [ -z "$DB_URL" ]; then
  echo "error: no DATABASE_URL provided (arg, env var, or .env)" >&2
  exit 1
fi

run_psql() {
  local sql="$1"
  if command -v psql >/dev/null 2>&1; then
    psql "$DB_URL" -v ON_ERROR_STOP=1 -c "$sql"
    return
  fi

  if command -v docker >/dev/null 2>&1 && docker ps --format '{{.Names}}' | grep -qx "$PG_CONTAINER"; then
    local db_user db_pass db_name
    db_user="$(echo "$DB_URL" | sed -E 's#^[a-zA-Z]+://([^:]+):.*#\1#')"
    db_pass="$(echo "$DB_URL" | sed -E 's#^[a-zA-Z]+://[^:]+:([^@]+)@.*#\1#')"
    db_name="$(echo "$DB_URL" | sed -E 's#.*/([^/?]+)(\?.*)?$#\1#')"
    docker exec -i -e PGPASSWORD="$db_pass" "$PG_CONTAINER" \
      psql -U "$db_user" -d "$db_name" -v ON_ERROR_STOP=1 -c "$sql"
    return
  fi

  echo "error: psql not found locally, and no running container named '$PG_CONTAINER' to fall back to." >&2
  echo "  Either install psql (e.g. 'brew install libpq && brew link --force libpq')," >&2
  echo "  or set PG_CONTAINER=<your-postgres-container-name>." >&2
  exit 1
}

read -rsp "Password for '${USERNAME}': " PASSWORD
echo
if [ -z "$PASSWORD" ]; then
  echo "error: password cannot be empty" >&2
  exit 1
fi

PASSWORD_HASH="$(cargo run --quiet --example hash_password -- "$PASSWORD")"

run_psql "INSERT INTO admin_users (username, password_hash) VALUES ('${USERNAME//\'/\'\'}', '${PASSWORD_HASH}');"

echo "User '${USERNAME}' created. Log in via POST /auth/login."
