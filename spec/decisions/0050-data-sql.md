# 0050: `sql` on the table of a data pipeline

Status: accepted, 2026-12-01.

## Context

0004 promises SQL on any table: `open sales.csv |> sql "select ..."`. SQL needs an engine. Writing one is a large cost
for a shell; SQLite is public domain, small, and the user knows its dialect (`json_extract`, window functions).

## Decision

- Dependency (approved by the user on 2026-11-30): `rusqlite` with the features `bundled`, `limits` (it sets `SQLITE_LIMIT_ATTACHED`) and `hooks` (the authorizer), optional, in the `data`
  feature. The minimal build has no SQL crate. The feature `load_extension` stays off, so no extension loads.
- `sql "<statement>"` is a data command with exactly one operand. Its input values become the table `it` of a new
  in-memory database, one row for each value.
  - Columns: the keys in the order of their first appearance (0047). A value that is not an object goes in the column
    `value`. A missing key is `NULL`. Column names are quoted.
  - Types: integer → INTEGER (one that does not fit in i64 → REAL), float → REAL, string → TEXT, bool → INTEGER 1 or 0,
    null → NULL, list or record → TEXT with its JSON, so `json_extract` works.
  - With no input, or no columns, there is no table `it`; `sql "select 1 as x"` still works.
- The result is a list of records with the column names of the statement: INTEGER and REAL → number (a non-finite
  value → null), TEXT → string, NULL → null, BLOB → an error that names the column.
- Safety: the statement can not touch files or run code. One statement only (text after it, other than blanks, `;` and comments,
  is an error). The statement must be read-only (`Statement::readonly`). `ATTACH` counts as read-only in SQLite, so
  `SQLITE_LIMIT_ATTACHED` is 0. An authorizer, set after the table is filled, allows only SELECT, READ, FUNCTION and RECURSIVE: a pragma runs
  while SQLite prepares it, and some change the state of the process. `PRAGMA temp_store = MEMORY` keeps big sorts out of
  temp files. Together these refuse `ATTACH`, `VACUUM INTO` and writes to `it`. Restricted mode needs
  no rule: `sql` reads no file.
- Two columns whose names differ only in ASCII case, or a key `value` with values that are not objects, are an error:
  `sql: columns "A" and "a" differ only in case` (for `value`, both names read `value`). SQLite takes them as one name.
- Errors are as for each data command (0048): `sql: <message of SQLite>`, status 1; a wrong operand count is status 2.
- `sql` is a data command name for the highlight. The statement is a normal word: no SQL highlight.

## Why

- A bundled SQLite gives the full dialect with no system library, and builds for the static musl targets.
- Data in a new in-memory database for each call keeps the command pure: no state between calls, no file.
- Not in this decision (YAGNI): more than one table, `ATTACH` of a file, SQL highlight or completion, a `--db` option,
  typed dates, streaming.
