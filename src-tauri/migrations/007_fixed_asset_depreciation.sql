CREATE TABLE IF NOT EXISTS fixed_asset_depreciations (
  id INTEGER PRIMARY KEY,
  company_id INTEGER NOT NULL REFERENCES companies(id),
  asset_id INTEGER NOT NULL REFERENCES fixed_assets(id),
  period TEXT NOT NULL,
  depreciation_date TEXT NOT NULL,
  amount_idr INTEGER NOT NULL CHECK(amount_idr>0),
  journal_entry_id INTEGER NOT NULL REFERENCES journal_entries(id),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,asset_id,period)
);
CREATE INDEX IF NOT EXISTS idx_asset_depreciation_period ON fixed_asset_depreciations(company_id,period);
