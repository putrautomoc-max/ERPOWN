# ERPOWN — Offline Desktop ERP

ERPOWN is a clean-room Rust-based desktop ERP project inspired by the breadth of ERPNext. It is intended to run locally on Windows and keep business data in a local SQLite database.

## Product direction

- **Desktop:** Tauri 2
- **Backend:** Rust
- **Database:** SQLite
- **Frontend:** React + TypeScript
- **Charts:** Recharts
- **Reports:** PDF export for dashboards and financial statements
- **Primary deployment:** Windows 10/11, offline after installation

## Planned modules

1. Accounting: chart of accounts, double-entry journals, general ledger, trial balance, profit & loss, balance sheet, cash flow.
2. Sales: customers, quotations, sales orders, invoices, receipts.
3. Purchasing: suppliers, purchase orders, bills, payments.
4. Inventory: items, warehouses, stock movements, valuation.
5. Expenses and projects.
6. Fixed assets and depreciation.
7. HR and payroll.
8. Administration: users, roles, audit log, backups, company settings.

## Engineering principles

- Monetary values are stored as integer rupiah amounts (never floating-point arithmetic).
- Posted journal entries must balance: total debit equals total credit.
- Posted financial records are immutable; corrections use reversal entries.
- Use database migrations and automated tests for schema and accounting rules.
- Keep the application usable without an internet connection after installation.
- Never treat demo data as real accounting data.

## Development status

The first milestone is the accounting foundation: database migrations, chart of accounts, journal posting, general ledger, trial balance, profit & loss, balance sheet, and PDF reporting.

This is a new implementation, not a direct port of ERPNext source code. Any third-party code or assets added later must retain their licenses and notices.
