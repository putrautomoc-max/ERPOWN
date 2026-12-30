use serde::{Deserialize, Serialize};

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Account {
    pub id:i64,
    pub code:String,
    pub name:String,
    pub account_type:String,
    pub normal_balance:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct MonthPoint {
    pub month:String,
    pub revenue:i64,
    pub expenses:i64,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Dashboard {
    pub revenue:i64,
    pub expenses:i64,
    pub net_profit:i64,
    pub margin:f64,
    pub months:Vec<MonthPoint>,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct ReportRow {
    pub code:String,
    pub name:String,
    pub amount:i64,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct JournalEntryRow {
    pub id:i64,
    pub entry_number:String,
    pub entry_date:String,
    pub memo:String,
    pub amount:i64,
    pub status:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct CustomerRow {
    pub id:i64,
    pub customer_code:String,
    pub name:String,
    pub email:Option<String>,
    pub phone:Option<String>,
    pub address:Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct SalesInvoiceRow {
    pub id:i64,
    pub invoice_number:String,
    pub customer_name:String,
    pub invoice_date:String,
    pub due_date:Option<String>,
    pub total_idr:i64,
    pub paid_idr:i64,
    pub status:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct CustomerPaymentRow {
    pub id:i64,
    pub payment_number:String,
    pub invoice_number:String,
    pub customer_name:String,
    pub payment_date:String,
    pub amount_idr:i64,
    pub reference:Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct ExpenseRow {
    pub id:i64,
    pub expense_number:String,
    pub expense_date:String,
    pub description:String,
    pub account_name:String,
    pub amount_idr:i64,
    pub status:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct SupplierRow {
    pub id:i64,
    pub supplier_code:String,
    pub name:String,
    pub email:Option<String>,
    pub phone:Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct PurchaseBillRow {
    pub id:i64,
    pub bill_number:String,
    pub supplier_name:String,
    pub bill_date:String,
    pub due_date:Option<String>,
    pub description:String,
    pub total_idr:i64,
    pub paid_idr:i64,
    pub status:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct SupplierPaymentRow {
    pub id:i64,
    pub payment_number:String,
    pub bill_number:String,
    pub supplier_name:String,
    pub payment_date:String,
    pub amount_idr:i64,
    pub reference:Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct ItemRow {
    pub id:i64,
    pub item_code:String,
    pub name:String,
    pub item_type:String,
    pub stock_uom:String,
    pub default_sales_price_idr:i64,
    pub default_purchase_price_idr:i64,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct WarehouseRow {
    pub id:i64,
    pub warehouse_code:String,
    pub name:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct StockBalanceRow {
    pub item_id:i64,
    pub item_code:String,
    pub item_name:String,
    pub warehouse_id:i64,
    pub warehouse_name:String,
    pub qty_milli:i64,
    pub stock_value_idr:i64,
    pub average_cost_idr:i64,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct StockMovementRow {
    pub id:i64,
    pub movement_number:String,
    pub movement_date:String,
    pub item_name:String,
    pub warehouse_name:String,
    pub movement_type:String,
    pub qty_milli:i64,
    pub unit_cost_idr:i64,
    pub total_cost_idr:i64,
    pub notes:Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct FixedAssetRow {
    pub id:i64,
    pub asset_code:String,
    pub asset_name:String,
    pub acquisition_date:String,
    pub acquisition_cost_idr:i64,
    pub salvage_value_idr:i64,
    pub useful_life_months:i64,
    pub accumulated_depreciation_idr:i64,
    pub book_value_idr:i64,
    pub status:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct DepreciationRow {
    pub id:i64,
    pub asset_code:String,
    pub asset_name:String,
    pub period:String,
    pub depreciation_date:String,
    pub amount_idr:i64,
    pub journal_entry_id:i64,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct EmployeeRow {
    pub id:i64,
    pub employeeNumber:String,
    pub fullName:String,
    pub email:Option<String>,
    pub phone:Option<String>,
    pub department:Option<String>,
    pub jobTitle:Option<String>,
    pub hireDate:Option<String>,
    pub employmentStatus:String,
    pub baseSalaryIdr:i64,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct PayrollRunRow {
    pub id:i64,
    pub period:String,
    pub runNumber:String,
    pub status:String,
    pub grossTotalIdr:i64,
    pub deductionTotalIdr:i64,
    pub netTotalIdr:i64,
    pub paidTotalIdr:i64,
    pub createdAt:String,
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct PayrollPaymentRow {
    pub id:i64,
    pub paymentNumber:String,
    pub period:String,
    pub paymentDate:String,
    pub amountIdr:i64,
    pub reference:Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
pub struct PayrollInput {
    pub employee_id:i64,
    pub allowance_idr:i64,
    pub deduction_idr:i64,
}
