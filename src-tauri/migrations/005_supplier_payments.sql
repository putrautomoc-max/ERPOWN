CREATE TABLE IF NOT EXISTS supplier_payments (
  id INTEGER PRIMARY KEY,
  company_id INTEGER NOT NULL REFERENCES companies(id),
  payment_number TEXT NOT NULL,
  bill_id INTEGER NOT NULL REFERENCES purchase_bills(id),
  payment_date TEXT NOT NULL,
  amount_idr INTEGER NOT NULL CHECK(amount_idr>0),
  payment_account_id INTEGER NOT NULL REFERENCES accounts(id),
  journal_entry_id INTEGER NOT NULL REFERENCES journal_entries(id),
  reference TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,payment_number)
);
CREATE INDEX IF NOT EXISTS idx_supplier_payments_bill ON supplier_payments(company_id,bill_id,payment_date);
