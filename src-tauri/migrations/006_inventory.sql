CREATE TABLE IF NOT EXISTS stock_movements (
  id INTEGER PRIMARY KEY,
  company_id INTEGER NOT NULL REFERENCES companies(id),
  movement_number TEXT NOT NULL,
  movement_date TEXT NOT NULL,
  item_id INTEGER NOT NULL REFERENCES items(id),
  warehouse_id INTEGER NOT NULL REFERENCES warehouses(id),
  movement_type TEXT NOT NULL CHECK(movement_type IN ('RECEIPT','ISSUE')),
  qty_milli INTEGER NOT NULL CHECK(qty_milli>0),
  unit_cost_idr INTEGER NOT NULL CHECK(unit_cost_idr>=0),
  total_cost_idr INTEGER NOT NULL CHECK(total_cost_idr>=0),
  counterpart_account_id INTEGER NOT NULL REFERENCES accounts(id),
  journal_entry_id INTEGER NOT NULL REFERENCES journal_entries(id),
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,movement_number)
);
CREATE INDEX IF NOT EXISTS idx_stock_movements_date ON stock_movements(company_id,movement_date);
