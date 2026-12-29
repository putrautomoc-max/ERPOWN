ALTER TABLE sales_invoices ADD COLUMN paid_idr INTEGER NOT NULL DEFAULT 0 CHECK(paid_idr>=0 AND paid_idr<=total_idr);
CREATE TABLE IF NOT EXISTS customer_payments (
  id INTEGER PRIMARY KEY,
  company_id INTEGER NOT NULL REFERENCES companies(id),
  payment_number TEXT NOT NULL,
  invoice_id INTEGER NOT NULL REFERENCES sales_invoices(id),
  payment_date TEXT NOT NULL,
  amount_idr INTEGER NOT NULL CHECK(amount_idr>0),
  payment_account_id INTEGER NOT NULL REFERENCES accounts(id),
  journal_entry_id INTEGER NOT NULL REFERENCES journal_entries(id),
  reference TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,payment_number)
);
CREATE INDEX IF NOT EXISTS idx_customer_payments_invoice ON customer_payments(company_id,invoice_id,payment_date);
