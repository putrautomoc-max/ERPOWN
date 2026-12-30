CREATE TABLE IF NOT EXISTS fixed_asset_acquisitions (
  id INTEGER PRIMARY KEY,
  company_id INTEGER NOT NULL REFERENCES companies(id),
  asset_id INTEGER NOT NULL REFERENCES fixed_assets(id),
  journal_entry_id INTEGER NOT NULL REFERENCES journal_entries(id),
  UNIQUE(company_id,asset_id),
  UNIQUE(journal_entry_id)
);
