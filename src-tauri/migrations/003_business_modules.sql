CREATE TABLE IF NOT EXISTS customers (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  customer_code TEXT NOT NULL, name TEXT NOT NULL, email TEXT, phone TEXT, tax_id TEXT,
  address TEXT, is_active INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0,1)),
  UNIQUE(company_id,customer_code)
);
CREATE TABLE IF NOT EXISTS suppliers (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  supplier_code TEXT NOT NULL, name TEXT NOT NULL, email TEXT, phone TEXT, tax_id TEXT,
  address TEXT, is_active INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0,1)),
  UNIQUE(company_id,supplier_code)
);
CREATE TABLE IF NOT EXISTS items (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  item_code TEXT NOT NULL, name TEXT NOT NULL, item_type TEXT NOT NULL CHECK(item_type IN ('STOCK','SERVICE','NON_STOCK')),
  stock_uom TEXT NOT NULL DEFAULT 'Unit', valuation_method TEXT NOT NULL DEFAULT 'WEIGHTED_AVERAGE'
    CHECK(valuation_method IN ('WEIGHTED_AVERAGE','FIFO')),
  default_sales_price_idr INTEGER NOT NULL DEFAULT 0 CHECK(default_sales_price_idr>=0),
  default_purchase_price_idr INTEGER NOT NULL DEFAULT 0 CHECK(default_purchase_price_idr>=0),
  income_account_id INTEGER REFERENCES accounts(id), expense_account_id INTEGER REFERENCES accounts(id),
  is_active INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0,1)),
  UNIQUE(company_id,item_code)
);
CREATE TABLE IF NOT EXISTS warehouses (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  warehouse_code TEXT NOT NULL, name TEXT NOT NULL, is_active INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0,1)),
  UNIQUE(company_id,warehouse_code)
);
CREATE TABLE IF NOT EXISTS stock_ledger (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  item_id INTEGER NOT NULL REFERENCES items(id), warehouse_id INTEGER NOT NULL REFERENCES warehouses(id),
  posting_date TEXT NOT NULL, qty_milli INTEGER NOT NULL CHECK(qty_milli != 0),
  unit_cost_idr INTEGER NOT NULL DEFAULT 0 CHECK(unit_cost_idr>=0),
  voucher_type TEXT NOT NULL, voucher_id INTEGER NOT NULL, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS idx_stock_ledger_item_date ON stock_ledger(company_id,item_id,posting_date);
CREATE TABLE IF NOT EXISTS sales_invoices (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  invoice_number TEXT NOT NULL, customer_id INTEGER NOT NULL REFERENCES customers(id),
  invoice_date TEXT NOT NULL, due_date TEXT, status TEXT NOT NULL DEFAULT 'DRAFT'
    CHECK(status IN ('DRAFT','POSTED','PAID','CANCELLED')),
  subtotal_idr INTEGER NOT NULL DEFAULT 0 CHECK(subtotal_idr>=0),
  tax_idr INTEGER NOT NULL DEFAULT 0 CHECK(tax_idr>=0),
  total_idr INTEGER NOT NULL DEFAULT 0 CHECK(total_idr>=0),
  journal_entry_id INTEGER REFERENCES journal_entries(id), created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,invoice_number)
);
CREATE TABLE IF NOT EXISTS sales_invoice_lines (
  id INTEGER PRIMARY KEY, invoice_id INTEGER NOT NULL REFERENCES sales_invoices(id) ON DELETE CASCADE,
  item_id INTEGER REFERENCES items(id), description TEXT NOT NULL,
  qty_milli INTEGER NOT NULL CHECK(qty_milli>0), unit_price_idr INTEGER NOT NULL CHECK(unit_price_idr>=0),
  line_total_idr INTEGER NOT NULL CHECK(line_total_idr>=0)
);
CREATE TABLE IF NOT EXISTS purchase_bills (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  bill_number TEXT NOT NULL, supplier_id INTEGER NOT NULL REFERENCES suppliers(id),
  bill_date TEXT NOT NULL, due_date TEXT, status TEXT NOT NULL DEFAULT 'DRAFT'
    CHECK(status IN ('DRAFT','POSTED','PAID','CANCELLED')),
  subtotal_idr INTEGER NOT NULL DEFAULT 0 CHECK(subtotal_idr>=0),
  tax_idr INTEGER NOT NULL DEFAULT 0 CHECK(tax_idr>=0),
  total_idr INTEGER NOT NULL DEFAULT 0 CHECK(total_idr>=0),
  journal_entry_id INTEGER REFERENCES journal_entries(id), created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,bill_number)
);
CREATE TABLE IF NOT EXISTS purchase_bill_lines (
  id INTEGER PRIMARY KEY, bill_id INTEGER NOT NULL REFERENCES purchase_bills(id) ON DELETE CASCADE,
  item_id INTEGER REFERENCES items(id), description TEXT NOT NULL,
  qty_milli INTEGER NOT NULL CHECK(qty_milli>0), unit_cost_idr INTEGER NOT NULL CHECK(unit_cost_idr>=0),
  line_total_idr INTEGER NOT NULL CHECK(line_total_idr>=0)
);
CREATE TABLE IF NOT EXISTS expenses (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  expense_number TEXT NOT NULL, expense_date TEXT NOT NULL, description TEXT NOT NULL,
  account_id INTEGER NOT NULL REFERENCES accounts(id), amount_idr INTEGER NOT NULL CHECK(amount_idr>0),
  payment_account_id INTEGER REFERENCES accounts(id), status TEXT NOT NULL DEFAULT 'DRAFT'
    CHECK(status IN ('DRAFT','POSTED','CANCELLED')),
  journal_entry_id INTEGER REFERENCES journal_entries(id), created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,expense_number)
);
CREATE TABLE IF NOT EXISTS employees (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  employee_number TEXT NOT NULL, full_name TEXT NOT NULL, email TEXT, phone TEXT,
  department TEXT, job_title TEXT, hire_date TEXT, employment_status TEXT NOT NULL DEFAULT 'ACTIVE'
    CHECK(employment_status IN ('ACTIVE','INACTIVE','TERMINATED')),
  base_salary_idr INTEGER NOT NULL DEFAULT 0 CHECK(base_salary_idr>=0),
  UNIQUE(company_id,employee_number)
);
CREATE TABLE IF NOT EXISTS fixed_assets (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  asset_code TEXT NOT NULL, asset_name TEXT NOT NULL, acquisition_date TEXT NOT NULL,
  acquisition_cost_idr INTEGER NOT NULL CHECK(acquisition_cost_idr>0),
  salvage_value_idr INTEGER NOT NULL DEFAULT 0 CHECK(salvage_value_idr>=0),
  useful_life_months INTEGER NOT NULL CHECK(useful_life_months>0),
  depreciation_method TEXT NOT NULL DEFAULT 'STRAIGHT_LINE' CHECK(depreciation_method='STRAIGHT_LINE'),
  accumulated_depreciation_idr INTEGER NOT NULL DEFAULT 0 CHECK(accumulated_depreciation_idr>=0),
  asset_account_id INTEGER REFERENCES accounts(id), depreciation_account_id INTEGER REFERENCES accounts(id),
  accumulated_account_id INTEGER REFERENCES accounts(id), status TEXT NOT NULL DEFAULT 'ACTIVE'
    CHECK(status IN ('ACTIVE','DISPOSED')),
  UNIQUE(company_id,asset_code)
);
CREATE TABLE IF NOT EXISTS app_users (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  email TEXT NOT NULL UNIQUE, display_name TEXT NOT NULL, password_hash TEXT NOT NULL,
  role TEXT NOT NULL CHECK(role IN ('ADMIN','ACCOUNTANT','SALES','PURCHASING','INVENTORY','VIEWER')),
  is_active INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0,1)), created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
