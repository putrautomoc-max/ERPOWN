use rusqlite::{params, Connection, Transaction};
use crate::models::ReportRow;

pub(crate) fn seed_accounts(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    let rows = [
        ("1000","ASSETS","ASSET","DEBIT"),
        ("1100","Cash and Bank","ASSET","DEBIT"),
        ("1200","Accounts Receivable","ASSET","DEBIT"),
        ("1300","Inventory","ASSET","DEBIT"),
        ("1500","Fixed Assets","ASSET","DEBIT"),
        ("1600","Accumulated Depreciation","ASSET","CREDIT"),
        ("2000","LIABILITIES","LIABILITY","CREDIT"),
        ("2100","Accounts Payable","LIABILITY","CREDIT"),
        ("2200","Tax Payable","LIABILITY","CREDIT"),
        ("2300","Payroll Payable","LIABILITY","CREDIT"),
        ("2400","Payroll Deductions Payable","LIABILITY","CREDIT"),
        ("3000","EQUITY","EQUITY","CREDIT"),
        ("3100","Owner's Capital","EQUITY","CREDIT"),
        ("3200","Retained Earnings","EQUITY","CREDIT"),
        ("4000","INCOME","INCOME","CREDIT"),
        ("4100","Sales Revenue","INCOME","CREDIT"),
        ("4200","Other Income","INCOME","CREDIT"),
        ("5000","EXPENSES","EXPENSE","DEBIT"),
        ("5100","Cost of Goods Sold","EXPENSE","DEBIT"),
        ("5200","Payroll Expense","EXPENSE","DEBIT"),
        ("5300","Rent Expense","EXPENSE","DEBIT"),
        ("5400","Utilities Expense","EXPENSE","DEBIT"),
        ("5500","Marketing Expense","EXPENSE","DEBIT"),
        ("5900","Other Expenses","EXPENSE","DEBIT")
    ];
    for (code,name,kind,normal) in rows {
        tx.execute("INSERT INTO accounts(company_id,code,name,account_type,normal_balance,is_group) VALUES(1,?1,?2,?3,?4,?5)",
            params![code,name,kind,normal,if code.ends_with("000") {1} else {0}])?;
    }
    Ok(())
}



pub(crate) fn report_rows(conn:&Connection, sql:&str, args: impl rusqlite::Params) -> rusqlite::Result<Vec<ReportRow>> {
    let mut stmt=conn.prepare(sql)?;
    let rows=stmt.query_map(args,|r|Ok(ReportRow{code:r.get(0)?,name:r.get(1)?,amount:r.get(2)?}))?;
    rows.collect()
}
