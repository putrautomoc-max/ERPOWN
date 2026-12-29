# Architecture

## Runtime

The desktop application uses Tauri 2. The React UI communicates with Rust commands through Tauri's invoke bridge. Rust owns business rules and all database access. The UI must never write directly to SQLite.

## Local data

- SQLite database stored in the operating system's per-user application data directory.
- Enable foreign keys on every connection.
- Use WAL mode and a busy timeout.
- Apply numbered SQL migrations transactionally.
- Back up the database before applying destructive migrations.

## Accounting rules

- Store amounts as signed 64-bit integer rupiah.
- Each journal line has exactly one positive side: debit or credit.
- A journal entry can be posted only when total debit equals total credit and at least two lines exist.
- Draft entries may be edited; posted entries cannot be edited or deleted.
- Corrections are made with a linked reversal journal.
- Reports include only posted entries and use an inclusive start date and end date.
- Account normal balance and account type determine financial statement presentation.

## Security

- Keep authentication and role checks in Rust commands, not only in React.
- Use parameterized SQL statements.
- Record audit events for posting, reversal, user/role changes, and settings changes.
- Do not store plaintext passwords; use a modern password hashing scheme.
