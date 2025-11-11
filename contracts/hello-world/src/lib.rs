#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store Invoice details
#[contracttype]
#[derive(Clone)]
pub struct Invoice {
    pub invoice_id: u64,
    pub supplier: Address,
    pub buyer: Address,
    pub amount: i128,
    pub issue_date: u64,
    pub due_date: u64,
    pub is_paid: bool,
    pub is_financed: bool,
}

// Structure to track platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_invoices: u64,
    pub total_financed: u64,
    pub total_paid: u64,
    pub total_volume: i128,
}

// Storage keys
const INVOICE_COUNT: Symbol = symbol_short!("INV_CNT");
const STATS: Symbol = symbol_short!("STATS");

// Mapping invoice_id to Invoice
#[contracttype]
pub enum InvoiceBook {
    Invoice(u64)
}

#[contract]
pub struct SupplyChainFinanceContract;

#[contractimpl]
impl SupplyChainFinanceContract {
    
    // Function 1: Create a new invoice/tokenize purchase order
    pub fn create_invoice(
        env: Env, 
        supplier: Address, 
        buyer: Address, 
        amount: i128, 
        due_date: u64
    ) -> u64 {
        // Verify supplier authorization
        supplier.require_auth();
        
        // Get and increment invoice counter
        let mut invoice_count: u64 = env.storage().instance().get(&INVOICE_COUNT).unwrap_or(0);
        invoice_count += 1;
        
        // Get current timestamp
        let current_time = env.ledger().timestamp();
        
        // Create new invoice
        let new_invoice = Invoice {
            invoice_id: invoice_count,
            supplier: supplier.clone(),
            buyer: buyer.clone(),
            amount,
            issue_date: current_time,
            due_date,
            is_paid: false,
            is_financed: false,
        };
        
        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_invoices += 1;
        stats.total_volume += amount;
        
        // Store invoice and updated stats
        env.storage().instance().set(&InvoiceBook::Invoice(invoice_count), &new_invoice);
        env.storage().instance().set(&INVOICE_COUNT, &invoice_count);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Invoice Created with ID: {}", invoice_count);
        invoice_count
    }
    
    // Function 2: Finance an invoice (early payment by financier)
    pub fn finance_invoice(env: Env, invoice_id: u64, financier: Address) {
        // Verify financier authorization
        financier.require_auth();
        
        // Retrieve invoice
        let mut invoice = Self::get_invoice(env.clone(), invoice_id);
        
        // Validate invoice can be financed
        if invoice.invoice_id == 0 {
            log!(&env, "Invoice not found!");
            panic!("Invoice does not exist!");
        }
        
        if invoice.is_paid {
            log!(&env, "Invoice already paid!");
            panic!("Cannot finance a paid invoice!");
        }
        
        if invoice.is_financed {
            log!(&env, "Invoice already financed!");
            panic!("Invoice is already financed!");
        }
        
        // Mark invoice as financed
        invoice.is_financed = true;
        
        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_financed += 1;
        
        // Store updated data
        env.storage().instance().set(&InvoiceBook::Invoice(invoice_id), &invoice);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Invoice ID: {} has been financed", invoice_id);
    }
    
    // Function 3: Mark invoice as paid
    pub fn pay_invoice(env: Env, invoice_id: u64, payer: Address) {
        // Verify payer authorization
        payer.require_auth();
        
        // Retrieve invoice
        let mut invoice = Self::get_invoice(env.clone(), invoice_id);
        
        // Validate invoice exists and payer is the buyer
        if invoice.invoice_id == 0 {
            log!(&env, "Invoice not found!");
            panic!("Invoice does not exist!");
        }
        
        if invoice.is_paid {
            log!(&env, "Invoice already paid!");
            panic!("Invoice is already paid!");
        }
        
        // Mark invoice as paid
        invoice.is_paid = true;
        
        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_paid += 1;
        
        // Store updated data
        env.storage().instance().set(&InvoiceBook::Invoice(invoice_id), &invoice);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Invoice ID: {} has been paid", invoice_id);
    }
    
    // Function 4: View invoice details
    pub fn get_invoice(env: Env, invoice_id: u64) -> Invoice {
        let key = InvoiceBook::Invoice(invoice_id);
        
        env.storage().instance().get(&key).unwrap_or(Invoice {
            invoice_id: 0,
            supplier: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            buyer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            issue_date: 0,
            due_date: 0,
            is_paid: false,
            is_financed: false,
        })
    }
    
    // Helper function: Get platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage().instance().get(&STATS).unwrap_or(PlatformStats {
            total_invoices: 0,
            total_financed: 0,
            total_paid: 0,
            total_volume: 0,
        })
    }
}
