CREATE TABLE IF NOT EXISTS payroll_payment_details (
  payment_id INTEGER PRIMARY KEY REFERENCES payroll_payments(id) ON DELETE CASCADE,
  reference TEXT
);
