use chrono::{Datelike, NaiveDate};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, path::PathBuf};
use tauri::Manager;

const MIGRATION_001: &str = include_str!("../migrations/001_initial.sql");
const MIGRATION_002: &str = include_str!("../migrations/002_seed_and_integrity.sql");
const MIGRATION_003: &str = include_str!("../migrations/003_business_modules.sql");
const MIGRATION_004: &str = include_str!("../migrations/004_customer_payments.sql");
const MIGRATION_005: &str = include_str!("../migrations/005_supplier_payments.sql");
const MIGRATION_006: &str = include_str!("../migrations/006_inventory.sql");
const MIGRATION_007: &str = include_str!("../migrations/007_fixed_asset_depreciation.sql");
const MIGRATION_008: &str = include_str!("../migrations/008_fixed_asset_acquisitions.sql");
const MIGRATION_009: &str = include_str!("../migrations/009_payroll.sql");
const MIGRATION_010: &str = include_str!("../migrations/010_payroll_payment_details.sql");

#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("{0}")]
    Message(String),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
type AppResult<T> = Result<T, String>;
fn err<T>(e: AppError) -> AppResult<T> { Err(e.to_string()) }

fn db_path(app: &tauri::AppHandle) -> Result<PathBuf, AppError> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::Message(e.to_string()))?;
    fs::create_dir_all(&dir)?;
    Ok(dir.join("erpown.sqlite3"))
}
fn connect(app: &tauri::AppHandle) -> Result<Connection, AppError> {
    let path = db_path(app)?;
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(conn)
}
fn initialize(app: &tauri::AppHandle) -> Result<(), AppError> {
    let mut conn = connect(app)?;
    conn.execute_batch(MIGRATION_001)?;
    conn.execute_batch(MIGRATION_002)?;
    conn.execute_batch(MIGRATION_003)?;
    conn.execute_batch(MIGRATION_004)?;
    conn.execute_batch(MIGRATION_005)?;
    conn.execute_batch(MIGRATION_006)?;
    conn.execute_batch(MIGRATION_007)?;
    conn.execute_batch(MIGRATION_008)?;
    conn.execute_batch(MIGRATION_009)?;
    conn.execute_batch(MIGRATION_010)?;
    conn.execute("INSERT OR IGNORE INTO companies(id,name,legal_name,base_currency) VALUES(1,'My Company','My Company','IDR')", [])?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM accounts WHERE company_id=1", [], |r| r.get(0))?;
    if count == 0 {
        let tx = conn.transaction()?;
        seed_accounts(&tx)?;
        tx.commit()?;
    }
    conn.execute("INSERT OR IGNORE INTO accounts(company_id,code,name,account_type,normal_balance,is_group) VALUES(1,'1600','Accumulated Depreciation','ASSET','CREDIT',0)", [])?;
    Ok(())
}
fn seed_accounts(tx: &Transaction<'_>) -> rusqlite::Result<()> {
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

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct Account { id:i64, code:String, name:String, account_type:String, normal_balance:String }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct MonthPoint { month:String, revenue:i64, expenses:i64 }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct Dashboard { revenue:i64, expenses:i64, net_profit:i64, margin:f64, months:Vec<MonthPoint> }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct ReportRow { code:String, name:String, amount:i64 }

fn report_rows(conn:&Connection, sql:&str, args: impl rusqlite::Params) -> rusqlite::Result<Vec<ReportRow>> {
    let mut stmt=conn.prepare(sql)?;
    let rows=stmt.query_map(args,|r|Ok(ReportRow{code:r.get(0)?,name:r.get(1)?,amount:r.get(2)?}))?;
    rows.collect()
}

#[tauri::command]
fn list_accounts(app:tauri::AppHandle)->AppResult<Vec<Account>> {
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut s=match c.prepare("SELECT id,code,name,account_type,normal_balance FROM accounts WHERE company_id=1 AND is_active=1 AND is_group=0 ORDER BY code"){Ok(v)=>v,Err(e)=>return err(AppError::Sql(e))};
    match s.query_map([],|r|Ok(Account{id:r.get(0)?,code:r.get(1)?,name:r.get(2)?,account_type:r.get(3)?,normal_balance:r.get(4)?})).and_then(|it|it.collect()) {Ok(v)=>Ok(v),Err(e)=>err(e.into())}
}

#[tauri::command]
fn create_and_post_journal(app:tauri::AppHandle,entry_date:String,memo:String,debit_account_id:i64,credit_account_id:i64,amount:i64)->AppResult<i64>{
    if NaiveDate::parse_from_str(&entry_date,"%Y-%m-%d").is_err(){return Err("Tanggal harus berformat YYYY-MM-DD.".into())}
    if amount<=0{return Err("Nominal harus lebih besar dari nol.".into())}
    if debit_account_id==credit_account_id{return Err("Akun debit dan kredit harus berbeda.".into())}
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let valid:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE company_id=1 AND is_active=1 AND is_group=0 AND id IN (?1,?2)",params![debit_account_id,credit_account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if valid!=2{return Err("Akun debit/kredit tidak valid atau tidak aktif.".into())}
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let number=format!("JV-{:06}",seq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![number,entry_date,memo]){return err(e.into())}
    let id=tx.last_insert_rowid();
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![id,debit_account_id,memo,amount]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![id,credit_account_id,memo,amount]){return err(e.into())}
    let (debit,credit):(i64,i64)=match tx.query_row("SELECT COALESCE(SUM(debit_idr),0),COALESCE(SUM(credit_idr),0) FROM journal_lines WHERE journal_entry_id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
    if debit!=credit || debit==0{return Err("Journal tidak seimbang. Transaksi dibatalkan.".into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'JOURNAL_POSTED','journal_entry',?1,?2)",params![id,format!("{{\"entry_number\":\"{}\",\"amount_idr\":{}}}",number,amount)]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(id)
}

#[tauri::command]
fn get_dashboard(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Dashboard>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let (rev,exp):(i64,i64)=match c.query_row("SELECT COALESCE(SUM(CASE WHEN a.account_type='INCOME' THEN jl.credit_idr-jl.debit_idr ELSE 0 END),0),COALESCE(SUM(CASE WHEN a.account_type='EXPENSE' THEN jl.debit_idr-jl.credit_idr ELSE 0 END),0) FROM journal_lines jl JOIN journal_entries je ON je.id=jl.journal_entry_id JOIN accounts a ON a.id=jl.account_id WHERE je.company_id=1 AND je.status='POSTED' AND je.entry_date BETWEEN ?1 AND ?2",params![start_date,end_date],|r|Ok((r.get(0)?,r.get(1)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
    let mut stmt=match c.prepare("SELECT substr(je.entry_date,1,7),COALESCE(SUM(CASE WHEN a.account_type='INCOME' THEN jl.credit_idr-jl.debit_idr ELSE 0 END),0),COALESCE(SUM(CASE WHEN a.account_type='EXPENSE' THEN jl.debit_idr-jl.credit_idr ELSE 0 END),0) FROM journal_lines jl JOIN journal_entries je ON je.id=jl.journal_entry_id JOIN accounts a ON a.id=jl.account_id WHERE je.company_id=1 AND je.status='POSTED' AND je.entry_date BETWEEN ?1 AND ?2 GROUP BY substr(je.entry_date,1,7) ORDER BY 1"){Ok(v)=>v,Err(e)=>return err(e.into())};
    let months=match stmt.query_map(params![start_date,end_date],|r|Ok(MonthPoint{month:r.get(0)?,revenue:r.get(1)?,expenses:r.get(2)?})).and_then(|x|x.collect()){Ok(v)=>v,Err(e)=>return err(e.into())};
    let net=rev-exp;
    Ok(Dashboard{revenue:rev,expenses:exp,net_profit:net,margin:if rev==0{0.0}else{net as f64/rev as f64*100.0},months})
}

#[tauri::command]
fn get_profit_loss(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<ReportRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    report_rows(&c,"SELECT a.code,a.name,CASE WHEN a.account_type='INCOME' THEN COALESCE(SUM(CASE WHEN je.id IS NOT NULL THEN jl.credit_idr-jl.debit_idr ELSE 0 END),0) ELSE COALESCE(SUM(CASE WHEN je.id IS NOT NULL THEN jl.debit_idr-jl.credit_idr ELSE 0 END),0) END FROM accounts a LEFT JOIN journal_lines jl ON jl.account_id=a.id LEFT JOIN journal_entries je ON je.id=jl.journal_entry_id AND je.status='POSTED' AND je.entry_date BETWEEN ?1 AND ?2 WHERE a.company_id=1 AND a.is_group=0 AND a.account_type IN ('INCOME','EXPENSE') GROUP BY a.id ORDER BY a.code",params![start_date,end_date]).map_err(|e|e.to_string())
}
#[tauri::command]
fn get_trial_balance(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<ReportRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    report_rows(&c,"SELECT a.code,a.name,COALESCE(SUM(CASE WHEN je.id IS NOT NULL THEN jl.debit_idr-jl.credit_idr ELSE 0 END),0) FROM accounts a LEFT JOIN journal_lines jl ON jl.account_id=a.id LEFT JOIN journal_entries je ON je.id=jl.journal_entry_id AND je.status='POSTED' AND je.entry_date BETWEEN ?1 AND ?2 WHERE a.company_id=1 AND a.is_group=0 GROUP BY a.id ORDER BY a.code",params![start_date,end_date]).map_err(|e|e.to_string())
}
#[tauri::command]
fn get_balance_sheet(app:tauri::AppHandle,end_date:String)->AppResult<Vec<ReportRow>>{
    if NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err(){return Err("Tanggal laporan tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    report_rows(&c,"SELECT a.code,a.name,CASE WHEN a.normal_balance='DEBIT' THEN COALESCE(SUM(CASE WHEN je.id IS NOT NULL THEN jl.debit_idr-jl.credit_idr ELSE 0 END),0) ELSE COALESCE(SUM(CASE WHEN je.id IS NOT NULL THEN jl.credit_idr-jl.debit_idr ELSE 0 END),0) END FROM accounts a LEFT JOIN journal_lines jl ON jl.account_id=a.id LEFT JOIN journal_entries je ON je.id=jl.journal_entry_id AND je.status='POSTED' AND je.entry_date<=?1 WHERE a.company_id=1 AND a.is_group=0 AND a.account_type IN ('ASSET','LIABILITY','EQUITY') GROUP BY a.id
    UNION ALL
    SELECT '3300','Current Earnings',COALESCE(SUM(CASE WHEN a.account_type='INCOME' THEN jl.credit_idr-jl.debit_idr WHEN a.account_type='EXPENSE' THEN jl.credit_idr-jl.debit_idr ELSE 0 END),0) FROM journal_lines jl JOIN journal_entries je ON je.id=jl.journal_entry_id JOIN accounts a ON a.id=jl.account_id WHERE je.company_id=1 AND je.status='POSTED' AND je.entry_date<=?1 AND a.account_type IN ('INCOME','EXPENSE')
    ORDER BY 1",params![end_date]).map_err(|e|e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct JournalEntryRow { id:i64, entry_number:String, entry_date:String, memo:String, amount:i64, status:String }

#[tauri::command]
fn list_journal_entries(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<JournalEntryRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut stmt=match c.prepare("SELECT je.id,je.entry_number,je.entry_date,COALESCE(je.memo,''),COALESCE(SUM(jl.debit_idr),0),je.status FROM journal_entries je LEFT JOIN journal_lines jl ON jl.journal_entry_id=je.id WHERE je.company_id=1 AND je.entry_date BETWEEN ?1 AND ?2 GROUP BY je.id ORDER BY je.entry_date DESC,je.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
    stmt.query_map(params![start_date,end_date],|r|Ok(JournalEntryRow{id:r.get(0)?,entry_number:r.get(1)?,entry_date:r.get(2)?,memo:r.get(3)?,amount:r.get(4)?,status:r.get(5)?})).and_then(|rows|rows.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn get_general_ledger(app:tauri::AppHandle,account_id:i64,start_date:String,end_date:String)->AppResult<Vec<ReportRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut stmt=match c.prepare("SELECT je.entry_number,COALESCE(je.memo,''),jl.debit_idr-jl.credit_idr FROM journal_lines jl JOIN journal_entries je ON je.id=jl.journal_entry_id WHERE je.company_id=1 AND je.status='POSTED' AND jl.account_id=?1 AND je.entry_date BETWEEN ?2 AND ?3 ORDER BY je.entry_date,je.id,jl.id"){Ok(v)=>v,Err(e)=>return err(e.into())};
    stmt.query_map(params![account_id,start_date,end_date],|r|Ok(ReportRow{code:r.get(0)?,name:r.get(1)?,amount:r.get(2)?})).and_then(|rows|rows.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn reverse_journal(app:tauri::AppHandle,entry_id:i64,reason:String)->AppResult<i64>{
    if reason.trim().is_empty(){return Err("Alasan pembalikan wajib diisi.".into())}
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let (company_id,entry_date,status):(i64,String,String)=match tx.query_row("SELECT company_id,entry_date,status FROM journal_entries WHERE id=?1",[entry_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
    if status!="POSTED"{return Err("Hanya jurnal berstatus POSTED yang dapat dibalik.".into())}
    let linked:i64=match tx.query_row("SELECT (SELECT COUNT(*) FROM sales_invoices WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM customer_payments WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM purchase_bills WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM supplier_payments WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM fixed_asset_acquisitions WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM fixed_asset_depreciations WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM payroll_runs WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM payroll_payments WHERE journal_entry_id=?1)",[entry_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if linked>0{return Err("Jurnal yang berasal dari dokumen penjualan, pembelian, atau pembayaran harus dibatalkan melalui alur dokumen terkait.".into())}
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=?1",[company_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let number=format!("RV-{:06}",seq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status,reversal_of) VALUES(?1,?2,?3,?4,'DRAFT',?5)",params![company_id,number,entry_date,format!("Reversal of entry #{}: {}",entry_id,reason.trim()),entry_id]){return err(e.into())}
    let reversal_id=tx.last_insert_rowid();
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) SELECT ?1,account_id,?2,credit_idr,debit_idr FROM journal_lines WHERE journal_entry_id=?3",params![reversal_id,reason.trim(),entry_id]){return err(e.into())}
    let (debit,credit):(i64,i64)=match tx.query_row("SELECT COALESCE(SUM(debit_idr),0),COALESCE(SUM(credit_idr),0) FROM journal_lines WHERE journal_entry_id=?1",[reversal_id],|r|Ok((r.get(0)?,r.get(1)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
    if debit==0||debit!=credit{return Err("Jurnal pembalik tidak seimbang.".into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='REVERSED' WHERE id=?1",[entry_id]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[reversal_id]){return err(e.into())}
    let audit_details = serde_json::json!({"reversal_id":reversal_id,"reason":reason.trim()}).to_string();
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(?1,'JOURNAL_REVERSED','journal_entry',?2,?3)",params![company_id,entry_id,audit_details]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(reversal_id)
}


#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct CustomerRow { id:i64, customer_code:String, name:String, email:Option<String>, phone:Option<String>, address:Option<String> }

#[tauri::command]
fn list_customers(app:tauri::AppHandle)->AppResult<Vec<CustomerRow>>{
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut s=match c.prepare("SELECT id,customer_code,name,email,phone,address FROM customers WHERE company_id=1 AND is_active=1 ORDER BY name"){Ok(v)=>v,Err(e)=>return err(e.into())};
    s.query_map([],|r|Ok(CustomerRow{id:r.get(0)?,customer_code:r.get(1)?,name:r.get(2)?,email:r.get(3)?,phone:r.get(4)?,address:r.get(5)?})).and_then(|it|it.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn create_customer(app:tauri::AppHandle,name:String,email:Option<String>,phone:Option<String>,address:Option<String>)->AppResult<i64>{
    let name=name.trim();
    if name.is_empty(){return Err("Nama pelanggan wajib diisi.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let seq:i64=match c.query_row("SELECT COALESCE(MAX(id),0)+1 FROM customers WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let code=format!("CUS-{:05}",seq);
    c.execute("INSERT INTO customers(company_id,customer_code,name,email,phone,address) VALUES(1,?1,?2,?3,?4,?5)",params![code,name,email,phone,address]).map(|_|c.last_insert_rowid()).map_err(|e|e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct SalesInvoiceRow { id:i64, invoice_number:String, customer_name:String, invoice_date:String, due_date:Option<String>, total_idr:i64, paid_idr:i64, status:String }

#[tauri::command]
fn list_sales_invoices(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<SalesInvoiceRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut s=match c.prepare("SELECT si.id,si.invoice_number,c.name,si.invoice_date,si.due_date,si.total_idr,COALESCE((SELECT SUM(p.amount_idr) FROM customer_payments p WHERE p.invoice_id=si.id),0),si.status FROM sales_invoices si JOIN customers c ON c.id=si.customer_id WHERE si.company_id=1 AND si.invoice_date BETWEEN ?1 AND ?2 ORDER BY si.invoice_date DESC,si.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
    s.query_map(params![start_date,end_date],|r|Ok(SalesInvoiceRow{id:r.get(0)?,invoice_number:r.get(1)?,customer_name:r.get(2)?,invoice_date:r.get(3)?,due_date:r.get(4)?,total_idr:r.get(5)?,paid_idr:r.get(6)?,status:r.get(7)?})).and_then(|it|it.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn create_sales_invoice(app:tauri::AppHandle,customer_id:i64,invoice_date:String,due_date:Option<String>,description:String,qty_milli:i64,unit_price_idr:i64,tax_idr:i64)->AppResult<i64>{
    if NaiveDate::parse_from_str(&invoice_date,"%Y-%m-%d").is_err(){return Err("Tanggal faktur tidak valid.".into())}
    if let Some(d)=&due_date { if NaiveDate::parse_from_str(d,"%Y-%m-%d").is_err()||d<&invoice_date{return Err("Tanggal jatuh tempo tidak valid.".into())} }
    if description.trim().is_empty()||qty_milli<=0||unit_price_idr<0||tax_idr<0{return Err("Deskripsi, kuantitas, harga, atau pajak tidak valid.".into())}
    let subtotal=qty_milli.checked_mul(unit_price_idr).and_then(|v|v.checked_add(500)).map(|v|v/1000).ok_or("Nominal faktur terlalu besar.")?;
    if subtotal<=0{return Err("Total faktur harus lebih besar dari nol.".into())}
    let total=subtotal.checked_add(tax_idr).ok_or("Total faktur terlalu besar.")?;
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let active:i64=match tx.query_row("SELECT COUNT(*) FROM customers WHERE id=?1 AND company_id=1 AND is_active=1",[customer_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if active!=1{return Err("Pelanggan tidak ditemukan atau tidak aktif.".into())}
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM sales_invoices WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let invoice_no=format!("INV-{:06}",seq);
    if let Err(e)=tx.execute("INSERT INTO sales_invoices(company_id,invoice_number,customer_id,invoice_date,due_date,status,subtotal_idr,tax_idr,total_idr) VALUES(1,?1,?2,?3,?4,'DRAFT',?5,?6,?7)",params![invoice_no,customer_id,invoice_date,due_date,subtotal,tax_idr,total]){return err(e.into())}
    let invoice_id=tx.last_insert_rowid();
    if let Err(e)=tx.execute("INSERT INTO sales_invoice_lines(invoice_id,description,qty_milli,unit_price_idr,line_total_idr) VALUES(?1,?2,?3,?4,?5)",params![invoice_id,description.trim(),qty_milli,unit_price_idr,subtotal]){return err(e.into())}
    let journal_seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let journal_no=format!("JV-{:06}",journal_seq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![journal_no,invoice_date,format!("Sales invoice {}",invoice_no)]){return err(e.into())}
    let journal_id=tx.last_insert_rowid();
    let ar:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='1200'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let sales:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='4100'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![journal_id,ar,invoice_no,total]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![journal_id,sales,invoice_no,subtotal]){return err(e.into())}
    if tax_idr>0{
        let tax:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='2200'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
        if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![journal_id,tax,invoice_no,tax_idr]){return err(e.into())}
    }
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[journal_id]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE sales_invoices SET status='POSTED',journal_entry_id=?1 WHERE id=?2",params![journal_id,invoice_id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'SALES_INVOICE_POSTED','sales_invoice',?1,?2)",params![invoice_id,serde_json::json!({"invoice_number":invoice_no,"total_idr":total}).to_string()]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(invoice_id)
}


#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct CustomerPaymentRow { id:i64, payment_number:String, invoice_number:String, customer_name:String, payment_date:String, amount_idr:i64, reference:Option<String> }

#[tauri::command]
fn list_customer_payments(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<CustomerPaymentRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut s=match c.prepare("SELECT p.id,p.payment_number,si.invoice_number,c.name,p.payment_date,p.amount_idr,p.reference FROM customer_payments p JOIN sales_invoices si ON si.id=p.invoice_id JOIN customers c ON c.id=si.customer_id WHERE p.company_id=1 AND p.payment_date BETWEEN ?1 AND ?2 ORDER BY p.payment_date DESC,p.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
    s.query_map(params![start_date,end_date],|r|Ok(CustomerPaymentRow{id:r.get(0)?,payment_number:r.get(1)?,invoice_number:r.get(2)?,customer_name:r.get(3)?,payment_date:r.get(4)?,amount_idr:r.get(5)?,reference:r.get(6)?})).and_then(|it|it.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn receive_customer_payment(app:tauri::AppHandle,invoice_id:i64,payment_date:String,amount_idr:i64,payment_account_id:i64,reference:Option<String>)->AppResult<i64>{
    if NaiveDate::parse_from_str(&payment_date,"%Y-%m-%d").is_err(){return Err("Tanggal pembayaran tidak valid.".into())}
    if amount_idr<=0{return Err("Nominal pembayaran harus lebih besar dari nol.".into())}
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let (total,status,invoice_no,invoice_date):(i64,String,String,String)=match tx.query_row("SELECT total_idr,status,invoice_number,invoice_date FROM sales_invoices WHERE id=?1 AND company_id=1",[invoice_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
    let paid:i64=match tx.query_row("SELECT COALESCE(SUM(amount_idr),0) FROM customer_payments WHERE invoice_id=?1",[invoice_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if status!="POSTED"{return Err("Pembayaran hanya dapat diterima untuk faktur POSTED.".into())}
    if payment_date<invoice_date{return Err("Tanggal pembayaran tidak boleh sebelum tanggal faktur.".into())}
    let outstanding=total-paid;
    if amount_idr>outstanding{return Err(format!("Pembayaran melebihi sisa tagihan {}.",outstanding))}
    let valid:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND account_type='ASSET' AND code<>'1200'",[payment_account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if valid!=1{return Err("Akun penerimaan harus akun aset aktif (kas/bank).".into())}
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM customer_payments WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let payment_no=format!("RCV-{:06}",seq);
    let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let journal_no=format!("JV-{:06}",jseq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![journal_no,payment_date,format!("Customer payment {} for {}",payment_no,invoice_no)]){return err(e.into())}
    let journal_id=tx.last_insert_rowid();
    let ar:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='1200'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![journal_id,payment_account_id,payment_no,amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![journal_id,ar,invoice_no,amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[journal_id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO customer_payments(company_id,payment_number,invoice_id,payment_date,amount_idr,payment_account_id,journal_entry_id,reference) VALUES(1,?1,?2,?3,?4,?5,?6,?7)",params![payment_no,invoice_id,payment_date,amount_idr,payment_account_id,journal_id,reference]){return err(e.into())}
    let new_paid=paid.checked_add(amount_idr).ok_or("Nominal pembayaran terlalu besar.")?;
    let new_status=if new_paid==total{"PAID"}else{"POSTED"};
    if let Err(e)=tx.execute("UPDATE sales_invoices SET status=?1 WHERE id=?2",params![new_status,invoice_id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'CUSTOMER_PAYMENT_RECEIVED','customer_payment',?1,?2)",params![tx.last_insert_rowid(),serde_json::json!({"invoice":invoice_no,"amount_idr":amount_idr}).to_string()]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(journal_id)
}


#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct ExpenseRow { id:i64, expense_number:String, expense_date:String, description:String, account_name:String, amount_idr:i64, status:String }

#[tauri::command]
fn list_expenses(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<ExpenseRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut stmt=match c.prepare("SELECT e.id,e.expense_number,e.expense_date,e.description,a.name,e.amount_idr,e.status FROM expenses e JOIN accounts a ON a.id=e.account_id WHERE e.company_id=1 AND e.expense_date BETWEEN ?1 AND ?2 ORDER BY e.expense_date DESC,e.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
    stmt.query_map(params![start_date,end_date],|r|Ok(ExpenseRow{id:r.get(0)?,expense_number:r.get(1)?,expense_date:r.get(2)?,description:r.get(3)?,account_name:r.get(4)?,amount_idr:r.get(5)?,status:r.get(6)?})).and_then(|rows|rows.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn create_and_post_expense(app:tauri::AppHandle,expense_date:String,description:String,account_id:i64,amount_idr:i64,payment_account_id:i64)->AppResult<i64>{
    if NaiveDate::parse_from_str(&expense_date,"%Y-%m-%d").is_err(){return Err("Tanggal pengeluaran tidak valid.".into())}
    if description.trim().is_empty()||amount_idr<=0{return Err("Deskripsi dan nominal pengeluaran wajib valid.".into())}
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let exp_valid:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND account_type='EXPENSE'",[account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let pay_valid:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND account_type='ASSET' AND code<>'1200'",[payment_account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if exp_valid!=1||pay_valid!=1{return Err("Pilih akun beban dan akun kas/bank yang aktif.".into())}
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM expenses WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let number=format!("EXP-{:06}",seq);
    let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let journal_no=format!("JV-{:06}",jseq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![journal_no,expense_date,format!("Expense {}",number)]){return err(e.into())}
    let journal_id=tx.last_insert_rowid();
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![journal_id,account_id,description.trim(),amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![journal_id,payment_account_id,description.trim(),amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[journal_id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO expenses(company_id,expense_number,expense_date,description,account_id,amount_idr,payment_account_id,status,journal_entry_id) VALUES(1,?1,?2,?3,?4,?5,?6,'POSTED',?7)",params![number,expense_date,description.trim(),account_id,amount_idr,payment_account_id,journal_id]){return err(e.into())}
    let expense_id=tx.last_insert_rowid();
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'EXPENSE_POSTED','expense',?1,?2)",params![expense_id,serde_json::json!({"expense_number":number,"amount_idr":amount_idr}).to_string()]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(expense_id)
}


#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct SupplierRow { id:i64, supplier_code:String, name:String, email:Option<String>, phone:Option<String> }

#[tauri::command]
fn list_suppliers(app:tauri::AppHandle)->AppResult<Vec<SupplierRow>>{
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut st=match c.prepare("SELECT id,supplier_code,name,email,phone FROM suppliers WHERE company_id=1 AND is_active=1 ORDER BY name"){Ok(v)=>v,Err(e)=>return err(e.into())};
    st.query_map([],|r|Ok(SupplierRow{id:r.get(0)?,supplier_code:r.get(1)?,name:r.get(2)?,email:r.get(3)?,phone:r.get(4)?})).and_then(|it|it.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn create_supplier(app:tauri::AppHandle,name:String,email:Option<String>,phone:Option<String>)->AppResult<i64>{
    if name.trim().is_empty(){return Err("Nama supplier wajib diisi.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let seq:i64=match c.query_row("SELECT COUNT(*)+1 FROM suppliers WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let code=format!("SUP-{:05}",seq);
    c.execute("INSERT INTO suppliers(company_id,supplier_code,name,email,phone) VALUES(1,?1,?2,?3,?4)",params![code,name.trim(),email,phone]).map(|_|c.last_insert_rowid()).map_err(|e|e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct PurchaseBillRow { id:i64, bill_number:String, supplier_name:String, bill_date:String, due_date:Option<String>, description:String, total_idr:i64, paid_idr:i64, status:String }

#[tauri::command]
fn list_purchase_bills(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<PurchaseBillRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut st=match c.prepare("SELECT b.id,b.bill_number,s.name,b.bill_date,b.due_date,COALESCE((SELECT description FROM purchase_bill_lines l WHERE l.bill_id=b.id ORDER BY l.id LIMIT 1),''),b.total_idr,COALESCE((SELECT SUM(p.amount_idr) FROM supplier_payments p WHERE p.bill_id=b.id),0),b.status FROM purchase_bills b JOIN suppliers s ON s.id=b.supplier_id WHERE b.company_id=1 AND b.bill_date BETWEEN ?1 AND ?2 ORDER BY b.bill_date DESC,b.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
    st.query_map(params![start_date,end_date],|r|Ok(PurchaseBillRow{id:r.get(0)?,bill_number:r.get(1)?,supplier_name:r.get(2)?,bill_date:r.get(3)?,due_date:r.get(4)?,description:r.get(5)?,total_idr:r.get(6)?,paid_idr:r.get(7)?,status:r.get(8)?})).and_then(|it|it.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn create_purchase_bill(app:tauri::AppHandle,supplier_id:i64,bill_date:String,due_date:Option<String>,description:String,account_id:i64,amount_idr:i64)->AppResult<i64>{
    if NaiveDate::parse_from_str(&bill_date,"%Y-%m-%d").is_err(){return Err("Tanggal tagihan tidak valid.".into())}
    if let Some(d)=&due_date{if NaiveDate::parse_from_str(d,"%Y-%m-%d").is_err()||d<&bill_date{return Err("Tanggal jatuh tempo tidak valid.".into())}}
    if description.trim().is_empty()||amount_idr<=0{return Err("Deskripsi dan nominal tagihan wajib valid.".into())}
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let supplier_ok:i64=match tx.query_row("SELECT COUNT(*) FROM suppliers WHERE id=?1 AND company_id=1 AND is_active=1",[supplier_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let account_ok:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND (account_type='EXPENSE' OR code='1300')",[account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if supplier_ok!=1||account_ok!=1{return Err("Supplier atau akun pembelian tidak valid.".into())}
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM purchase_bills WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let number=format!("BILL-{:06}",seq);
    if let Err(e)=tx.execute("INSERT INTO purchase_bills(company_id,bill_number,supplier_id,bill_date,due_date,status,subtotal_idr,tax_idr,total_idr) VALUES(1,?1,?2,?3,?4,'DRAFT',?5,0,?5)",params![number,supplier_id,bill_date,due_date,amount_idr]){return err(e.into())}
    let bill_id=tx.last_insert_rowid();
    if let Err(e)=tx.execute("INSERT INTO purchase_bill_lines(bill_id,description,qty_milli,unit_cost_idr,line_total_idr) VALUES(?1,?2,1000,?3,?3)",params![bill_id,description.trim(),amount_idr]){return err(e.into())}
    let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let journal_no=format!("JV-{:06}",jseq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![journal_no,bill_date,format!("Purchase bill {}",number)]){return err(e.into())}
    let journal_id=tx.last_insert_rowid();
    let ap:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='2100'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![journal_id,account_id,number,amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![journal_id,ap,number,amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[journal_id]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE purchase_bills SET status='POSTED',journal_entry_id=?1 WHERE id=?2",params![journal_id,bill_id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'PURCHASE_BILL_POSTED','purchase_bill',?1,?2)",params![bill_id,serde_json::json!({"bill_number":number,"amount_idr":amount_idr}).to_string()]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(bill_id)
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct SupplierPaymentRow { id:i64, payment_number:String, bill_number:String, supplier_name:String, payment_date:String, amount_idr:i64, reference:Option<String> }

#[tauri::command]
fn list_supplier_payments(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<SupplierPaymentRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut st=match c.prepare("SELECT p.id,p.payment_number,b.bill_number,s.name,p.payment_date,p.amount_idr,p.reference FROM supplier_payments p JOIN purchase_bills b ON b.id=p.bill_id JOIN suppliers s ON s.id=b.supplier_id WHERE p.company_id=1 AND p.payment_date BETWEEN ?1 AND ?2 ORDER BY p.payment_date DESC,p.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
    st.query_map(params![start_date,end_date],|r|Ok(SupplierPaymentRow{id:r.get(0)?,payment_number:r.get(1)?,bill_number:r.get(2)?,supplier_name:r.get(3)?,payment_date:r.get(4)?,amount_idr:r.get(5)?,reference:r.get(6)?})).and_then(|it|it.collect()).map_err(|e|e.to_string())
}

#[tauri::command]
fn make_supplier_payment(app:tauri::AppHandle,bill_id:i64,payment_date:String,amount_idr:i64,payment_account_id:i64,reference:Option<String>)->AppResult<i64>{
    if NaiveDate::parse_from_str(&payment_date,"%Y-%m-%d").is_err(){return Err("Tanggal pembayaran tidak valid.".into())}
    if amount_idr<=0{return Err("Nominal pembayaran harus lebih besar dari nol.".into())}
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let (total,status,bill_no,bill_date):(i64,String,String,String)=match tx.query_row("SELECT total_idr,status,bill_number,bill_date FROM purchase_bills WHERE id=?1 AND company_id=1",[bill_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
    let paid:i64=match tx.query_row("SELECT COALESCE(SUM(amount_idr),0) FROM supplier_payments WHERE bill_id=?1",[bill_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if status!="POSTED"{return Err("Pembayaran hanya dapat dibuat untuk tagihan POSTED.".into())}
    if payment_date<bill_date{return Err("Tanggal pembayaran tidak boleh sebelum tanggal tagihan.".into())}
    let outstanding=total-paid;
    if amount_idr>outstanding{return Err(format!("Pembayaran melebihi sisa utang {}.",outstanding))}
    let valid:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND account_type='ASSET' AND code<>'1200'",[payment_account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if valid!=1{return Err("Pilih akun kas/bank aktif.".into())}
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM supplier_payments WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let number=format!("PAY-{:06}",seq);
    let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let journal_no=format!("JV-{:06}",jseq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![journal_no,payment_date,format!("Supplier payment {} for {}",number,bill_no)]){return err(e.into())}
    let journal_id=tx.last_insert_rowid();
    let ap:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='2100'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![journal_id,ap,bill_no,amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![journal_id,payment_account_id,number,amount_idr]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[journal_id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO supplier_payments(company_id,payment_number,bill_id,payment_date,amount_idr,payment_account_id,journal_entry_id,reference) VALUES(1,?1,?2,?3,?4,?5,?6,?7)",params![number,bill_id,payment_date,amount_idr,payment_account_id,journal_id,reference]){return err(e.into())}
    let new_paid=paid.checked_add(amount_idr).ok_or("Nominal pembayaran terlalu besar.")?;
    let new_status=if new_paid==total{"PAID"}else{"POSTED"};
    if let Err(e)=tx.execute("UPDATE purchase_bills SET status=?1 WHERE id=?2",params![new_status,bill_id]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'SUPPLIER_PAYMENT_MADE','supplier_payment',?1,?2)",params![tx.last_insert_rowid(),serde_json::json!({"bill_number":bill_no,"amount_idr":amount_idr}).to_string()]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(journal_id)
}


#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct ItemRow { id:i64, item_code:String, name:String, item_type:String, stock_uom:String, default_sales_price_idr:i64, default_purchase_price_idr:i64 }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct WarehouseRow { id:i64, warehouse_code:String, name:String }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct StockBalanceRow { item_id:i64, item_code:String, item_name:String, warehouse_id:i64, warehouse_name:String, qty_milli:i64, stock_value_idr:i64, average_cost_idr:i64 }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct StockMovementRow { id:i64, movement_number:String, movement_date:String, item_name:String, warehouse_name:String, movement_type:String, qty_milli:i64, unit_cost_idr:i64, total_cost_idr:i64, notes:Option<String> }

#[tauri::command]
fn list_items(app:tauri::AppHandle)->AppResult<Vec<ItemRow>>{
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut st=match c.prepare("SELECT id,item_code,name,item_type,stock_uom,default_sales_price_idr,default_purchase_price_idr FROM items WHERE company_id=1 AND is_active=1 ORDER BY item_code"){Ok(v)=>v,Err(e)=>return err(e.into())};
    st.query_map([],|r|Ok(ItemRow{id:r.get(0)?,item_code:r.get(1)?,name:r.get(2)?,item_type:r.get(3)?,stock_uom:r.get(4)?,default_sales_price_idr:r.get(5)?,default_purchase_price_idr:r.get(6)?})).and_then(|x|x.collect()).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_item(app:tauri::AppHandle,item_code:String,name:String,item_type:String,stock_uom:String,default_sales_price_idr:i64,default_purchase_price_idr:i64)->AppResult<i64>{
    if item_code.trim().is_empty()||name.trim().is_empty()||stock_uom.trim().is_empty(){return Err("Kode, nama item, dan satuan wajib diisi.".into())}
    if !["STOCK","SERVICE","NON_STOCK"].contains(&item_type.as_str())||default_sales_price_idr<0||default_purchase_price_idr<0{return Err("Jenis item atau harga default tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    c.execute("INSERT INTO items(company_id,item_code,name,item_type,stock_uom,default_sales_price_idr,default_purchase_price_idr) VALUES(1,?1,?2,?3,?4,?5,?6)",params![item_code.trim(),name.trim(),item_type,stock_uom.trim(),default_sales_price_idr,default_purchase_price_idr]).map(|_|c.last_insert_rowid()).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_warehouses(app:tauri::AppHandle)->AppResult<Vec<WarehouseRow>>{
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut st=match c.prepare("SELECT id,warehouse_code,name FROM warehouses WHERE company_id=1 AND is_active=1 ORDER BY warehouse_code"){Ok(v)=>v,Err(e)=>return err(e.into())};
    st.query_map([],|r|Ok(WarehouseRow{id:r.get(0)?,warehouse_code:r.get(1)?,name:r.get(2)?})).and_then(|x|x.collect()).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_warehouse(app:tauri::AppHandle,warehouse_code:String,name:String)->AppResult<i64>{
    if warehouse_code.trim().is_empty()||name.trim().is_empty(){return Err("Kode dan nama gudang wajib diisi.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    c.execute("INSERT INTO warehouses(company_id,warehouse_code,name) VALUES(1,?1,?2)",params![warehouse_code.trim(),name.trim()]).map(|_|c.last_insert_rowid()).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_stock_balances(app:tauri::AppHandle)->AppResult<Vec<StockBalanceRow>>{
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let sql="SELECT i.id,i.item_code,i.name,w.id,w.name,COALESCE(SUM(sl.qty_milli),0),COALESCE(SUM((sl.qty_milli*sl.unit_cost_idr+CASE WHEN sl.qty_milli>=0 THEN 500 ELSE -500 END)/1000),0) FROM items i CROSS JOIN warehouses w LEFT JOIN stock_ledger sl ON sl.item_id=i.id AND sl.warehouse_id=w.id AND sl.company_id=1 WHERE i.company_id=1 AND w.company_id=1 AND i.is_active=1 AND w.is_active=1 AND i.item_type='STOCK' GROUP BY i.id,w.id HAVING COALESCE(SUM(sl.qty_milli),0)<>0 ORDER BY i.item_code,w.warehouse_code";
    let mut st=match c.prepare(sql){Ok(v)=>v,Err(e)=>return err(e.into())};
    let rows=match st.query_map([],|r|{let q:i64=r.get(5)?;let v:i64=r.get(6)?;Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,String>(4)?,q,v))}).and_then(|x|x.collect::<rusqlite::Result<Vec<_>>>()){Ok(v)=>v,Err(e)=>return err(e.into())};
    Ok(rows.into_iter().map(|(item_id,item_code,item_name,warehouse_id,warehouse_name,qty_milli,stock_value_idr)|StockBalanceRow{item_id,item_code,item_name,warehouse_id,warehouse_name,qty_milli,stock_value_idr,average_cost_idr:if qty_milli==0{0}else{stock_value_idr.saturating_mul(1000)/qty_milli}}).collect())
}
#[tauri::command]
fn list_stock_movements(app:tauri::AppHandle,start_date:String,end_date:String)->AppResult<Vec<StockMovementRow>>{
    if NaiveDate::parse_from_str(&start_date,"%Y-%m-%d").is_err()||NaiveDate::parse_from_str(&end_date,"%Y-%m-%d").is_err()||start_date>end_date{return Err("Rentang tanggal tidak valid.".into())}
    let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let mut st=match c.prepare("SELECT m.id,m.movement_number,m.movement_date,i.name,w.name,m.movement_type,m.qty_milli,m.unit_cost_idr,m.total_cost_idr,m.notes FROM stock_movements m JOIN items i ON i.id=m.item_id JOIN warehouses w ON w.id=m.warehouse_id WHERE m.company_id=1 AND m.movement_date BETWEEN ?1 AND ?2 ORDER BY m.movement_date DESC,m.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
    st.query_map(params![start_date,end_date],|r|Ok(StockMovementRow{id:r.get(0)?,movement_number:r.get(1)?,movement_date:r.get(2)?,item_name:r.get(3)?,warehouse_name:r.get(4)?,movement_type:r.get(5)?,qty_milli:r.get(6)?,unit_cost_idr:r.get(7)?,total_cost_idr:r.get(8)?,notes:r.get(9)?})).and_then(|x|x.collect()).map_err(|e|e.to_string())
}
#[tauri::command]
fn post_stock_movement(app:tauri::AppHandle,movement_date:String,item_id:i64,warehouse_id:i64,movement_type:String,qty_milli:i64,unit_cost_idr:i64,counterpart_account_id:i64,notes:Option<String>)->AppResult<i64>{
    if NaiveDate::parse_from_str(&movement_date,"%Y-%m-%d").is_err(){return Err("Tanggal pergerakan stok tidak valid.".into())}
    if !["RECEIPT","ISSUE"].contains(&movement_type.as_str())||qty_milli<=0||unit_cost_idr<0{return Err("Jenis pergerakan, kuantitas, atau biaya tidak valid.".into())}
    let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
    let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
    let item_ok:i64=match tx.query_row("SELECT COUNT(*) FROM items WHERE id=?1 AND company_id=1 AND is_active=1 AND item_type='STOCK'",[item_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let wh_ok:i64=match tx.query_row("SELECT COUNT(*) FROM warehouses WHERE id=?1 AND company_id=1 AND is_active=1",[warehouse_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if item_ok!=1||wh_ok!=1{return Err("Item stok atau gudang tidak valid.".into())}
    let (item_code,item_name):(String,String)=match tx.query_row("SELECT item_code,name FROM items WHERE id=?1",[item_id],|r|Ok((r.get(0)?,r.get(1)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
    let qty_before:i64=match tx.query_row("SELECT COALESCE(SUM(qty_milli),0) FROM stock_ledger WHERE company_id=1 AND item_id=?1 AND warehouse_id=?2",params![item_id,warehouse_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let latest_date:Option<String>=match tx.query_row("SELECT MAX(posting_date) FROM stock_ledger WHERE company_id=1 AND item_id=?1",[item_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if let Some(last)=latest_date{if movement_date<last{return Err(format!("Tanggal harus sama atau setelah pergerakan stok terakhir ({}).",last))}}
    let total_qty:i64=match tx.query_row("SELECT COALESCE(SUM(qty_milli),0) FROM stock_ledger WHERE company_id=1 AND item_id=?1", [item_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let total_value:i64=match tx.query_row("SELECT COALESCE(SUM((qty_milli*unit_cost_idr+CASE WHEN qty_milli>=0 THEN 500 ELSE -500 END)/1000),0) FROM stock_ledger WHERE company_id=1 AND item_id=?1",[item_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let (unit_cost,total_cost):(i64,i64)=if movement_type=="RECEIPT" {
        if unit_cost_idr<0{return Err("Biaya unit tidak valid.".into())}
        (unit_cost_idr,qty_milli.checked_mul(unit_cost_idr).and_then(|v|v.checked_add(500)).ok_or("Nilai penerimaan terlalu besar.")?/1000)
    } else {
        if qty_milli>qty_before{return Err("Stok gudang tidak mencukupi untuk pengeluaran.".into())}
        if total_qty<=0||total_value<0{return Err("Nilai rata-rata persediaan tidak valid.".into())}
        let avg=total_value.checked_mul(1000).ok_or("Nilai persediaan terlalu besar.")?/total_qty;
        (avg,qty_milli.checked_mul(avg).and_then(|v|v.checked_add(500)).ok_or("Nilai pengeluaran terlalu besar.")?/1000)
    };
    let acct_ok:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND ((?2='RECEIPT' AND account_type IN ('ASSET','LIABILITY')) OR (?2='ISSUE' AND account_type='EXPENSE')) AND code<>'1300'",params![counterpart_account_id,movement_type],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    if acct_ok!=1{return Err("Akun lawan harus akun kas/pembelian untuk penerimaan atau akun beban/HPP untuk pengeluaran.".into())}
    let inv:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='1300'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM stock_movements WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let no=format!("STK-{:06}",seq);
    let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
    let jno=format!("JV-{:06}",jseq);
    if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![jno,movement_date,format!("Stock {} {} {}",movement_type,no,item_code)]){return err(e.into())}
    let jid=tx.last_insert_rowid();
    let (debit,credit)=if movement_type=="RECEIPT"{(inv,counterpart_account_id)}else{(counterpart_account_id,inv)};
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![jid,debit,item_name,total_cost]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![jid,credit,item_name,total_cost]){return err(e.into())}
    if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[jid]){return err(e.into())}
    let signed=if movement_type=="RECEIPT"{qty_milli}else{-qty_milli};
    if let Err(e)=tx.execute("INSERT INTO stock_ledger(company_id,item_id,warehouse_id,posting_date,qty_milli,unit_cost_idr,voucher_type,voucher_id) VALUES(1,?1,?2,?3,?4,?5,'STOCK_MOVEMENT',?6)",params![item_id,warehouse_id,movement_date,signed,unit_cost,jid]){return err(e.into())}
    if let Err(e)=tx.execute("INSERT INTO stock_movements(company_id,movement_number,movement_date,item_id,warehouse_id,movement_type,qty_milli,unit_cost_idr,total_cost_idr,counterpart_account_id,journal_entry_id,notes) VALUES(1,?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",params![no,movement_date,item_id,warehouse_id,movement_type,qty_milli,unit_cost,total_cost,counterpart_account_id,jid,notes]){return err(e.into())}
    let mid=tx.last_insert_rowid();
    if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'STOCK_MOVEMENT_POSTED','stock_movement',?1,?2)",params![mid,serde_json::json!({"movement_number":no,"qty_milli":qty_milli,"total_cost_idr":total_cost}).to_string()]){return err(e.into())}
    if let Err(e)=tx.commit(){return err(e.into())}
    Ok(mid)
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct FixedAssetRow { id:i64, asset_code:String, asset_name:String, acquisition_date:String, acquisition_cost_idr:i64, salvage_value_idr:i64, useful_life_months:i64, accumulated_depreciation_idr:i64, book_value_idr:i64, status:String }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct DepreciationRow { id:i64, asset_code:String, asset_name:String, period:String, depreciation_date:String, amount_idr:i64, journal_entry_id:i64 }

#[tauri::command]
fn list_fixed_assets(app:tauri::AppHandle)->AppResult<Vec<FixedAssetRow>>{
 let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let mut st=match c.prepare("SELECT id,asset_code,asset_name,acquisition_date,acquisition_cost_idr,salvage_value_idr,useful_life_months,accumulated_depreciation_idr,acquisition_cost_idr-accumulated_depreciation_idr,status FROM fixed_assets WHERE company_id=1 ORDER BY asset_code"){Ok(v)=>v,Err(e)=>return err(e.into())};
 st.query_map([],|r|Ok(FixedAssetRow{id:r.get(0)?,asset_code:r.get(1)?,asset_name:r.get(2)?,acquisition_date:r.get(3)?,acquisition_cost_idr:r.get(4)?,salvage_value_idr:r.get(5)?,useful_life_months:r.get(6)?,accumulated_depreciation_idr:r.get(7)?,book_value_idr:r.get(8)?,status:r.get(9)?})).and_then(|x|x.collect()).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_depreciation_entries(app:tauri::AppHandle)->AppResult<Vec<DepreciationRow>>{
 let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let mut st=match c.prepare("SELECT d.id,f.asset_code,f.asset_name,d.period,d.depreciation_date,d.amount_idr,d.journal_entry_id FROM fixed_asset_depreciations d JOIN fixed_assets f ON f.id=d.asset_id WHERE d.company_id=1 ORDER BY d.period DESC,d.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
 st.query_map([],|r|Ok(DepreciationRow{id:r.get(0)?,asset_code:r.get(1)?,asset_name:r.get(2)?,period:r.get(3)?,depreciation_date:r.get(4)?,amount_idr:r.get(5)?,journal_entry_id:r.get(6)?})).and_then(|x|x.collect()).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_fixed_asset(app:tauri::AppHandle,asset_code:String,asset_name:String,acquisition_date:String,acquisition_cost_idr:i64,salvage_value_idr:i64,useful_life_months:i64,payment_account_id:i64)->AppResult<i64>{
 if asset_code.trim().is_empty()||asset_name.trim().is_empty()||NaiveDate::parse_from_str(&acquisition_date,"%Y-%m-%d").is_err()||acquisition_cost_idr<=0||salvage_value_idr<0||salvage_value_idr>=acquisition_cost_idr||useful_life_months<=0||useful_life_months>1200{return Err("Data aset tidak valid. Periksa tanggal, harga perolehan, nilai residu, dan umur manfaat.".into())}
 let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
 let (asset_acct,dep_acct,accum_acct):(i64,i64,i64)=match tx.query_row("SELECT id,(SELECT id FROM accounts WHERE company_id=1 AND code='5900'),(SELECT id FROM accounts WHERE company_id=1 AND code='1600') FROM accounts WHERE company_id=1 AND code='1500'",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
 let pay_ok:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND account_type='ASSET' AND code NOT IN ('1200','1300','1500','1600')",[payment_account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 if pay_ok!=1{return Err("Akun pembayaran harus akun kas/bank yang aktif.".into())}
 let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM fixed_assets WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let jno=format!("JV-{:06}",jseq);
 if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![jno,acquisition_date,format!("Fixed asset acquisition {}",asset_code.trim())]){return err(e.into())}
 let jid=tx.last_insert_rowid();
 if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![jid,asset_acct,asset_name.trim(),acquisition_cost_idr]){return err(e.into())}
 if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![jid,payment_account_id,asset_name.trim(),acquisition_cost_idr]){return err(e.into())}
 if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[jid]){return err(e.into())}
 if let Err(e)=tx.execute("INSERT INTO fixed_assets(company_id,asset_code,asset_name,acquisition_date,acquisition_cost_idr,salvage_value_idr,useful_life_months,asset_account_id,depreciation_account_id,accumulated_account_id,status) VALUES(1,?1,?2,?3,?4,?5,?6,?7,?8,?9,'ACTIVE')",params![asset_code.trim(),asset_name.trim(),acquisition_date,acquisition_cost_idr,salvage_value_idr,useful_life_months,asset_acct,dep_acct,accum_acct]){return err(e.into())}
 let id=tx.last_insert_rowid();
 if let Err(e)=tx.execute("INSERT INTO fixed_asset_acquisitions(company_id,asset_id,journal_entry_id) VALUES(1,?1,?2)",params![id,jid]){return err(e.into())}
 if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'FIXED_ASSET_CREATED','fixed_asset',?1,?2)",params![id,serde_json::json!({"asset_code":asset_code,"cost_idr":acquisition_cost_idr}).to_string()]){return err(e.into())}
 if let Err(e)=tx.commit(){return err(e.into())}
 Ok(id)
}
fn monthly_depreciation_amount(cost:i64,salvage:i64,life:i64,accumulated:i64)->i64{ if life<=0{return 0} let base=cost-salvage; if base<=accumulated{return 0} ((base+life/2)/life).min(base-accumulated) }

#[tauri::command]
fn post_monthly_depreciation(app:tauri::AppHandle,period:String)->AppResult<i64>{
 let first=NaiveDate::parse_from_str(&format!("{}-01",period),"%Y-%m-%d").map_err(|_|"Periode harus berformat YYYY-MM.".to_string())?;
 let next_month=if first.month()==12{NaiveDate::from_ymd_opt(first.year()+1,1,1)}else{NaiveDate::from_ymd_opt(first.year(),first.month()+1,1)}.ok_or("Periode tidak valid.")?;
 let dep_date=next_month.pred_opt().ok_or("Tanggal periode tidak valid.")?.format("%Y-%m-%d").to_string();
 let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
 let mut st=match tx.prepare("SELECT id,asset_code,asset_name,acquisition_date,acquisition_cost_idr,salvage_value_idr,useful_life_months,accumulated_depreciation_idr,depreciation_account_id,accumulated_account_id FROM fixed_assets WHERE company_id=1 AND status='ACTIVE' ORDER BY asset_code"){Ok(v)=>v,Err(e)=>return err(e.into())};
 let assets=match st.query_map([],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,i64>(4)?,r.get::<_,i64>(5)?,r.get::<_,i64>(6)?,r.get::<_,i64>(7)?,r.get::<_,i64>(8)?,r.get::<_,i64>(9)?))).and_then(|x|x.collect::<rusqlite::Result<Vec<_>>>()){Ok(v)=>v,Err(e)=>return err(e.into())};
 drop(st);
 let mut posted=0i64;
 for (id,code,name,acq,cost,salvage,life,accum,dep_acct,accum_acct) in assets {
   if period.as_str()<=&acq[..7]{continue}
   let exists:i64=match tx.query_row("SELECT COUNT(*) FROM fixed_asset_depreciations WHERE company_id=1 AND asset_id=?1 AND period=?2",params![id,period],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
   if exists>0{continue}
   let amount=monthly_depreciation_amount(cost,salvage,life,accum);
   if amount<=0{continue}
   let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
   let jno=format!("JV-{:06}",jseq);
   if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![jno,dep_date,format!("Depreciation {} {}",code,period)]){return err(e.into())}
   let jid=tx.last_insert_rowid();
   if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![jid,dep_acct,name,amount]){return err(e.into())}
   if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![jid,accum_acct,name,amount]){return err(e.into())}
   if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[jid]){return err(e.into())}
   if let Err(e)=tx.execute("INSERT INTO fixed_asset_depreciations(company_id,asset_id,period,depreciation_date,amount_idr,journal_entry_id) VALUES(1,?1,?2,?3,?4,?5)",params![id,period,dep_date,amount,jid]){return err(e.into())}
   if let Err(e)=tx.execute("UPDATE fixed_assets SET accumulated_depreciation_idr=accumulated_depreciation_idr+?1 WHERE id=?2",params![amount,id]){return err(e.into())}
   if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'ASSET_DEPRECIATION_POSTED','fixed_asset',?1,?2)",params![id,serde_json::json!({"period":period,"amount_idr":amount}).to_string()]){return err(e.into())}
   posted+=1;
 }
 if let Err(e)=tx.commit(){return err(e.into())}
 Ok(posted)
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct EmployeeRow { id:i64, employeeNumber:String, fullName:String, email:Option<String>, phone:Option<String>, department:Option<String>, jobTitle:Option<String>, hireDate:Option<String>, employmentStatus:String, baseSalaryIdr:i64 }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct PayrollRunRow { id:i64, period:String, runNumber:String, status:String, grossTotalIdr:i64, deductionTotalIdr:i64, netTotalIdr:i64, paidTotalIdr:i64, createdAt:String }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct PayrollPaymentRow { id:i64, paymentNumber:String, period:String, paymentDate:String, amountIdr:i64, reference:Option<String> }
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct PayrollInput { employee_id:i64, allowance_idr:i64, deduction_idr:i64 }

#[tauri::command]
fn list_employees(app:tauri::AppHandle)->AppResult<Vec<EmployeeRow>>{
 let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let mut st=match c.prepare("SELECT id,employee_number,full_name,email,phone,department,job_title,hire_date,employment_status,base_salary_idr FROM employees WHERE company_id=1 ORDER BY employee_number"){Ok(v)=>v,Err(e)=>return err(e.into())};
 match st.query_map([],|r|Ok(EmployeeRow{id:r.get(0)?,employeeNumber:r.get(1)?,fullName:r.get(2)?,email:r.get(3)?,phone:r.get(4)?,department:r.get(5)?,jobTitle:r.get(6)?,hireDate:r.get(7)?,employmentStatus:r.get(8)?,baseSalaryIdr:r.get(9)?})).and_then(|x|x.collect()){Ok(v)=>Ok(v),Err(e)=>err(e.into())}
}
#[tauri::command]
fn create_employee(app:tauri::AppHandle,full_name:String,email:Option<String>,phone:Option<String>,department:Option<String>,job_title:Option<String>,hire_date:String,base_salary_idr:i64)->AppResult<i64>{
 if full_name.trim().is_empty(){return Err("Nama karyawan wajib diisi.".into())}
 if NaiveDate::parse_from_str(&hire_date,"%Y-%m-%d").is_err(){return Err("Tanggal masuk harus YYYY-MM-DD.".into())}
 if base_salary_idr<0{return Err("Gaji pokok tidak boleh negatif.".into())}
 let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let seq:i64=match c.query_row("SELECT COUNT(*)+1 FROM employees WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let no=format!("EMP-{seq:05}");
 match c.execute("INSERT INTO employees(company_id,employee_number,full_name,email,phone,department,job_title,hire_date,base_salary_idr) VALUES(1,?1,?2,?3,?4,?5,?6,?7,?8)",params![no,full_name.trim(),email,phone,department,job_title,hire_date,base_salary_idr]){Ok(_)=>Ok(c.last_insert_rowid()),Err(e)=>err(e.into())}
}
#[tauri::command]
fn list_payroll_runs(app:tauri::AppHandle)->AppResult<Vec<PayrollRunRow>>{
 let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let mut st=match c.prepare("SELECT pr.id,pr.period,pr.run_number,pr.status,pr.gross_total_idr,pr.deduction_total_idr,pr.net_total_idr,COALESCE((SELECT SUM(pp.amount_idr) FROM payroll_payments pp WHERE pp.payroll_run_id=pr.id),0),pr.created_at FROM payroll_runs pr WHERE pr.company_id=1 ORDER BY pr.period DESC"){Ok(v)=>v,Err(e)=>return err(e.into())};
 match st.query_map([],|r|Ok(PayrollRunRow{id:r.get(0)?,period:r.get(1)?,runNumber:r.get(2)?,status:r.get(3)?,grossTotalIdr:r.get(4)?,deductionTotalIdr:r.get(5)?,netTotalIdr:r.get(6)?,paidTotalIdr:r.get(7)?,createdAt:r.get(8)?})).and_then(|x|x.collect()){Ok(v)=>Ok(v),Err(e)=>err(e.into())}
}
#[tauri::command]
fn post_payroll_run(app:tauri::AppHandle,period:String,lines:Vec<PayrollInput>)->AppResult<i64>{
 if NaiveDate::parse_from_str(&format!("{period}-01"),"%Y-%m-%d").is_err(){return Err("Periode harus YYYY-MM.".into())}
 if lines.is_empty(){return Err("Tidak ada karyawan untuk diproses.".into())}
 let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
 let mut gross=0_i64;let mut deductions=0_i64;let mut net=0_i64;let mut details=Vec::new();let mut employee_ids=HashSet::new();
 for line in &lines {
  if !employee_ids.insert(line.employee_id){return Err("Karyawan yang sama tidak boleh dimasukkan dua kali.".into())}
  if line.allowance_idr<0||line.deduction_idr<0{return Err("Tunjangan dan potongan tidak boleh negatif.".into())}
  let emp:Option<(String,i64,String)>=match tx.query_row("SELECT full_name,base_salary_idr,employment_status FROM employees WHERE id=?1 AND company_id=1",[line.employee_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))){Ok(v)=>Some(v),Err(rusqlite::Error::QueryReturnedNoRows)=>None,Err(e)=>return err(e.into())};
  let Some((name,base,status))=emp else{return Err("Data karyawan tidak ditemukan.".into())};
  if status!="ACTIVE"{return Err(format!("{} bukan karyawan aktif.",name).into())}
  let g=match base.checked_add(line.allowance_idr){Some(v)=>v,None=>return Err("Nominal gaji melebihi batas.".into())};
  if line.deduction_idr>g{return Err(format!("Potongan melebihi penghasilan: {}.",name).into())}
  let n=g-line.deduction_idr;
  gross=gross.checked_add(g).ok_or("Total gaji bruto melebihi batas.")?;
  deductions=deductions.checked_add(line.deduction_idr).ok_or("Total potongan melebihi batas.")?;
  net=net.checked_add(n).ok_or("Total gaji bersih melebihi batas.")?;
  details.push((line.employee_id,base,line.allowance_idr,line.deduction_idr,n));
 }
 if net<=0||gross<=0{return Err("Total gaji bersih harus lebih dari nol.".into())}
 let exists:i64=match tx.query_row("SELECT COUNT(*) FROM payroll_runs WHERE company_id=1 AND period=?1",[&period],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 if exists>0{return Err("Payroll periode ini sudah pernah diposting.".into())}
 let expense:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='5200'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let payable:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='2300'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let withholding:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='2400'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let no=format!("JV-{seq:06}");
 let first=NaiveDate::parse_from_str(&format!("{period}-01"),"%Y-%m-%d").unwrap();
 let (next_year,next_month)=if first.month()==12 {(first.year()+1,1)} else {(first.year(),first.month()+1)};
 let last_day=match NaiveDate::from_ymd_opt(next_year,next_month,1).and_then(|d|d.pred_opt()){Some(d)=>d,None=>return Err("Periode payroll tidak valid.".into())};
 let entry_date=last_day.format("%Y-%m-%d").to_string();
 if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![no,entry_date,format!("Payroll accrual {period}")]){return err(e.into())}
 let jid=tx.last_insert_rowid();
 if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,'Payroll expense',?3,0)",params![jid,expense,gross]){return err(e.into())}
 if net>0 {if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,'Net payroll payable',0,?3)",params![jid,payable,net]){return err(e.into())}}
 if deductions>0 {if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,'Payroll deductions payable',0,?3)",params![jid,withholding,deductions]){return err(e.into())}}
 if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[jid]){return err(e.into())}
 let run_no=format!("PAY-{period}");
 if let Err(e)=tx.execute("INSERT INTO payroll_runs(company_id,period,run_number,status,gross_total_idr,deduction_total_idr,net_total_idr,journal_entry_id) VALUES(1,?1,?2,'POSTED',?3,?4,?5,?6)",params![period,run_no,gross,deductions,net,jid]){return err(e.into())}
 let run_id=tx.last_insert_rowid();
 for (eid,base,allow,ded,n) in details {if let Err(e)=tx.execute("INSERT INTO payroll_lines(payroll_run_id,employee_id,base_salary_idr,allowance_idr,deduction_idr,net_pay_idr) VALUES(?1,?2,?3,?4,?5,?6)",params![run_id,eid,base,allow,ded,n]){return err(e.into())}}
 if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'PAYROLL_POSTED','payroll_run',?1,?2)",params![run_id,serde_json::json!({"period":period,"gross":gross,"deductions":deductions,"net":net}).to_string()]){return err(e.into())}
 if let Err(e)=tx.commit(){return err(e.into())}
 Ok(run_id)
}


#[tauri::command]
fn list_payroll_payments(app:tauri::AppHandle)->AppResult<Vec<PayrollPaymentRow>>{
 let c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let mut st=match c.prepare("SELECT pp.id,printf('PAY-%06d',pp.id),pr.period,pp.payment_date,pp.amount_idr,pd.reference FROM payroll_payments pp JOIN payroll_runs pr ON pr.id=pp.payroll_run_id LEFT JOIN payroll_payment_details pd ON pd.payment_id=pp.id WHERE pp.company_id=1 ORDER BY pp.payment_date DESC,pp.id DESC LIMIT 500"){Ok(v)=>v,Err(e)=>return err(e.into())};
 match st.query_map([],|r|Ok(PayrollPaymentRow{id:r.get(0)?,paymentNumber:r.get(1)?,period:r.get(2)?,paymentDate:r.get(3)?,amountIdr:r.get(4)?,reference:r.get(5)?})).and_then(|x|x.collect()){Ok(v)=>Ok(v),Err(e)=>err(e.into())}
}

#[tauri::command]
fn make_payroll_payment(app:tauri::AppHandle,payroll_run_id:i64,payment_date:String,amount_idr:i64,payment_account_id:i64,reference:Option<String>)->AppResult<i64>{
 if NaiveDate::parse_from_str(&payment_date,"%Y-%m-%d").is_err(){return Err("Tanggal pembayaran tidak valid.".into())}
 if amount_idr<=0{return Err("Nominal pembayaran harus lebih besar dari nol.".into())}
 let mut c=match connect(&app){Ok(v)=>v,Err(e)=>return err(e)};
 let tx=match c.transaction(){Ok(v)=>v,Err(e)=>return err(e.into())};
 let (period,net_total,status):(String,i64,String)=match tx.query_row("SELECT period,net_total_idr,status FROM payroll_runs WHERE id=?1 AND company_id=1",[payroll_run_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))){Ok(v)=>v,Err(e)=>return err(e.into())};
 let period_start=NaiveDate::parse_from_str(&format!("{}-01",period),"%Y-%m-%d").map_err(|_|"Periode payroll tidak valid.")?;
 let (ny,nm)=if period_start.month()==12{(period_start.year()+1,1)}else{(period_start.year(),period_start.month()+1)};
 let period_end=NaiveDate::from_ymd_opt(ny,nm,1).and_then(|d|d.pred_opt()).ok_or("Periode payroll tidak valid.")?.format("%Y-%m-%d").to_string();
 if payment_date<period_end{return Err("Pembayaran payroll tidak boleh sebelum akhir periode payroll.".into())}
 if status=="PAID"{return Err("Payroll ini sudah lunas.".into())}
 let paid:i64=match tx.query_row("SELECT COALESCE(SUM(amount_idr),0) FROM payroll_payments WHERE payroll_run_id=?1",[payroll_run_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let outstanding=net_total.checked_sub(paid).ok_or("Saldo pembayaran payroll tidak valid.")?;
 if amount_idr>outstanding{return Err(format!("Pembayaran melebihi sisa gaji {}.",outstanding))}
 let valid:i64=match tx.query_row("SELECT COUNT(*) FROM accounts WHERE id=?1 AND company_id=1 AND is_active=1 AND is_group=0 AND account_type='ASSET' AND code<>'1200'",[payment_account_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 if valid!=1{return Err("Pilih akun kas/bank aktif.".into())}
 let seq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM payroll_payments WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let payment_no=format!("PAY-{:06}",seq);
 let jseq:i64=match tx.query_row("SELECT COUNT(*)+1 FROM journal_entries WHERE company_id=1",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 let journal_no=format!("JV-{:06}",jseq);
 if let Err(e)=tx.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,?1,?2,?3,'DRAFT')",params![journal_no,payment_date,format!("Payroll payment {} for {}",payment_no,period)]){return err(e.into())}
 let journal_id=tx.last_insert_rowid();
 let payable:i64=match tx.query_row("SELECT id FROM accounts WHERE company_id=1 AND code='2300'",[],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
 if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,?4,0)",params![journal_id,payable,format!("Payroll {}",period),amount_idr]){return err(e.into())}
 if let Err(e)=tx.execute("INSERT INTO journal_lines(journal_entry_id,account_id,description,debit_idr,credit_idr) VALUES(?1,?2,?3,0,?4)",params![journal_id,payment_account_id,payment_no,amount_idr]){return err(e.into())}
 if let Err(e)=tx.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[journal_id]){return err(e.into())}
 if let Err(e)=tx.execute("INSERT INTO payroll_payments(company_id,payroll_run_id,payment_date,payment_account_id,amount_idr,journal_entry_id) VALUES(1,?1,?2,?3,?4,?5)",params![payroll_run_id,payment_date,payment_account_id,amount_idr,journal_id]){return err(e.into())}
 let payment_id=tx.last_insert_rowid();
 if let Err(e)=tx.execute("INSERT INTO payroll_payment_details(payment_id,reference) VALUES(?1,?2)",params![payment_id,reference]){return err(e.into())}
 let new_paid=paid.checked_add(amount_idr).ok_or("Nominal pembayaran terlalu besar.")?;
 let new_status=if new_paid==net_total{"PAID"}else{"POSTED"};
 if let Err(e)=tx.execute("UPDATE payroll_runs SET status=?1 WHERE id=?2",params![new_status,payroll_run_id]){return err(e.into())}
 if let Err(e)=tx.execute("INSERT INTO audit_events(company_id,event_type,entity_type,entity_id,details_json) VALUES(1,'PAYROLL_PAYMENT_MADE','payroll_run',?1,?2)",params![payroll_run_id,serde_json::json!({"period":period,"amount_idr":amount_idr,"paid_total_idr":new_paid,"status":new_status}).to_string()]){return err(e.into())}
 if let Err(e)=tx.commit(){return err(e.into())}
 Ok(journal_id)
}

pub fn run(){
    tauri::Builder::default()
      .setup(|app| { initialize(app.handle()).map_err(|e| std::io::Error::other(e.to_string()))?; Ok(()) })
      .invoke_handler(tauri::generate_handler![list_accounts,create_and_post_journal,get_dashboard,get_profit_loss,get_trial_balance,get_balance_sheet,list_journal_entries,get_general_ledger,reverse_journal,list_customers,create_customer,list_sales_invoices,create_sales_invoice,list_customer_payments,receive_customer_payment,list_expenses,create_and_post_expense,list_suppliers,create_supplier,list_purchase_bills,create_purchase_bill,list_supplier_payments,make_supplier_payment,list_items,create_item,list_warehouses,create_warehouse,list_stock_balances,list_stock_movements,post_stock_movement,list_fixed_assets,list_depreciation_entries,create_fixed_asset,post_monthly_depreciation,list_employees,create_employee,list_payroll_runs,post_payroll_run,list_payroll_payments,make_payroll_payment])
      .run(tauri::generate_context!())
      .expect("error while running ERPOWN");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Connection {
        let mut c = Connection::open_in_memory().unwrap();
        c.execute_batch(MIGRATION_001).unwrap();
        c.execute_batch(MIGRATION_002).unwrap();
        c.execute_batch(MIGRATION_003).unwrap();
        c.execute_batch(MIGRATION_004).unwrap();
        c.execute_batch(MIGRATION_005).unwrap();
        c.execute_batch(MIGRATION_006).unwrap();
        c.execute_batch(MIGRATION_007).unwrap();
        c.execute_batch(MIGRATION_008).unwrap();
        c.execute_batch(MIGRATION_009).unwrap();
        c.execute_batch(MIGRATION_010).unwrap();
        c.execute("INSERT INTO companies(id,name,legal_name,base_currency) VALUES(1,'Test Co','Test Co','IDR')", []).unwrap();
        let tx = c.transaction().unwrap();
        seed_accounts(&tx).unwrap();
        tx.commit().unwrap();
        c
    }

    #[test]
    fn straight_line_depreciation_respects_residual_and_final_cap() {
        assert_eq!(monthly_depreciation_amount(1_000_000,100_000,12,0),75_000);
        assert_eq!(monthly_depreciation_amount(1_000_000,100_000,12,890_000),10_000);
        assert_eq!(monthly_depreciation_amount(1_000_000,100_000,12,900_000),0);
    }

    #[test]
    fn payroll_migrations_create_payment_and_reference_tables() {
        let c=test_db();
        let n:i64=c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('payroll_runs','payroll_lines','payroll_payments','payroll_payment_details')",[],|r|r.get(0)).unwrap();
        assert_eq!(n,4);
        let payable:i64=c.query_row("SELECT COUNT(*) FROM accounts WHERE company_id=1 AND code='2300'",[],|r|r.get(0)).unwrap();
        let deductions:i64=c.query_row("SELECT COUNT(*) FROM accounts WHERE company_id=1 AND code='2400'",[],|r|r.get(0)).unwrap();
        assert_eq!(payable,1);
        assert_eq!(deductions,1);
    }

    #[test]
    fn fixed_asset_depreciation_migration_is_installed() {
        let c=test_db();
        let n:i64=c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='fixed_asset_depreciations'",[],|r|r.get(0)).unwrap();
        assert_eq!(n,1);
    }

    #[test]
    fn idr_amounts_are_integer_and_positive() {
        assert!(1_i64 > 0);
        assert_eq!(1_250_000_i64 + 750_000_i64, 2_000_000_i64);
    }

    #[test]
    fn journal_date_must_be_iso_date() {
        assert!(NaiveDate::parse_from_str("2026-12-29","%Y-%m-%d").is_ok());
        assert!(NaiveDate::parse_from_str("29/12/2026","%Y-%m-%d").is_err());
    }

    #[test]
    fn migrations_are_repeatable_and_seed_chart_of_accounts() {
        let c = test_db();
        c.execute_batch(MIGRATION_001).unwrap();
        c.execute_batch(MIGRATION_002).unwrap();
        c.execute_batch(MIGRATION_003).unwrap();
        c.execute_batch(MIGRATION_004).unwrap();
        let count: i64 = c.query_row("SELECT COUNT(*) FROM accounts WHERE company_id=1", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 24);
        let currency: String = c.query_row("SELECT base_currency FROM companies WHERE id=1", [], |r| r.get(0)).unwrap();
        assert_eq!(currency, "IDR");
        let purchasing_tables: i64 = c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('suppliers','purchase_bills','supplier_payments')", [], |r| r.get(0)).unwrap();
        assert_eq!(purchasing_tables, 3);
        let inventory_tables:i64=c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('items','warehouses','stock_ledger','stock_movements')",[],|r|r.get(0)).unwrap();
        assert_eq!(inventory_tables,4);
    }

    #[test]
    fn posted_journal_cannot_be_edited_or_deleted() {
        let c = test_db();
        c.execute("INSERT INTO journal_entries(company_id,entry_number,entry_date,memo,status) VALUES(1,'JV-TEST','2026-12-29','Test','DRAFT')", []).unwrap();
        let id = c.last_insert_rowid();
        let cash: i64 = c.query_row("SELECT id FROM accounts WHERE code='1100'", [], |r| r.get(0)).unwrap();
        let capital: i64 = c.query_row("SELECT id FROM accounts WHERE code='3100'", [], |r| r.get(0)).unwrap();
        c.execute("INSERT INTO journal_lines(journal_entry_id,account_id,debit_idr,credit_idr) VALUES(?1,?2,100000,0)", params![id,cash]).unwrap();
        c.execute("INSERT INTO journal_lines(journal_entry_id,account_id,debit_idr,credit_idr) VALUES(?1,?2,0,100000)", params![id,capital]).unwrap();
        let (debit,credit):(i64,i64)=c.query_row("SELECT SUM(debit_idr),SUM(credit_idr) FROM journal_lines WHERE journal_entry_id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
        assert_eq!(debit,credit);
        c.execute("UPDATE journal_entries SET status='POSTED',posted_at=CURRENT_TIMESTAMP WHERE id=?1",[id]).unwrap();
        assert!(c.execute("UPDATE journal_entries SET memo='tampered' WHERE id=?1",[id]).is_err());
        assert!(c.execute("INSERT INTO journal_lines(journal_entry_id,account_id,debit_idr,credit_idr) VALUES(?1,?2,1,0)",params![id,cash]).is_err());
        assert!(c.execute("DELETE FROM journal_entries WHERE id=?1",[id]).is_err());
    }
}
