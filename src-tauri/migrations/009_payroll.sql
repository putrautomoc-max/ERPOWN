CREATE TABLE IF NOT EXISTS payroll_runs (
  id INTEGER PRIMARY KEY,
  company_id INTEGER NOT NULL REFERENCES companies(id),
  period TEXT NOT NULL,
  run_number TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'POSTED' CHECK(status IN ('POSTED','PAID')),
  gross_total_idr INTEGER NOT NULL CHECK(gross_total_idr>=0),
  deduction_total_idr INTEGER NOT NULL CHECK(deduction_total_idr>=0),
  net_total_idr INTEGER NOT NULL CHECK(net_total_idr>=0),
  journal_entry_id INTEGER NOT NULL REFERENCES journal_entries(id),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(company_id,period)
);
CREATE TABLE IF NOT EXISTS payroll_lines (
  id INTEGER PRIMARY KEY,
  payroll_run_id INTEGER NOT NULL REFERENCES payroll_runs(id) ON DELETE CASCADE,
  employee_id INTEGER NOT NULL REFERENCES employees(id),
  base_salary_idr INTEGER NOT NULL CHECK(base_salary_idr>=0),
  allowance_idr INTEGER NOT NULL DEFAULT 0 CHECK(allowance_idr>=0),
  deduction_idr INTEGER NOT NULL DEFAULT 0 CHECK(deduction_idr>=0),
  net_pay_idr INTEGER NOT NULL CHECK(net_pay_idr>=0),
  UNIQUE(payroll_run_id,employee_id)
);
CREATE TABLE IF NOT EXISTS payroll_payments (
  id INTEGER PRIMARY KEY,
  company_id INTEGER NOT NULL REFERENCES companies(id),
  payroll_run_id INTEGER NOT NULL REFERENCES payroll_runs(id),
  payment_date TEXT NOT NULL,
  payment_account_id INTEGER NOT NULL REFERENCES accounts(id),
  amount_idr INTEGER NOT NULL CHECK(amount_idr>0),
  journal_entry_id INTEGER NOT NULL REFERENCES journal_entries(id),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS idx_payroll_lines_run ON payroll_lines(payroll_run_id);
