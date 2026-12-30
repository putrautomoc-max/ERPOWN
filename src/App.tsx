import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { Activity, ArrowDownLeft, ArrowUpRight, BookOpen, Boxes, BriefcaseBusiness, ChartNoAxesCombined, ChevronDown, CircleHelp, FileChartColumn, FileText, LayoutDashboard, Package, Plus, RefreshCw, Search, Settings, ShoppingCart, Wallet } from "lucide-react";

type Summary = { revenue: number; expenses: number; net_profit: number; margin: number; months: { month: string; revenue: number; expenses: number }[] };
type Account = { id: number; code: string; name: string; account_type: string; normal_balance: string };
type ReportRow = { code: string; name: string; amount: number };
type JournalEntry = { id:number; entryNumber:string; entryDate:string; memo:string; amount:number; status:string };
type Customer = { id:number; customerCode:string; name:string; email?:string|null; phone?:string|null; address?:string|null };
type SalesInvoice = { id:number; invoiceNumber:string; customerName:string; invoiceDate:string; dueDate?:string|null; totalIdr:number; paidIdr:number; status:string };
type CustomerPayment = { id:number; paymentNumber:string; invoiceNumber:string; customerName:string; paymentDate:string; amountIdr:number; reference?:string|null };
type ExpenseRow = { id:number; expenseNumber:string; expenseDate:string; description:string; accountName:string; amountIdr:number; status:string };
type Supplier = { id:number; supplierCode:string; name:string; email?:string|null; phone?:string|null };
type PurchaseBill = { id:number; billNumber:string; supplierName:string; billDate:string; dueDate?:string|null; description:string; totalIdr:number; paidIdr:number; status:string };
type SupplierPayment = { id:number; paymentNumber:string; billNumber:string; supplierName:string; paymentDate:string; amountIdr:number; reference?:string|null };
type InventoryItem = { id:number; itemCode:string; name:string; itemType:string; stockUom:string; defaultSalesPriceIdr:number; defaultPurchasePriceIdr:number };
type Warehouse = { id:number; warehouseCode:string; name:string };
type StockBalance = { itemId:number; itemCode:string; itemName:string; warehouseId:number; warehouseName:string; qtyMilli:number; stockValueIdr:number; averageCostIdr:number };
type StockMovement = { id:number; movementNumber:string; movementDate:string; itemName:string; warehouseName:string; movementType:string; qtyMilli:number; unitCostIdr:number; totalCostIdr:number; notes?:string|null };
type FixedAsset = { id:number; assetCode:string; assetName:string; acquisitionDate:string; acquisitionCostIdr:number; salvageValueIdr:number; usefulLifeMonths:number; accumulatedDepreciationIdr:number; bookValueIdr:number; status:string };
type DepreciationEntry = { id:number; assetCode:string; assetName:string; period:string; depreciationDate:string; amountIdr:number; journalEntryId:number };
type Employee = {
  id:number; employeeNumber:string; fullName:string; email?:string|null; phone?:string|null;
  department?:string|null; jobTitle?:string|null; hireDate?:string|null; employmentStatus:string; baseSalaryIdr:number;
};
type PayrollRun = { id:number; period:string; runNumber:string; status:string; grossTotalIdr:number; deductionTotalIdr:number; netTotalIdr:number; paidTotalIdr:number; createdAt:string };
type PayrollPayment = { id:number; paymentNumber:string; period:string; paymentDate:string; amountIdr:number; reference?:string|null };
const money = (n: number) => new Intl.NumberFormat("id-ID", { style: "currency", currency: "IDR", maximumFractionDigits: 0 }).format(n || 0);
const today = new Date();
const monthStart = new Date(today.getFullYear(), today.getMonth(), 1).toISOString().slice(0,10);
const dateEnd = today.toISOString().slice(0,10);

export default function App() {
  const [page, setPage] = useState("Dashboard");
  const [start, setStart] = useState(monthStart);
  const [end, setEnd] = useState(dateEnd);
  const [summary, setSummary] = useState<Summary>({ revenue: 0, expenses: 0, net_profit: 0, margin: 0, months: [] });
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [report, setReport] = useState<ReportRow[]>([]);
  const [journals, setJournals] = useState<JournalEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [message, setMessage] = useState("");
  const [search, setSearch] = useState("");
  const [showJournal, setShowJournal] = useState(false);
  const [memo, setMemo] = useState("");
  const [entryDate, setEntryDate] = useState(dateEnd);
  const [debitAccount, setDebitAccount] = useState("");
  const [creditAccount, setCreditAccount] = useState("");
  const [amount, setAmount] = useState("100000");
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [invoices, setInvoices] = useState<SalesInvoice[]>([]);
  const [payments, setPayments] = useState<CustomerPayment[]>([]);
  const [showPayment, setShowPayment] = useState(false);
  const [paymentInvoice, setPaymentInvoice] = useState("");
  const [paymentDate, setPaymentDate] = useState(dateEnd);
  const [paymentAmount, setPaymentAmount] = useState("");
  const [paymentAccount, setPaymentAccount] = useState("");
  const [paymentReference, setPaymentReference] = useState("");
  const [expenses, setExpenses] = useState<ExpenseRow[]>([]);
  const [showExpense, setShowExpense] = useState(false);
  const [expenseDate, setExpenseDate] = useState(dateEnd);
  const [expenseDescription, setExpenseDescription] = useState("");
  const [expenseAccount, setExpenseAccount] = useState("");
  const [expenseAmount, setExpenseAmount] = useState("");
  const [expensePaymentAccount, setExpensePaymentAccount] = useState("");
  const [showInvoice, setShowInvoice] = useState(false);
  const [customerName, setCustomerName] = useState("");
  const [customerEmail, setCustomerEmail] = useState("");
  const [customerPhone, setCustomerPhone] = useState("");
  const [invoiceCustomer, setInvoiceCustomer] = useState("");
  const [invoiceDate, setInvoiceDate] = useState(dateEnd);
  const [dueDate, setDueDate] = useState("");
  const [invoiceDescription, setInvoiceDescription] = useState("");
  const [invoiceQty, setInvoiceQty] = useState("1");
  const [invoicePrice, setInvoicePrice] = useState("100000");
  const [invoiceTax, setInvoiceTax] = useState("0");
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [purchaseBills, setPurchaseBills] = useState<PurchaseBill[]>([]);
  const [supplierPayments, setSupplierPayments] = useState<SupplierPayment[]>([]);
  const [showPurchaseBill, setShowPurchaseBill] = useState(false);
  const [showSupplierPayment, setShowSupplierPayment] = useState(false);
  const [supplierName, setSupplierName] = useState("");
  const [supplierEmail, setSupplierEmail] = useState("");
  const [supplierPhone, setSupplierPhone] = useState("");
  const [purchaseSupplier, setPurchaseSupplier] = useState("");
  const [purchaseDate, setPurchaseDate] = useState(dateEnd);
  const [purchaseDueDate, setPurchaseDueDate] = useState("");
  const [purchaseDescription, setPurchaseDescription] = useState("");
  const [purchaseAccount, setPurchaseAccount] = useState("");
  const [purchaseAmount, setPurchaseAmount] = useState("");
  const [supplierPaymentBill, setSupplierPaymentBill] = useState("");
  const [supplierPaymentDate, setSupplierPaymentDate] = useState(dateEnd);
  const [supplierPaymentAmount, setSupplierPaymentAmount] = useState("");
  const [supplierPaymentAccount, setSupplierPaymentAccount] = useState("");
  const [supplierPaymentReference, setSupplierPaymentReference] = useState("");
  const [items, setItems] = useState<InventoryItem[]>([]);
  const [warehouses, setWarehouses] = useState<Warehouse[]>([]);
  const [stockBalances, setStockBalances] = useState<StockBalance[]>([]);
  const [stockMovements, setStockMovements] = useState<StockMovement[]>([]);
  const [newItemCode, setNewItemCode] = useState("");
  const [newItemName, setNewItemName] = useState("");
  const [newItemUom, setNewItemUom] = useState("Unit");
  const [newWarehouseCode, setNewWarehouseCode] = useState("");
  const [newWarehouseName, setNewWarehouseName] = useState("");
  const [stockItem, setStockItem] = useState("");
  const [stockWarehouse, setStockWarehouse] = useState("");
  const [stockType, setStockType] = useState("RECEIPT");
  const [stockDate, setStockDate] = useState(dateEnd);
  const [stockQty, setStockQty] = useState("1");
  const [stockUnitCost, setStockUnitCost] = useState("0");
  const [stockCounterpart, setStockCounterpart] = useState("");
  const [stockNotes, setStockNotes] = useState("");
  const [fixedAssets, setFixedAssets] = useState<FixedAsset[]>([]);
  const [depreciationEntries, setDepreciationEntries] = useState<DepreciationEntry[]>([]);
  const [showAssetForm, setShowAssetForm] = useState(false);
  const [assetCode, setAssetCode] = useState("");
  const [assetName, setAssetName] = useState("");
  const [assetDate, setAssetDate] = useState(dateEnd);
  const [assetCost, setAssetCost] = useState("");
  const [assetSalvage, setAssetSalvage] = useState("0");
  const [assetLife, setAssetLife] = useState("60");
  const [assetPaymentAccount, setAssetPaymentAccount] = useState("");
  const [depreciationPeriod, setDepreciationPeriod] = useState(dateEnd.slice(0,7));
  const [employees, setEmployees] = useState<Employee[]>([]);
  const [payrollRuns, setPayrollRuns] = useState<PayrollRun[]>([]);
  const [payrollPayments, setPayrollPayments] = useState<PayrollPayment[]>([]);
  const [showPayrollPayment, setShowPayrollPayment] = useState(false);
  const [payrollPaymentRun, setPayrollPaymentRun] = useState("");
  const [payrollPaymentDate, setPayrollPaymentDate] = useState(dateEnd);
  const [payrollPaymentAmount, setPayrollPaymentAmount] = useState("");
  const [payrollPaymentAccount, setPayrollPaymentAccount] = useState("");
  const [payrollPaymentReference, setPayrollPaymentReference] = useState("");
  const [showEmployeeForm, setShowEmployeeForm] = useState(false);
  const [employeeFullName, setEmployeeFullName] = useState("");
  const [employeeEmail, setEmployeeEmail] = useState("");
  const [employeePhone, setEmployeePhone] = useState("");
  const [employeeDepartment, setEmployeeDepartment] = useState("");
  const [employeeJobTitle, setEmployeeJobTitle] = useState("");
  const [employeeHireDate, setEmployeeHireDate] = useState(dateEnd);
  const [employeeSalary, setEmployeeSalary] = useState("");
  const [payrollPeriod, setPayrollPeriod] = useState(dateEnd.slice(0,7));
  const [payrollAdjustments, setPayrollAdjustments] = useState<Record<number,{allowance:string;deduction:string}>>({});

  const refresh = async () => {
    setLoading(true); setMessage("");
    try {
      const s = await invoke<Summary>("get_dashboard", { startDate: start, endDate: end });
      setSummary(s);
      const a = await invoke<Account[]>("list_accounts");
      setAccounts(a);
      if (!paymentAccount && a.length) setPaymentAccount(String(a.find(x => x.code === "1100")?.id ?? a[0].id));
      if (!expensePaymentAccount && a.length) setExpensePaymentAccount(String(a.find(x => x.code === "1100")?.id ?? a[0].id));
      if (!expenseAccount && a.length) setExpenseAccount(String(a.find(x => x.account_type === "EXPENSE" && x.code !== "5000")?.id ?? a[0].id));
      if (!purchaseAccount && a.length) setPurchaseAccount(String(a.find(x => x.account_type === "EXPENSE" && x.code !== "5000")?.id ?? a.find(x=>x.code==="1300")?.id ?? a[0].id));
      if (!supplierPaymentAccount && a.length) setSupplierPaymentAccount(String(a.find(x => x.code === "1100")?.id ?? a[0].id));
      if (!payrollPaymentAccount && a.length) setPayrollPaymentAccount(String(a.find(x => x.code === "1100")?.id ?? a[0].id));
      if (!debitAccount && a.length) setDebitAccount(String(a.find(x => x.account_type === "ASSET")?.id ?? a[0].id));
      if (!creditAccount && a.length) setCreditAccount(String(a.find(x => x.account_type === "INCOME")?.id ?? a[0].id));
      if (page === "Profit & Loss") setReport(await invoke<ReportRow[]>("get_profit_loss", { startDate: start, endDate: end }));
      if (page === "Trial Balance") setReport(await invoke<ReportRow[]>("get_trial_balance", { startDate: start, endDate: end }));
      if (page === "Balance Sheet") setReport(await invoke<ReportRow[]>("get_balance_sheet", { endDate: end }));
      if (page === "Accounting") setJournals(await invoke<JournalEntry[]>("list_journal_entries", { startDate: start, endDate: end }));
      if (page === "Expenses") setExpenses(await invoke<ExpenseRow[]>("list_expenses", { startDate: start, endDate: end }));
      if (page === "Inventory") {
        const [its,whs,balances,moves] = await Promise.all([
          invoke<InventoryItem[]>("list_items"),
          invoke<Warehouse[]>("list_warehouses"),
          invoke<StockBalance[]>("list_stock_balances"),
          invoke<StockMovement[]>("list_stock_movements", { startDate:start, endDate:end })
        ]);
        setItems(its); setWarehouses(whs); setStockBalances(balances); setStockMovements(moves);
        if (!stockItem && its.some(x=>x.itemType==="STOCK")) setStockItem(String(its.find(x=>x.itemType==="STOCK")!.id));
        if (!stockWarehouse && whs.length) setStockWarehouse(String(whs[0].id));
        if (!stockCounterpart && a.length) setStockCounterpart(String(a.find(x=>stockType==="RECEIPT" ? x.code==="1100" : x.code==="5100")?.id ?? a[0].id));
      }
      if (page === "Employees & Payroll") {
        const [es,prs,pps] = await Promise.all([invoke<Employee[]>("list_employees"),invoke<PayrollRun[]>("list_payroll_runs"),invoke<PayrollPayment[]>("list_payroll_payments")]);
        setEmployees(es); setPayrollRuns(prs); setPayrollPayments(pps);
        if (!payrollPaymentRun && prs.some(x=>x.status!=="PAID" && x.netTotalIdr>x.paidTotalIdr)) setPayrollPaymentRun(String(prs.find(x=>x.status!=="PAID" && x.netTotalIdr>x.paidTotalIdr)!.id));
      }
      if (page === "Fixed Assets") {
        const [assets,depreciations] = await Promise.all([
          invoke<FixedAsset[]>("list_fixed_assets"),
          invoke<DepreciationEntry[]>("list_depreciation_entries")
        ]);
        setFixedAssets(assets); setDepreciationEntries(depreciations);
        if (!assetPaymentAccount && a.length) setAssetPaymentAccount(String(a.find(x=>x.code==="1100")?.id ?? a[0].id));
      }
      if (page === "Purchasing") {
        const [ss,bills,pays] = await Promise.all([
          invoke<Supplier[]>("list_suppliers"),
          invoke<PurchaseBill[]>("list_purchase_bills", { startDate: start, endDate: end }),
          invoke<SupplierPayment[]>("list_supplier_payments", { startDate: start, endDate: end })
        ]);
        setSuppliers(ss); setPurchaseBills(bills); setSupplierPayments(pays);
        if (!purchaseSupplier && ss.length) setPurchaseSupplier(String(ss[0].id));
        if (!supplierPaymentBill && bills.some(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr)) setSupplierPaymentBill(String(bills.find(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr)!.id));
      }
      if (page === "Sales") {
        const [cs, inv, pays] = await Promise.all([
          invoke<Customer[]>("list_customers"),
          invoke<SalesInvoice[]>("list_sales_invoices", { startDate: start, endDate: end }),
          invoke<CustomerPayment[]>("list_customer_payments", { startDate: start, endDate: end })
        ]);
        setCustomers(cs); setInvoices(inv); setPayments(pays);
        if (!invoiceCustomer && cs.length) setInvoiceCustomer(String(cs[0].id));
        if (!paymentInvoice && inv.some(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr)) setPaymentInvoice(String(inv.find(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr)!.id));
      }
    } catch (e) { setMessage(String(e)); }
    finally { setLoading(false); }
  };
  useEffect(() => { void refresh(); }, [page, start, end]);
  const filteredAccounts = useMemo(() => accounts.filter(a => (a.code + " " + a.name).toLowerCase().includes(search.toLowerCase())), [accounts, search]);

  const saveEmployee = async (e: React.FormEvent) => {
    e.preventDefault();
    try { await invoke("create_employee",{fullName:employeeFullName,email:employeeEmail||null,phone:employeePhone||null,department:employeeDepartment||null,jobTitle:employeeJobTitle||null,hireDate:employeeHireDate,baseSalaryIdr:Number(employeeSalary)}); setShowEmployeeForm(false);setEmployeeFullName("");setEmployeeSalary("");setMessage("Employee saved.");await refresh(); } catch(err){setMessage(String(err));}
  };
  const makePayrollPayment = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("make_payroll_payment",{payrollRunId:Number(payrollPaymentRun),paymentDate:payrollPaymentDate,amountIdr:Number(payrollPaymentAmount),paymentAccountId:Number(payrollPaymentAccount),reference:payrollPaymentReference||null});
      setShowPayrollPayment(false);setPayrollPaymentAmount("");setPayrollPaymentReference("");setMessage("Payroll payment posted to the general ledger.");await refresh();
    } catch(err){setMessage(String(err));}
  };

  const postPayroll = async () => {
    const active=employees.filter(x=>x.employmentStatus==="ACTIVE");
    if(!active.length){setMessage("No active employees to process.");return;}
    try { await invoke("post_payroll_run",{period:payrollPeriod,lines:active.map(x=>({employeeId:x.id,allowanceIdr:Number(payrollAdjustments[x.id]?.allowance||0),deductionIdr:Number(payrollAdjustments[x.id]?.deduction||0)}))});setMessage("Payroll accrued and posted to the general ledger.");await refresh(); } catch(err){setMessage(String(err));}
  };

  const postJournal = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_and_post_journal", { entryDate, memo, debitAccountId: Number(debitAccount), creditAccountId: Number(creditAccount), amount: Number(amount) });
      setShowJournal(false); setMemo(""); setMessage("Journal entry berhasil diposting."); await refresh();
    } catch (err) { setMessage(String(err)); }
  };

  const saveCustomer = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_customer", {
        name: customerName,
        email: customerEmail || null,
        phone: customerPhone || null,
        address: null
      });
      setCustomerName("");
      setCustomerEmail("");
      setCustomerPhone("");
      setMessage("Customer saved.");
      await refresh();
    } catch (error) {
      setMessage(String(error));
    }
  };

  const postInvoice = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_sales_invoice", {
        customerId: Number(invoiceCustomer),
        invoiceDate,
        dueDate: dueDate || null,
        description: invoiceDescription,
        qtyMilli: Math.round(Number(invoiceQty) * 1000),
        unitPriceIdr: Number(invoicePrice),
        taxIdr: Number(invoiceTax)
      });
      setShowInvoice(false);
      setInvoiceDescription("");
      setMessage("Sales invoice posted to the general ledger.");
      await refresh();
    } catch (error) {
      setMessage(String(error));
    }
  };

  const postExpense = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_and_post_expense", {
        expenseDate,
        description: expenseDescription,
        accountId: Number(expenseAccount),
        amountIdr: Number(expenseAmount),
        paymentAccountId: Number(expensePaymentAccount)
      });
      setShowExpense(false);
      setExpenseDescription("");
      setExpenseAmount("");
      setMessage("Expense posted to the general ledger.");
      await refresh();
    } catch (error) {
      setMessage(String(error));
    }
  };

  const receivePayment = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("receive_customer_payment", {
        invoiceId: Number(paymentInvoice),
        paymentDate,
        amountIdr: Number(paymentAmount),
        paymentAccountId: Number(paymentAccount),
        reference: paymentReference || null
      });
      setShowPayment(false);
      setPaymentAmount("");
      setPaymentReference("");
      setMessage("Customer payment received and posted to the general ledger.");
      await refresh();
    } catch (error) {
      setMessage(String(error));
    }
  };


  const saveSupplier = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_supplier", { name:supplierName, email:supplierEmail||null, phone:supplierPhone||null });
      setSupplierName(""); setSupplierEmail(""); setSupplierPhone("");
      setMessage("Supplier saved."); await refresh();
    } catch (error) { setMessage(String(error)); }
  };

  const postPurchaseBill = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_purchase_bill", { supplierId:Number(purchaseSupplier), billDate:purchaseDate, dueDate:purchaseDueDate||null, description:purchaseDescription, accountId:Number(purchaseAccount), amountIdr:Number(purchaseAmount) });
      setShowPurchaseBill(false); setPurchaseDescription(""); setPurchaseAmount("");
      setMessage("Purchase bill posted to Accounts Payable and the general ledger."); await refresh();
    } catch (error) { setMessage(String(error)); }
  };

  const makeSupplierPayment = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("make_supplier_payment", { billId:Number(supplierPaymentBill), paymentDate:supplierPaymentDate, amountIdr:Number(supplierPaymentAmount), paymentAccountId:Number(supplierPaymentAccount), reference:supplierPaymentReference||null });
      setShowSupplierPayment(false); setSupplierPaymentAmount(""); setSupplierPaymentReference("");
      setMessage("Supplier payment posted to the general ledger."); await refresh();
    } catch (error) { setMessage(String(error)); }
  };


  const saveItem = async (e:React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_item",{itemCode:newItemCode,name:newItemName,itemType:"STOCK",stockUom:newItemUom,defaultSalesPriceIdr:0,defaultPurchasePriceIdr:0});
      setNewItemCode("");setNewItemName("");setMessage("Inventory item created.");await refresh();
    } catch(error){setMessage(String(error));}
  };
  const saveWarehouse = async (e:React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_warehouse",{warehouseCode:newWarehouseCode,name:newWarehouseName});
      setNewWarehouseCode("");setNewWarehouseName("");setMessage("Warehouse created.");await refresh();
    } catch(error){setMessage(String(error));}
  };
  const postStockMovement = async (e:React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("post_stock_movement",{movementDate:stockDate,itemId:Number(stockItem),warehouseId:Number(stockWarehouse),movementType:stockType,qtyMilli:Math.round(Number(stockQty)*1000),unitCostIdr:stockType==="RECEIPT"?Number(stockUnitCost):0,counterpartAccountId:Number(stockCounterpart),notes:stockNotes||null});
      setStockQty("1");setStockUnitCost("0");setStockNotes("");setMessage("Stock movement and accounting journal posted.");await refresh();
    } catch(error){setMessage(String(error));}
  };


  const saveFixedAsset = async (e:React.FormEvent) => {
    e.preventDefault();
    try {
      await invoke("create_fixed_asset",{assetCode,assetName,acquisitionDate:assetDate,acquisitionCostIdr:Number(assetCost),salvageValueIdr:Number(assetSalvage),usefulLifeMonths:Number(assetLife),paymentAccountId:Number(assetPaymentAccount)});
      setAssetCode("");setAssetName("");setAssetCost("");setAssetSalvage("0");setShowAssetForm(false);
      setMessage("Fixed asset acquisition posted to the general ledger.");await refresh();
    } catch(error){setMessage(String(error));}
  };
  const runDepreciation = async () => {
    if(!window.confirm("Post straight-line depreciation for all eligible active assets for "+depreciationPeriod+"? This creates permanent journal entries.")) return;
    try {
      const count=await invoke<number>("post_monthly_depreciation",{period:depreciationPeriod});
      setMessage(count+" asset depreciation entries posted. Existing periods are skipped.");await refresh();
    } catch(error){setMessage(String(error));}
  };

  const reverseJournal = async (entry: JournalEntry) => {
    const reason = window.prompt(`Reason for reversing ${entry.entryNumber}:`);
    if (!reason?.trim()) return;
    try {
      await invoke("reverse_journal", { entryId: entry.id, reason });
      setMessage(`Journal ${entry.entryNumber} successfully reversed.`);
      await refresh();
    } catch (e) { setMessage(String(e)); }
  };

  const nav = [
    { group: "WORKSPACE", items: [{ name: "Dashboard", icon: LayoutDashboard }, { name: "Accounting", icon: Wallet }, { name: "Profit & Loss", icon: FileChartColumn }, { name: "Trial Balance", icon: BookOpen }, { name: "Balance Sheet", icon: ChartNoAxesCombined }] },
    { group: "OPERATIONS", items: [{ name: "Sales", icon: ShoppingCart }, { name: "Purchasing", icon: Package }, { name: "Inventory", icon: Boxes }, { name: "Expenses", icon: ArrowDownLeft }, { name: "Fixed Assets", icon: BriefcaseBusiness }, { name: "Employees & Payroll", icon: BriefcaseBusiness }] },
  ];
  const isReport = ["Profit & Loss", "Trial Balance", "Balance Sheet"].includes(page);
  const title = page === "Dashboard" ? "Business overview" : page;
  return <div className="app-shell">
    <aside className="sidebar">
      <div className="brand"><div className="brand-mark">E</div><div><strong>ERPOWN</strong><small>BUSINESS SUITE</small></div></div>
      <div className="company-switch"><div className="company-icon">BN</div><div><b>My Company</b><small>Indonesia · IDR</small></div><ChevronDown size={15}/></div>
      {nav.map(group => <div className="nav-group" key={group.group}><small>{group.group}</small>{group.items.map(item => <button key={item.name} className={page === item.name ? "nav-item active" : "nav-item"} onClick={() => setPage(item.name)}><item.icon size={17}/><span>{item.name}</span></button>)}</div>)}
      <div className="sidebar-bottom"><button className="nav-item"><Settings size={17}/>Settings</button><div className="profile"><div className="avatar">AD</div><div><b>Administrator</b><small>Local workspace</small></div></div></div>
    </aside>
    <main className="main">
      <header className="topbar"><div className="crumb">Workspace <span>/</span> {page}</div><div className="top-actions"><span className="offline"><i/> Offline-ready</span><button className="icon-btn" onClick={() => void refresh()} title="Refresh"><RefreshCw size={17}/></button><div className="avatar">AD</div></div></header>
      <section className="content">
        <div className="page-heading"><div><div className="eyebrow">FINANCE & OPERATIONS</div><h1>{title}</h1><p>{page === "Dashboard" ? "Ringkasan performa keuangan bisnis Anda." : "Monitor and manage your business records."}</p></div><div className="heading-actions"><button className="btn secondary" onClick={() => window.print()}><FileText size={16}/> Export PDF</button><button className="btn primary" onClick={() => page === "Sales" ? setShowInvoice(true) : page === "Expenses" ? setShowExpense(true) : page === "Purchasing" ? setShowPurchaseBill(true) : page === "Fixed Assets" ? setShowAssetForm(true) : page === "Employees & Payroll" ? setShowEmployeeForm(true) : setShowJournal(true)}><Plus size={17}/>{page === "Sales" ? "New Invoice" : page === "Expenses" ? "New Expense" : page === "Purchasing" ? "New Purchase Bill" : page === "Fixed Assets" ? "New Asset" : page === "Employees & Payroll" ? "New Employee" : "New Journal"}</button></div></div>
        <div className="filters"><label>FROM<input type="date" value={start} onChange={e => setStart(e.target.value)}/></label><label>TO<input type="date" value={end} onChange={e => setEnd(e.target.value)}/></label><button className="btn secondary small" onClick={() => void refresh()}><RefreshCw size={14}/> Apply filters</button><span className="updated">{loading ? "Updating…" : "Local database"}</span></div>
        {message && <div className="notice" role="status">{message}<button onClick={() => setMessage("")}>×</button></div>}
        {page === "Dashboard" && <>
          <div className="kpi-grid">
            <Kpi label="TOTAL REVENUE" value={money(summary.revenue)} delta="Posted income accounts" icon={<ArrowUpRight/>} tone="green"/>
            <Kpi label="TOTAL EXPENSES" value={money(summary.expenses)} delta="Posted expense accounts" icon={<ArrowDownLeft/>} tone="orange"/>
            <Kpi label="NET PROFIT" value={money(summary.net_profit)} delta="Revenue less expenses" icon={<Wallet/>} tone="blue"/>
            <Kpi label="PROFIT MARGIN" value={summary.margin.toFixed(1)+"%"} delta="Net profit / revenue" icon={<Activity/>} tone="purple"/>
          </div>
          <div className="dashboard-grid"><section className="panel chart-panel"><div className="panel-head"><div><h2>Revenue vs Expenses</h2><p>Monthly financial performance</p></div><span className="pill">IDR</span></div><div className="chart"><ResponsiveContainer width="100%" height="100%"><BarChart data={summary.months}><CartesianGrid strokeDasharray="3 3" vertical={false} stroke="#edf0f4"/><XAxis dataKey="month" axisLine={false} tickLine={false} tick={{fill:"#8792a2",fontSize:11}}/><YAxis axisLine={false} tickLine={false} tick={{fill:"#8792a2",fontSize:11}} tickFormatter={v => v >= 1000000 ? (v/1000000).toFixed(0)+"m" : String(v)}/><Tooltip formatter={(v) => money(Number(v))}/><Bar dataKey="revenue" name="Revenue" fill="#277d67" radius={[5,5,0,0]}/><Bar dataKey="expenses" name="Expenses" fill="#e7a45b" radius={[5,5,0,0]}/></BarChart></ResponsiveContainer></div></section>
          <section className="panel insight-panel"><div className="panel-head"><div><h2>Financial snapshot</h2><p>Selected reporting period</p></div><ChartNoAxesCombined size={18}/></div><div className="snapshot"><span>Net result</span><strong className={summary.net_profit >= 0 ? "positive" : "negative"}>{money(summary.net_profit)}</strong></div><div className="progress-row"><span>Revenue</span><b>{money(summary.revenue)}</b></div><div className="progress"><i style={{width:"100%"}}/></div><div className="progress-row"><span>Expenses ratio</span><b>{summary.revenue ? (summary.expenses/summary.revenue*100).toFixed(1)+"%" : "—"}</b></div><div className="progress"><i className="expense-progress" style={{width:Math.min(100, summary.revenue ? summary.expenses/summary.revenue*100 : 0)+"%"}}/></div><div className="insight-foot"><CircleHelp size={15}/> Figures include posted journal entries only.</div></section></div>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Chart of Accounts</h2><p>Account structure in your local company</p></div><div className="searchbox"><Search size={15}/><input placeholder="Search accounts…" value={search} onChange={e => setSearch(e.target.value)}/></div></div><div className="table-wrap"><table><thead><tr><th>ACCOUNT CODE</th><th>ACCOUNT NAME</th><th>TYPE</th><th>NORMAL BALANCE</th></tr></thead><tbody>{filteredAccounts.map(a => <tr key={a.id}><td className="mono">{a.code}</td><td>{a.name}</td><td><span className="type-pill">{a.account_type}</span></td><td>{a.normal_balance}</td></tr>)}</tbody></table>{!filteredAccounts.length && <div className="empty">No accounts found.</div>}</div></section>
        </>}
        {isReport && <section className="panel table-panel report-panel"><div className="panel-head"><div><h2>{page}</h2><p>Reporting period: {start} — {end}</p></div><span className="pill">IDR</span></div><div className="table-wrap"><table><thead><tr><th>ACCOUNT</th><th>DESCRIPTION</th><th className="right">BALANCE</th></tr></thead><tbody>{report.map((r,i) => <tr key={r.code+i}><td className="mono">{r.code}</td><td>{r.name}</td><td className="right mono">{money(r.amount)}</td></tr>)}</tbody><tfoot><tr><td colSpan={2}>TOTAL</td><td className="right mono">{money(report.reduce((n,r)=>n+r.amount,0))}</td></tr></tfoot></table>{!report.length && <div className="empty">No posted transactions in this period. Add a journal entry to populate the report.</div>}</div></section>}
        {page === "Sales" && <>
          <div className="dashboard-grid">
            <section className="panel">
              <div className="panel-head"><div><h2>Customers</h2><p>Customer master records</p></div><span className="pill">{customers.length} customers</span></div>
              <form className="customer-form" onSubmit={saveCustomer}>
                <label>Customer name<input value={customerName} onChange={e=>setCustomerName(e.target.value)} placeholder="Company or customer name" required/></label>
                <div className="form-grid"><label>Email<input type="email" value={customerEmail} onChange={e=>setCustomerEmail(e.target.value)} placeholder="name@example.com"/></label><label>Phone<input value={customerPhone} onChange={e=>setCustomerPhone(e.target.value)} placeholder="+62…"/></label></div>
                <button className="btn primary" type="submit"><Plus size={15}/> Add customer</button>
              </form>
              <div className="table-wrap"><table><thead><tr><th>CODE</th><th>CUSTOMER</th><th>PHONE</th></tr></thead><tbody>{customers.map(x=><tr key={x.id}><td className="mono">{x.customerCode}</td><td>{x.name}</td><td>{x.phone || "—"}</td></tr>)}</tbody></table>{!customers.length && <div className="empty">Add the first customer to start invoicing.</div>}</div>
            </section>
            <section className="panel insight-panel"><div className="panel-head"><div><h2>Sales workflow</h2><p>Invoices post directly to accounting.</p></div><ShoppingCart size={18}/></div><div className="snapshot"><span>Invoices in period</span><strong>{invoices.length}</strong></div><div className="snapshot"><span>Posted invoice value</span><strong>{money(invoices.filter(x=>x.status==="POSTED"||x.status==="PAID").reduce((n,x)=>n+x.totalIdr,0))}</strong></div><p className="muted">Posting creates Accounts Receivable, Sales Revenue and (if entered) Tax Payable journal lines in one database transaction.</p><button className="btn primary" onClick={()=>setShowInvoice(true)} disabled={!customers.length}><Plus size={15}/> Create sales invoice</button><button className="btn secondary" onClick={()=>setShowPayment(true)} disabled={!invoices.some(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr)}><Wallet size={15}/> Receive payment</button></section>
          </div>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Sales invoices</h2><p>Posted invoices for the selected date range</p></div><span className="pill">{invoices.length} invoices</span></div><div className="table-wrap"><table><thead><tr><th>INVOICE</th><th>CUSTOMER</th><th>DATE</th><th>DUE DATE</th><th className="right">TOTAL</th><th className="right">PAID</th><th className="right">OUTSTANDING</th><th>STATUS</th><th>ACTION</th></tr></thead><tbody>{invoices.map(x=><tr key={x.id}><td className="mono">{x.invoiceNumber}</td><td>{x.customerName}</td><td>{x.invoiceDate}</td><td>{x.dueDate || "—"}</td><td className="right mono">{money(x.totalIdr)}</td><td className="right mono">{money(x.paidIdr)}</td><td className="right mono">{money(x.totalIdr-x.paidIdr)}</td><td><span className="type-pill">{x.status}</span></td><td>{x.status==="POSTED" && x.totalIdr>x.paidIdr && <button className="btn secondary small" onClick={()=>{setPaymentInvoice(String(x.id));setShowPayment(true)}}>Receive</button>}</td></tr>)}</tbody></table>{!invoices.length && <div className="empty">No sales invoices in this period.</div>}</div></section>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Customer receipts</h2><p>Payments posted in the selected period</p></div><span className="pill">{payments.length} receipts</span></div><div className="table-wrap"><table><thead><tr><th>RECEIPT</th><th>INVOICE</th><th>CUSTOMER</th><th>DATE</th><th>REFERENCE</th><th className="right">AMOUNT</th></tr></thead><tbody>{payments.map(p=><tr key={p.id}><td className="mono">{p.paymentNumber}</td><td>{p.invoiceNumber}</td><td>{p.customerName}</td><td>{p.paymentDate}</td><td>{p.reference || "—"}</td><td className="right mono">{money(p.amountIdr)}</td></tr>)}</tbody></table>{!payments.length && <div className="empty">No receipts in this period.</div>}</div></section>
        </>}
 

        {page === "Purchasing" && <>
          <div className="dashboard-grid">
            <section className="panel">
              <div className="panel-head"><div><h2>Suppliers</h2><p>Supplier master records</p></div><span className="pill">{suppliers.length} suppliers</span></div>
              <form className="customer-form" onSubmit={saveSupplier}>
                <label>Supplier name<input value={supplierName} onChange={e=>setSupplierName(e.target.value)} placeholder="Supplier or vendor name" required/></label>
                <div className="form-grid"><label>Email<input type="email" value={supplierEmail} onChange={e=>setSupplierEmail(e.target.value)} placeholder="vendor@example.com"/></label><label>Phone<input value={supplierPhone} onChange={e=>setSupplierPhone(e.target.value)} placeholder="+62…"/></label></div>
                <button className="btn primary" type="submit"><Plus size={15}/> Add supplier</button>
              </form>
              <div className="table-wrap"><table><thead><tr><th>CODE</th><th>SUPPLIER</th><th>PHONE</th></tr></thead><tbody>{suppliers.map(x=><tr key={x.id}><td className="mono">{x.supplierCode}</td><td>{x.name}</td><td>{x.phone||"—"}</td></tr>)}</tbody></table>{!suppliers.length && <div className="empty">Add a supplier to start recording purchases.</div>}</div>
            </section>
            <section className="panel insight-panel"><div className="panel-head"><div><h2>Accounts payable</h2><p>Purchase bills post directly to the general ledger.</p></div><Package size={18}/></div><div className="snapshot"><span>Bills in period</span><strong>{purchaseBills.length}</strong></div><div className="snapshot"><span>Outstanding payable</span><strong>{money(purchaseBills.filter(x=>x.status==="POSTED").reduce((n,x)=>n+x.totalIdr-x.paidIdr,0))}</strong></div><p className="muted">Posting debits the selected expense or inventory account and credits Accounts Payable. Supplier payments debit Accounts Payable and credit cash/bank.</p><button className="btn primary" onClick={()=>setShowPurchaseBill(true)} disabled={!suppliers.length}><Plus size={15}/> Create purchase bill</button><button className="btn secondary" onClick={()=>setShowSupplierPayment(true)} disabled={!purchaseBills.some(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr)}><Wallet size={15}/> Pay supplier</button></section>
          </div>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Purchase bills</h2><p>Supplier invoices and outstanding balances.</p></div><span className="pill">{purchaseBills.length} bills</span></div><div className="table-wrap"><table><thead><tr><th>BILL</th><th>SUPPLIER</th><th>DATE</th><th>DUE DATE</th><th>DESCRIPTION</th><th className="right">TOTAL</th><th className="right">PAID</th><th className="right">OUTSTANDING</th><th>STATUS</th><th>ACTION</th></tr></thead><tbody>{purchaseBills.map(x=><tr key={x.id}><td className="mono">{x.billNumber}</td><td>{x.supplierName}</td><td>{x.billDate}</td><td>{x.dueDate||"—"}</td><td>{x.description}</td><td className="right mono">{money(x.totalIdr)}</td><td className="right mono">{money(x.paidIdr)}</td><td className="right mono">{money(x.totalIdr-x.paidIdr)}</td><td><span className="type-pill">{x.status}</span></td><td>{x.status==="POSTED" && x.totalIdr>x.paidIdr && <button className="btn secondary small" onClick={()=>{setSupplierPaymentBill(String(x.id));setShowSupplierPayment(true)}}>Pay</button>}</td></tr>)}</tbody></table>{!purchaseBills.length && <div className="empty">No purchase bills in this period.</div>}</div></section>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Supplier payments</h2><p>Payments made in the selected period.</p></div><span className="pill">{supplierPayments.length} payments</span></div><div className="table-wrap"><table><thead><tr><th>PAYMENT</th><th>BILL</th><th>SUPPLIER</th><th>DATE</th><th>REFERENCE</th><th className="right">AMOUNT</th></tr></thead><tbody>{supplierPayments.map(p=><tr key={p.id}><td className="mono">{p.paymentNumber}</td><td>{p.billNumber}</td><td>{p.supplierName}</td><td>{p.paymentDate}</td><td>{p.reference||"—"}</td><td className="right mono">{money(p.amountIdr)}</td></tr>)}</tbody></table>{!supplierPayments.length && <div className="empty">No supplier payments in this period.</div>}</div></section>
        </>}



        {page === "Fixed Assets" && <>
          <div className="dashboard-grid">
            <section className="panel insight-panel">
              <div className="panel-head"><div><h2>Fixed asset register</h2><p>Acquisition cost, accumulated depreciation and net book value.</p></div><BriefcaseBusiness size={19}/></div>
              <div className="snapshot"><span>Registered assets</span><strong>{fixedAssets.length}</strong></div>
              <div className="snapshot"><span>Gross asset cost</span><strong>{money(fixedAssets.reduce((n,x)=>n+x.acquisitionCostIdr,0))}</strong></div>
              <div className="snapshot"><span>Net book value</span><strong>{money(fixedAssets.reduce((n,x)=>n+x.bookValueIdr,0))}</strong></div>
              <p className="muted">Straight-line depreciation with residual value protection. Acquisition and monthly depreciation automatically create posted accounting journals.</p>
              <button className="btn primary" onClick={()=>setShowAssetForm(v=>!v)}><Plus size={15}/> Register fixed asset</button>
            </section>
            <section className="panel">
              <div className="panel-head"><div><h2>Monthly depreciation</h2><p>Post one monthly period for all eligible assets.</p></div><Activity size={19}/></div>
              <label>DEPRECIATION PERIOD<input type="month" value={depreciationPeriod} onChange={e=>setDepreciationPeriod(e.target.value)}/></label>
              <p className="muted">Depreciation starts in the month after acquisition. Duplicate periods are skipped; depreciation stops at the residual value.</p>
              <button className="btn primary" onClick={()=>void runDepreciation()} disabled={!fixedAssets.some(x=>x.status==="ACTIVE")}>Post monthly depreciation</button>
            </section>
          </div>
          {showAssetForm && <section className="panel">
            <div className="panel-head"><div><h2>Register new asset</h2><p>Acquisition is posted immediately as Debit Fixed Assets · Credit Cash/Bank.</p></div><button className="btn secondary small" onClick={()=>setShowAssetForm(false)}>Close</button></div>
            <form className="customer-form" onSubmit={saveFixedAsset}>
              <div className="form-grid"><label>ASSET CODE<input value={assetCode} onChange={e=>setAssetCode(e.target.value)} placeholder="FA-0001" required/></label><label>ASSET NAME<input value={assetName} onChange={e=>setAssetName(e.target.value)} placeholder="Office equipment" required/></label></div>
              <div className="form-grid"><label>ACQUISITION DATE<input type="date" value={assetDate} onChange={e=>setAssetDate(e.target.value)} required/></label><label>ACQUISITION COST (IDR)<input type="number" min="1" value={assetCost} onChange={e=>setAssetCost(e.target.value)} required/></label></div>
              <div className="form-grid"><label>RESIDUAL VALUE (IDR)<input type="number" min="0" value={assetSalvage} onChange={e=>setAssetSalvage(e.target.value)} required/></label><label>USEFUL LIFE (MONTHS)<input type="number" min="1" value={assetLife} onChange={e=>setAssetLife(e.target.value)} required/></label></div>
              <label>PAYMENT ACCOUNT<select value={assetPaymentAccount} onChange={e=>setAssetPaymentAccount(e.target.value)} required>{accounts.filter(a=>a.account_type==="ASSET"&&!["1200","1300","1500","1600"].includes(a.code)).map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label>
              <button className="btn primary" type="submit">Save and post acquisition</button>
            </form>
          </section>}
          <section className="panel table-panel"><div className="panel-head"><div><h2>Asset register</h2><p>Net book value is acquisition cost less posted depreciation.</p></div><span className="pill">{fixedAssets.length} assets</span></div><div className="table-wrap"><table><thead><tr><th>CODE</th><th>ASSET</th><th>ACQUIRED</th><th className="right">COST</th><th className="right">ACCUM. DEP.</th><th className="right">BOOK VALUE</th><th>LIFE</th><th>STATUS</th></tr></thead><tbody>{fixedAssets.map(x=><tr key={x.id}><td className="mono">{x.assetCode}</td><td>{x.assetName}</td><td>{x.acquisitionDate}</td><td className="right mono">{money(x.acquisitionCostIdr)}</td><td className="right mono">{money(x.accumulatedDepreciationIdr)}</td><td className="right mono">{money(x.bookValueIdr)}</td><td>{x.usefulLifeMonths} mo</td><td><span className="type-pill">{x.status}</span></td></tr>)}</tbody></table>{!fixedAssets.length&&<div className="empty">No fixed assets registered.</div>}</div></section>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Depreciation history</h2><p>Posted monthly depreciation journals.</p></div><span className="pill">{depreciationEntries.length} entries</span></div><div className="table-wrap"><table><thead><tr><th>PERIOD</th><th>ASSET</th><th>POSTING DATE</th><th className="right">AMOUNT</th><th>JOURNAL ID</th></tr></thead><tbody>{depreciationEntries.map(x=><tr key={x.id}><td className="mono">{x.period}</td><td><b>{x.assetCode}</b><br/>{x.assetName}</td><td>{x.depreciationDate}</td><td className="right mono">{money(x.amountIdr)}</td><td className="mono">#{x.journalEntryId}</td></tr>)}</tbody></table>{!depreciationEntries.length&&<div className="empty">No depreciation has been posted yet.</div>}</div></section>
        </>}

        {page === "Employees & Payroll" && <>
          <section className="panel table-panel">
            <div className="panel-head"><div><h2>Employee register</h2><p>Employee records and monthly base salaries.</p></div><span className="pill">{employees.length} employees</span></div>
            <div className="table-wrap"><table><thead><tr><th>EMPLOYEE NO.</th><th>NAME</th><th>DEPARTMENT</th><th>POSITION</th><th>HIRE DATE</th><th className="right">BASE SALARY</th><th>STATUS</th></tr></thead><tbody>{employees.map(x=><tr key={x.id}><td className="mono">{x.employeeNumber}</td><td>{x.fullName}</td><td>{x.department||"—"}</td><td>{x.jobTitle||"—"}</td><td>{x.hireDate||"—"}</td><td className="right mono">{money(x.baseSalaryIdr)}</td><td><span className="type-pill">{x.employmentStatus}</span></td></tr>)}</tbody></table>{!employees.length&&<div className="empty">No employees yet.</div>}</div>
            {showEmployeeForm&&<form className="customer-form" onSubmit={saveEmployee}><div className="form-grid"><label>FULL NAME<input required value={employeeFullName} onChange={e=>setEmployeeFullName(e.target.value)}/></label><label>EMAIL<input type="email" value={employeeEmail} onChange={e=>setEmployeeEmail(e.target.value)}/></label><label>PHONE<input value={employeePhone} onChange={e=>setEmployeePhone(e.target.value)}/></label><label>DEPARTMENT<input value={employeeDepartment} onChange={e=>setEmployeeDepartment(e.target.value)}/></label><label>JOB TITLE<input value={employeeJobTitle} onChange={e=>setEmployeeJobTitle(e.target.value)}/></label><label>HIRE DATE<input type="date" required value={employeeHireDate} onChange={e=>setEmployeeHireDate(e.target.value)}/></label><label>MONTHLY BASE SALARY (IDR)<input type="number" min="0" required value={employeeSalary} onChange={e=>setEmployeeSalary(e.target.value)}/></label></div><div className="modal-actions"><button className="btn primary" type="submit">Save employee</button><button className="btn secondary" type="button" onClick={()=>setShowEmployeeForm(false)}>Cancel</button></div></form>}
          </section>
          <section className="panel table-panel">
            <div className="panel-head"><div><h2>Monthly payroll</h2><p>Set manual allowances and deductions before posting accrual.</p></div><span className="pill">{employees.filter(x=>x.employmentStatus==="ACTIVE").length} active</span></div>
            <div className="toolbar"><label>PAYROLL PERIOD<input type="month" value={payrollPeriod} onChange={e=>setPayrollPeriod(e.target.value)}/></label><button className="btn primary" disabled={!employees.some(x=>x.employmentStatus==="ACTIVE")||payrollRuns.some(x=>x.period===payrollPeriod)} onClick={()=>void postPayroll()}>Post payroll accrual</button></div>
            <div className="table-wrap"><table><thead><tr><th>EMPLOYEE</th><th className="right">BASE SALARY</th><th>ALLOWANCE (IDR)</th><th>DEDUCTION (IDR)</th><th className="right">NET PAY</th></tr></thead><tbody>{employees.filter(x=>x.employmentStatus==="ACTIVE").map(x=>{const a=Number(payrollAdjustments[x.id]?.allowance||0),d=Number(payrollAdjustments[x.id]?.deduction||0);return <tr key={x.id}><td>{x.fullName}</td><td className="right mono">{money(x.baseSalaryIdr)}</td><td><input type="number" min="0" value={payrollAdjustments[x.id]?.allowance??"0"} onChange={e=>setPayrollAdjustments(p=>({...p,[x.id]:{allowance:e.target.value,deduction:p[x.id]?.deduction??"0"}}))}/></td><td><input type="number" min="0" value={payrollAdjustments[x.id]?.deduction??"0"} onChange={e=>setPayrollAdjustments(p=>({...p,[x.id]:{allowance:p[x.id]?.allowance??"0",deduction:e.target.value}}))}/></td><td className="right mono">{money(x.baseSalaryIdr+a-d)}</td></tr>})}</tbody></table></div>
            <p className="muted">Deductions are manual. PPh 21, BPJS, overtime and leave calculations are not automated. Posting records payroll expense and payables only; it does not transfer funds.</p>
          </section>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Payroll history</h2><p>Track accrued, paid and outstanding employee payroll.</p></div><span className="pill">{payrollRuns.length} runs</span></div><div className="table-wrap"><table><thead><tr><th>PERIOD</th><th>RUN</th><th>STATUS</th><th className="right">GROSS</th><th className="right">DEDUCTIONS</th><th className="right">NET</th><th className="right">PAID</th><th className="right">OUTSTANDING</th><th>ACTION</th></tr></thead><tbody>{payrollRuns.map(x=><tr key={x.id}><td>{x.period}</td><td className="mono">{x.runNumber}</td><td><span className="type-pill">{x.status}</span></td><td className="right mono">{money(x.grossTotalIdr)}</td><td className="right mono">{money(x.deductionTotalIdr)}</td><td className="right mono">{money(x.netTotalIdr)}</td><td className="right mono">{money(x.paidTotalIdr)}</td><td className="right mono">{money(x.netTotalIdr-x.paidTotalIdr)}</td><td>{x.status!== "PAID" ? <button className="btn secondary small" onClick={()=>{setPayrollPaymentRun(String(x.id));setPayrollPaymentAmount(String(x.netTotalIdr-x.paidTotalIdr));setShowPayrollPayment(true);}}>Pay</button> : <span className="muted">Settled</span>}</td></tr>)}</tbody></table>{!payrollRuns.length&&<div className="empty">No payroll runs posted yet.</div>}</div></section>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Payroll payment history</h2><p>Cash and bank disbursements against payroll payable.</p></div><span className="pill">{payrollPayments.length} payments</span></div><div className="table-wrap"><table><thead><tr><th>PAYMENT</th><th>PERIOD</th><th>DATE</th><th>REFERENCE</th><th className="right">AMOUNT</th></tr></thead><tbody>{payrollPayments.map(x=><tr key={x.id}><td className="mono">{x.paymentNumber}</td><td>{x.period}</td><td>{x.paymentDate}</td><td>{x.reference||"—"}</td><td className="right mono">{money(x.amountIdr)}</td></tr>)}</tbody></table>{!payrollPayments.length&&<div className="empty">No payroll payments recorded yet.</div>}</div></section>
        </>}
        {page === "Inventory" && <>
          <div className="dashboard-grid">
            <section className="panel">
              <div className="panel-head"><div><h2>Item master</h2><p>Stock-tracked inventory items</p></div><span className="pill">{items.length} items</span></div>
              <form className="customer-form" onSubmit={saveItem}>
                <div className="form-grid"><label>ITEM CODE<input value={newItemCode} onChange={e=>setNewItemCode(e.target.value)} placeholder="SKU-001" required/></label><label>UNIT<input value={newItemUom} onChange={e=>setNewItemUom(e.target.value)} required/></label></div>
                <label>ITEM NAME<input value={newItemName} onChange={e=>setNewItemName(e.target.value)} placeholder="Item name" required/></label>
                <button className="btn primary" type="submit"><Plus size={15}/> Add stock item</button>
              </form>
              <div className="table-wrap"><table><thead><tr><th>CODE</th><th>ITEM</th><th>UNIT</th></tr></thead><tbody>{items.map(x=><tr key={x.id}><td className="mono">{x.itemCode}</td><td>{x.name}</td><td>{x.stockUom}</td></tr>)}</tbody></table>{!items.length && <div className="empty">Create a stock item to begin.</div>}</div>
            </section>
            <section className="panel">
              <div className="panel-head"><div><h2>Warehouses</h2><p>Storage locations</p></div><span className="pill">{warehouses.length} warehouses</span></div>
              <form className="customer-form" onSubmit={saveWarehouse}>
                <div className="form-grid"><label>WAREHOUSE CODE<input value={newWarehouseCode} onChange={e=>setNewWarehouseCode(e.target.value)} placeholder="MAIN" required/></label><label>WAREHOUSE NAME<input value={newWarehouseName} onChange={e=>setNewWarehouseName(e.target.value)} placeholder="Main warehouse" required/></label></div>
                <button className="btn primary" type="submit"><Plus size={15}/> Add warehouse</button>
              </form>
              <div className="table-wrap"><table><thead><tr><th>CODE</th><th>WAREHOUSE</th></tr></thead><tbody>{warehouses.map(x=><tr key={x.id}><td className="mono">{x.warehouseCode}</td><td>{x.name}</td></tr>)}</tbody></table>{!warehouses.length && <div className="empty">Create a warehouse to begin.</div>}</div>
            </section>
          </div>
          <section className="panel">
            <div className="panel-head"><div><h2>Stock movement</h2><p>Receipts and issues post inventory value to the general ledger.</p></div><Package size={18}/></div>
            <form className="customer-form" onSubmit={postStockMovement}>
              <div className="form-grid"><label>MOVEMENT TYPE<select value={stockType} onChange={e=>{setStockType(e.target.value);const a2=accounts.find(a=>e.target.value==="RECEIPT"?a.code==="1100":a.code==="5100");if(a2)setStockCounterpart(String(a2.id));}}><option value="RECEIPT">Stock receipt</option><option value="ISSUE">Stock issue</option></select></label><label>DATE<input type="date" value={stockDate} onChange={e=>setStockDate(e.target.value)} required/></label></div>
              <div className="form-grid"><label>ITEM<select value={stockItem} onChange={e=>setStockItem(e.target.value)} required>{items.filter(x=>x.itemType==="STOCK").map(x=><option key={x.id} value={x.id}>{x.itemCode} — {x.name}</option>)}</select></label><label>WAREHOUSE<select value={stockWarehouse} onChange={e=>setStockWarehouse(e.target.value)} required>{warehouses.map(x=><option key={x.id} value={x.id}>{x.warehouseCode} — {x.name}</option>)}</select></label></div>
              <div className="form-grid"><label>QUANTITY<input type="number" min="0.001" step="0.001" value={stockQty} onChange={e=>setStockQty(e.target.value)} required/></label>{stockType==="RECEIPT" && <label>UNIT COST (IDR)<input type="number" min="0" step="1" value={stockUnitCost} onChange={e=>setStockUnitCost(e.target.value)} required/></label>}</div>
              <label>{stockType==="RECEIPT"?"CREDIT / SOURCE ACCOUNT":"DEBIT / EXPENSE ACCOUNT"}<select value={stockCounterpart} onChange={e=>setStockCounterpart(e.target.value)} required>{accounts.filter(a=>stockType==="RECEIPT"?(a.account_type==="ASSET"||a.account_type==="LIABILITY")&&a.code!=="1300":a.account_type==="EXPENSE").map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label>
              <label>NOTES<input value={stockNotes} onChange={e=>setStockNotes(e.target.value)} placeholder="Optional reference"/></label>
              <p className="muted">{stockType==="RECEIPT"?"Debit Inventory · Credit source account.": "Issue cost is calculated automatically using weighted-average valuation. Debit expense · Credit Inventory."}</p>
              <button className="btn primary" type="submit" disabled={!items.some(x=>x.itemType==="STOCK")||!warehouses.length}>Post stock movement</button>
            </form>
          </section>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Stock on hand</h2><p>Quantity and carrying value by item and warehouse.</p></div><span className="pill">{stockBalances.length} balances</span></div><div className="table-wrap"><table><thead><tr><th>ITEM</th><th>WAREHOUSE</th><th className="right">QTY</th><th className="right">AVG COST</th><th className="right">STOCK VALUE</th></tr></thead><tbody>{stockBalances.map(x=><tr key={x.itemId+"-"+x.warehouseId}><td><b>{x.itemCode}</b><br/>{x.itemName}</td><td>{x.warehouseName}</td><td className="right mono">{(x.qtyMilli/1000).toLocaleString("id-ID",{maximumFractionDigits:3})}</td><td className="right mono">{money(x.averageCostIdr)}</td><td className="right mono">{money(x.stockValueIdr)}</td></tr>)}</tbody></table>{!stockBalances.length && <div className="empty">No stock on hand yet.</div>}</div></section>
          <section className="panel table-panel"><div className="panel-head"><div><h2>Movement register</h2><p>Latest receipts and issues in the selected date range.</p></div><span className="pill">{stockMovements.length} movements</span></div><div className="table-wrap"><table><thead><tr><th>NUMBER</th><th>DATE</th><th>ITEM</th><th>WAREHOUSE</th><th>TYPE</th><th className="right">QTY</th><th className="right">VALUE</th></tr></thead><tbody>{stockMovements.map(x=><tr key={x.id}><td className="mono">{x.movementNumber}</td><td>{x.movementDate}</td><td>{x.itemName}</td><td>{x.warehouseName}</td><td><span className="type-pill">{x.movementType}</span></td><td className="right mono">{(x.qtyMilli/1000).toLocaleString("id-ID",{maximumFractionDigits:3})}</td><td className="right mono">{money(x.totalCostIdr)}</td></tr>)}</tbody></table>{!stockMovements.length && <div className="empty">No stock movements in this period.</div>}</div></section>
        </>}
        {page === "Expenses" && <section className="panel table-panel"><div className="panel-head"><div><h2>Expense register</h2><p>Expenses posted directly to cash/bank and the general ledger.</p></div><span className="pill">{expenses.length} expenses</span></div><div className="table-wrap"><table><thead><tr><th>EXPENSE NO.</th><th>DATE</th><th>DESCRIPTION</th><th>EXPENSE ACCOUNT</th><th className="right">AMOUNT</th><th>STATUS</th></tr></thead><tbody>{expenses.map(x=><tr key={x.id}><td className="mono">{x.expenseNumber}</td><td>{x.expenseDate}</td><td>{x.description}</td><td>{x.accountName}</td><td className="right mono">{money(x.amountIdr)}</td><td><span className="type-pill">{x.status}</span></td></tr>)}</tbody></table>{!expenses.length && <div className="empty">No expenses in this period. Create an expense to record it.</div>}</div></section>}

        {page === "Accounting" && <section className="panel table-panel"><div className="panel-head"><div><h2>Accounting workspace</h2><p>Maintain a balanced, auditable general ledger.</p></div><button className="btn primary" onClick={() => setShowJournal(true)}><Plus size={16}/> Create journal</button></div><div className="accounting-cards"><button onClick={() => setPage("Trial Balance")}><BookOpen/>Trial Balance</button><button onClick={() => setPage("Profit & Loss")}><FileChartColumn/>Profit & Loss</button><button onClick={() => setPage("Balance Sheet")}><ChartNoAxesCombined/>Balance Sheet</button></div><p className="muted">Only posted journal entries affect financial statements. Posted entries are immutable and must be reversed to correct them.</p><div className="panel-head journal-register-head"><div><h2>Journal register</h2><p>Latest entries in the selected date range (maximum 500).</p></div><span className="pill">{journals.length} entries</span></div><div className="table-wrap"><table><thead><tr><th>DATE</th><th>ENTRY NO.</th><th>DESCRIPTION</th><th>STATUS</th><th className="right">AMOUNT</th><th>ACTION</th></tr></thead><tbody>{journals.map(j=><tr key={j.id}><td>{j.entryDate}</td><td className="mono">{j.entryNumber}</td><td>{j.memo}</td><td><span className="type-pill">{j.status}</span></td><td className="right mono">{money(j.amount)}</td><td>{j.status === "POSTED" ? <button className="btn secondary small" onClick={() => void reverseJournal(j)}>Reverse</button> : "—"}</td></tr>)}</tbody></table>{!journals.length && <div className="empty">No journal entries in this period.</div>}</div></section>}
        {!["Dashboard","Accounting","Profit & Loss","Trial Balance","Balance Sheet","Sales","Purchasing","Inventory","Expenses","Fixed Assets","Employees & Payroll"].includes(page) && <section className="panel coming-soon"><div className="coming-icon"><Boxes size={26}/></div><h2>{page} module</h2><p>This module is scheduled for a later development milestone. Accounting reports are available now.</p></section>}
        <footer>ERPOWN <span>·</span> Local-first business management <span>·</span> All amounts in IDR</footer>
      </section>
    </main>
    {showInvoice && <div className="modal-backdrop" onMouseDown={e=>{if(e.target===e.currentTarget)setShowInvoice(false)}}><form className="modal" onSubmit={postInvoice}><div className="modal-head"><div><div className="eyebrow">ACCOUNTS RECEIVABLE</div><h2>New sales invoice</h2></div><button type="button" className="icon-btn" onClick={()=>setShowInvoice(false)}>×</button></div><label>CUSTOMER<select value={invoiceCustomer} onChange={e=>setInvoiceCustomer(e.target.value)} required>{customers.map(x=><option key={x.id} value={x.id}>{x.customerCode} — {x.name}</option>)}</select></label><div className="form-grid"><label>INVOICE DATE<input type="date" value={invoiceDate} onChange={e=>setInvoiceDate(e.target.value)} required/></label><label>DUE DATE<input type="date" value={dueDate} onChange={e=>setDueDate(e.target.value)}/></label></div><label>DESCRIPTION<input value={invoiceDescription} onChange={e=>setInvoiceDescription(e.target.value)} placeholder="Product or service description" required/></label><div className="form-grid"><label>QUANTITY<input type="number" min="0.001" step="0.001" value={invoiceQty} onChange={e=>setInvoiceQty(e.target.value)} required/></label><label>UNIT PRICE (IDR)<input type="number" min="0" step="1" value={invoicePrice} onChange={e=>setInvoicePrice(e.target.value)} required/></label></div><label>TAX (IDR)<input type="number" min="0" step="1" value={invoiceTax} onChange={e=>setInvoiceTax(e.target.value)} required/></label><div className="balanced-note"><span>Invoice total</span><b>{money(Math.round(Number(invoiceQty)*1000*Number(invoicePrice)/1000)+Number(invoiceTax||0))}</b></div><div className="modal-actions"><button type="button" className="btn secondary" onClick={()=>setShowInvoice(false)}>Cancel</button><button className="btn primary" type="submit">Post invoice</button></div></form></div>}



    {showPurchaseBill && <div className="modal-backdrop" onMouseDown={e=>{if(e.target===e.currentTarget)setShowPurchaseBill(false)}}><form className="modal" onSubmit={postPurchaseBill}><div className="modal-head"><div><div className="eyebrow">ACCOUNTS PAYABLE</div><h2>New purchase bill</h2></div><button type="button" className="icon-btn" onClick={()=>setShowPurchaseBill(false)}>×</button></div><label>SUPPLIER<select value={purchaseSupplier} onChange={e=>setPurchaseSupplier(e.target.value)} required>{suppliers.map(x=><option key={x.id} value={x.id}>{x.supplierCode} — {x.name}</option>)}</select></label><div className="form-grid"><label>BILL DATE<input type="date" value={purchaseDate} onChange={e=>setPurchaseDate(e.target.value)} required/></label><label>DUE DATE<input type="date" value={purchaseDueDate} onChange={e=>setPurchaseDueDate(e.target.value)}/></label></div><label>DESCRIPTION<input value={purchaseDescription} onChange={e=>setPurchaseDescription(e.target.value)} placeholder="Purchased goods or services" required/></label><label>POST TO ACCOUNT<select value={purchaseAccount} onChange={e=>setPurchaseAccount(e.target.value)} required>{accounts.filter(a=>a.account_type==="EXPENSE" && a.code!=="5000" || a.code==="1300").map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label><label>AMOUNT (IDR)<input type="number" min="1" step="1" value={purchaseAmount} onChange={e=>setPurchaseAmount(e.target.value)} required/></label><div className="balanced-note"><span>Posting</span><b>Debit selected account · Credit Accounts Payable</b></div><div className="modal-actions"><button type="button" className="btn secondary" onClick={()=>setShowPurchaseBill(false)}>Cancel</button><button className="btn primary" type="submit">Post purchase bill</button></div></form></div>}
    {showSupplierPayment && <div className="modal-backdrop" onMouseDown={e=>{if(e.target===e.currentTarget)setShowSupplierPayment(false)}}><form className="modal" onSubmit={makeSupplierPayment}><div className="modal-head"><div><div className="eyebrow">ACCOUNTS PAYABLE</div><h2>Pay supplier</h2></div><button type="button" className="icon-btn" onClick={()=>setShowSupplierPayment(false)}>×</button></div><label>PURCHASE BILL<select value={supplierPaymentBill} onChange={e=>setSupplierPaymentBill(e.target.value)} required>{purchaseBills.filter(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr).map(x=><option key={x.id} value={x.id}>{x.billNumber} — {x.supplierName} · Outstanding {money(x.totalIdr-x.paidIdr)}</option>)}</select></label><div className="form-grid"><label>PAYMENT DATE<input type="date" value={supplierPaymentDate} onChange={e=>setSupplierPaymentDate(e.target.value)} required/></label><label>AMOUNT (IDR)<input type="number" min="1" step="1" value={supplierPaymentAmount} onChange={e=>setSupplierPaymentAmount(e.target.value)} required/></label></div><label>PAY FROM<select value={supplierPaymentAccount} onChange={e=>setSupplierPaymentAccount(e.target.value)} required>{accounts.filter(a=>a.account_type==="ASSET" && a.code!=="1200").map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label><label>REFERENCE<input value={supplierPaymentReference} onChange={e=>setSupplierPaymentReference(e.target.value)} placeholder="Optional bank transfer reference"/></label><div className="balanced-note"><span>Posting</span><b>Debit Accounts Payable · Credit Cash/Bank</b></div><div className="modal-actions"><button type="button" className="btn secondary" onClick={()=>setShowSupplierPayment(false)}>Cancel</button><button className="btn primary" type="submit">Post payment</button></div></form></div>}

    {showExpense && <div className="modal-backdrop" onMouseDown={e=>{if(e.target===e.currentTarget)setShowExpense(false)}}><form className="modal" onSubmit={postExpense}><div className="modal-head"><div><div className="eyebrow">CASH & EXPENSES</div><h2>Record expense</h2></div><button type="button" className="icon-btn" onClick={()=>setShowExpense(false)}>×</button></div><label>EXPENSE DATE<input type="date" value={expenseDate} onChange={e=>setExpenseDate(e.target.value)} required/></label><label>DESCRIPTION<input value={expenseDescription} onChange={e=>setExpenseDescription(e.target.value)} placeholder="e.g. Electricity, animal feed, maintenance" required/></label><label>EXPENSE ACCOUNT<select value={expenseAccount} onChange={e=>setExpenseAccount(e.target.value)} required>{accounts.filter(a=>a.account_type==="EXPENSE" && a.code!=="5000").map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label><div className="form-grid"><label>AMOUNT (IDR)<input type="number" min="1" step="1" value={expenseAmount} onChange={e=>setExpenseAmount(e.target.value)} required/></label><label>PAID FROM<select value={expensePaymentAccount} onChange={e=>setExpensePaymentAccount(e.target.value)} required>{accounts.filter(a=>a.account_type==="ASSET" && a.code!=="1200").map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label></div><div className="balanced-note"><span>Posting</span><b>Debit Expense · Credit Cash/Bank</b></div><div className="modal-actions"><button type="button" className="btn secondary" onClick={()=>setShowExpense(false)}>Cancel</button><button className="btn primary" type="submit">Post expense</button></div></form></div>}
    {showPayment && <div className="modal-backdrop" onMouseDown={e=>{if(e.target===e.currentTarget)setShowPayment(false)}}><form className="modal" onSubmit={receivePayment}><div className="modal-head"><div><div className="eyebrow">ACCOUNTS RECEIVABLE</div><h2>Receive customer payment</h2></div><button type="button" className="icon-btn" onClick={()=>setShowPayment(false)}>×</button></div><label>INVOICE<select value={paymentInvoice} onChange={e=>setPaymentInvoice(e.target.value)} required>{invoices.filter(x=>x.status==="POSTED" && x.totalIdr>x.paidIdr).map(x=><option key={x.id} value={x.id}>{x.invoiceNumber} — {x.customerName} · Outstanding {money(x.totalIdr-x.paidIdr)}</option>)}</select></label><div className="form-grid"><label>PAYMENT DATE<input type="date" value={paymentDate} onChange={e=>setPaymentDate(e.target.value)} required/></label><label>AMOUNT (IDR)<input type="number" min="1" step="1" value={paymentAmount} onChange={e=>setPaymentAmount(e.target.value)} required/></label></div><label>DEPOSIT TO<select value={paymentAccount} onChange={e=>setPaymentAccount(e.target.value)} required>{accounts.filter(a=>a.account_type==="ASSET" && a.code!=="1200").map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label><label>REFERENCE / BANK NOTE<input value={paymentReference} onChange={e=>setPaymentReference(e.target.value)} placeholder="Optional transfer reference"/></label><div className="balanced-note"><span>Posting</span><b>Debit Cash/Bank · Credit Accounts Receivable</b></div><div className="modal-actions"><button type="button" className="btn secondary" onClick={()=>setShowPayment(false)}>Cancel</button><button className="btn primary" type="submit">Post receipt</button></div></form></div>}
    {showPayrollPayment && <div className="modal-backdrop" onMouseDown={e=>{if(e.target===e.currentTarget)setShowPayrollPayment(false)}}><form className="modal" onSubmit={makePayrollPayment}><div className="modal-head"><div><div className="eyebrow">PAYROLL DISBURSEMENT</div><h2>Pay employee payroll</h2></div><button type="button" className="icon-btn" onClick={()=>setShowPayrollPayment(false)}>×</button></div><label>PAYROLL RUN<select value={payrollPaymentRun} onChange={e=>{setPayrollPaymentRun(e.target.value);const run=payrollRuns.find(x=>x.id===Number(e.target.value));setPayrollPaymentAmount(run?String(run.netTotalIdr-run.paidTotalIdr):"");}} required>{payrollRuns.filter(x=>x.status!=="PAID"&&x.netTotalIdr>x.paidTotalIdr).map(x=><option key={x.id} value={x.id}>{x.runNumber} · Outstanding {money(x.netTotalIdr-x.paidTotalIdr)}</option>)}</select></label><div className="form-grid"><label>PAYMENT DATE<input type="date" value={payrollPaymentDate} onChange={e=>setPayrollPaymentDate(e.target.value)} required/></label><label>AMOUNT (IDR)<input type="number" min="1" step="1" value={payrollPaymentAmount} onChange={e=>setPayrollPaymentAmount(e.target.value)} required/></label></div><label>PAY FROM<select value={payrollPaymentAccount} onChange={e=>setPayrollPaymentAccount(e.target.value)} required>{accounts.filter(a=>a.account_type==="ASSET"&&a.code!=="1200").map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label><label>REFERENCE<input value={payrollPaymentReference} onChange={e=>setPayrollPaymentReference(e.target.value)} placeholder="Optional bank transfer reference"/></label><div className="balanced-note"><span>Posting</span><b>Debit Payroll Payable · Credit Cash/Bank</b></div><div className="modal-actions"><button type="button" className="btn secondary" onClick={()=>setShowPayrollPayment(false)}>Cancel</button><button className="btn primary" type="submit">Post payment</button></div></form></div>}
    {showJournal && <div className="modal-backdrop" onMouseDown={e => {if(e.target===e.currentTarget)setShowJournal(false)}}><form className="modal" onSubmit={postJournal}><div className="modal-head"><div><div className="eyebrow">GENERAL LEDGER</div><h2>New journal entry</h2></div><button type="button" className="icon-btn" onClick={() => setShowJournal(false)}>×</button></div><label>ENTRY DATE<input type="date" value={entryDate} onChange={e=>setEntryDate(e.target.value)} required/></label><label>DESCRIPTION<input value={memo} onChange={e=>setMemo(e.target.value)} placeholder="e.g. Initial capital, cash sale…" required/></label><div className="form-grid"><label>DEBIT ACCOUNT<select value={debitAccount} onChange={e=>setDebitAccount(e.target.value)} required>{accounts.map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label><label>CREDIT ACCOUNT<select value={creditAccount} onChange={e=>setCreditAccount(e.target.value)} required>{accounts.map(a=><option key={a.id} value={a.id}>{a.code} — {a.name}</option>)}</select></label></div><label>AMOUNT (IDR)<input type="number" min="1" step="1" value={amount} onChange={e=>setAmount(e.target.value)} required/></label><div className="balanced-note"><span>Debit = Credit</span><b>{money(Number(amount)||0)}</b></div><div className="modal-actions"><button type="button" className="btn secondary" onClick={()=>setShowJournal(false)}>Cancel</button><button className="btn primary" type="submit">Post journal</button></div></form></div>}
  </div>;
}
function Kpi({label,value,delta,icon,tone}:{label:string;value:string;delta:string;icon:React.ReactNode;tone:string}) { return <div className="kpi-card"><div className="kpi-top"><span>{label}</span><i className={"kpi-icon "+tone}>{icon}</i></div><strong>{value}</strong><small>{delta}</small></div>; }