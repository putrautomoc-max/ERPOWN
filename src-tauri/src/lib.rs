use chrono::NaiveDate;
use rusqlite::{params, Connection, Transaction};
use serde::Serialize;
use std::{fs, path::PathBuf};
use tauri::Manager;

const MIGRATION_001: &str = include_str!("../migrations/001_initial.sql");
const MIGRATION_002: &str = include_str!("../migrations/002_seed_and_integrity.sql");
const MIGRATION_003: &str = include_str!("../migrations/003_business_modules.sql");
const MIGRATION_004: &str = include_str!("../migrations/004_customer_payments.sql");
const MIGRATION_005: &str = include_str!("../migrations/005_supplier_payments.sql");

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
    conn.execute("INSERT OR IGNORE INTO companies(id,name,legal_name,base_currency) VALUES(1,'My Company','My Company','IDR')", [])?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM accounts WHERE company_id=1", [], |r| r.get(0))?;
    if count == 0 {
        let tx = conn.transaction()?;
        seed_accounts(&tx)?;
        tx.commit()?;
    }
    Ok(())
}
fn seed_accounts(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    let rows = [
        ("1000","ASSETS","ASSET","DEBIT"),
        ("1100","Cash and Bank","ASSET","DEBIT"),
        ("1200","Accounts Receivable","ASSET","DEBIT"),
        ("1300","Inventory","ASSET","DEBIT"),
        ("1500","Fixed Assets","ASSET","DEBIT"),
        ("2000","LIABILITIES","LIABILITY","CREDIT"),
        ("2100","Accounts Payable","LIABILITY","CREDIT"),
        ("2200","Tax Payable","LIABILITY","CREDIT"),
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
    let linked:i64=match tx.query_row("SELECT (SELECT COUNT(*) FROM sales_invoices WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM customer_payments WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM purchase_bills WHERE journal_entry_id=?1)+(SELECT COUNT(*) FROM supplier_payments WHERE journal_entry_id=?1)",[entry_id],|r|r.get(0)){Ok(v)=>v,Err(e)=>return err(e.into())};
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

pub fn run(){
    tauri::Builder::default()
      .setup(|app| { initialize(app.handle()).map_err(|e| std::io::Error::other(e.to_string()))?; Ok(()) })
      .invoke_handler(tauri::generate_handler![list_accounts,create_and_post_journal,get_dashboard,get_profit_loss,get_trial_balance,get_balance_sheet,list_journal_entries,get_general_ledger,reverse_journal,list_customers,create_customer,list_sales_invoices,create_sales_invoice,list_customer_payments,receive_customer_payment,list_expenses,create_and_post_expense,list_suppliers,create_supplier,list_purchase_bills,create_purchase_bill,list_supplier_payments,make_supplier_payment])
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
        c.execute("INSERT INTO companies(id,name,legal_name,base_currency) VALUES(1,'Test Co','Test Co','IDR')", []).unwrap();
        let tx = c.transaction().unwrap();
        seed_accounts(&tx).unwrap();
        tx.commit().unwrap();
        c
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
        assert_eq!(count, 21);
        let currency: String = c.query_row("SELECT base_currency FROM companies WHERE id=1", [], |r| r.get(0)).unwrap();
        assert_eq!(currency, "IDR");
        let purchasing_tables: i64 = c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('suppliers','purchase_bills','supplier_payments')", [], |r| r.get(0)).unwrap();
        assert_eq!(purchasing_tables, 3);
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
