// CCR-019 - Sunshine Payroll Services
// Weekly paycheck calculator (one employee per run)

use std::io;

// ---------- Payroll rules (change them here) ----------
const OVERTIME_THRESHOLD: f64 = 40.0; // hours per week before overtime starts
const OVERTIME_MULTIPLIER: f64 = 1.5; // overtime is paid at 1.5 x the hourly rate
const TAX_RATE_PERCENT: f64 = 15.0; // flat tax rate on gross pay
const MAX_HOURS: f64 = 168.0; // hours in one week
const MAX_RATE: f64 = 1000.0; // sanity limit for an hourly rate

// ---------- Input ----------
fn read_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}

// ---------- Validation ----------
// Written as "is between" checks so NaN and infinity are rejected too.
fn is_valid_hours(hours: f64) -> bool {
    hours >= 0.0 && hours <= MAX_HOURS
}

fn is_valid_rate(rate: f64) -> bool {
    rate > 0.0 && rate <= MAX_RATE
}

// ---------- Payroll calculations (one task each) ----------
fn round_to_cents(amount: f64) -> f64 {
    let rounded = (amount * 100.0).round() / 100.0;
    if rounded == 0.0 {
        0.0 // avoids printing "-0.00"
    } else {
        rounded
    }
}

fn calculate_regular_pay(hours: f64, rate: f64) -> f64 {
    let regular_hours = if hours > OVERTIME_THRESHOLD {
        OVERTIME_THRESHOLD
    } else {
        hours
    };
    round_to_cents(regular_hours * rate)
}

fn calculate_overtime_pay(hours: f64, rate: f64) -> f64 {
    if hours > OVERTIME_THRESHOLD {
        round_to_cents((hours - OVERTIME_THRESHOLD) * rate * OVERTIME_MULTIPLIER)
    } else {
        0.0
    }
}

fn calculate_gross_pay(regular_pay: f64, overtime_pay: f64) -> f64 {
    round_to_cents(regular_pay + overtime_pay)
}

fn calculate_taxes(gross_pay: f64) -> f64 {
    // dollars x percent = cents, so rounding here rounds to the nearest cent
    (gross_pay * TAX_RATE_PERCENT).round() / 100.0
}

fn calculate_net_pay(gross_pay: f64, taxes: f64) -> f64 {
    round_to_cents(gross_pay - taxes)
}

// ---------- Output ----------
fn money(amount: f64) -> String {
    format!("${:.2}", amount)
}

fn print_summary(
    name: &str,
    hours: f64,
    rate: f64,
    gross_pay: f64,
    overtime_pay: f64,
    taxes: f64,
    net_pay: f64,
) {
    println!();
    println!("----------------------------------------");
    println!("Sunshine Payroll Services");
    println!("Weekly Payroll Summary");
    println!("Version 1.0");
    println!("----------------------------------------");
    println!("{:<14} : {}", "Employee", name);
    println!("{:<14} : {:>10.2}", "Hours Worked", hours);
    println!("{:<14} : {:>10}", "Hourly Rate", money(rate));
    println!("{:<14} : {:>10}", "Gross Pay", money(gross_pay));
    println!("{:<14} : {:>10}", "Overtime Pay", money(overtime_pay));
    println!("{:<14} : {:>10}", "Taxes Withheld", money(taxes));
    println!("{:<14} : {:>10}", "Net Pay", money(net_pay));
}

fn main() {
    // Employee name
    let name = read_input("Enter employee name:");
    if name.is_empty() {
        println!("Error: Employee name cannot be empty.");
        return;
    }

    // Hours worked (rounded to 2 decimals so the screen matches the math)
    let hours_text = read_input("Enter hours worked:");
    let hours_value: f64 = hours_text.parse().unwrap_or(-1.0);
    let hours = round_to_cents(hours_value);
    if !is_valid_hours(hours) {
        println!(
            "Error: Hours worked must be a number from 0 to {:.0}.",
            MAX_HOURS
        );
        return;
    }

    // Hourly rate
    let rate_text = read_input("Enter hourly pay rate:");
    let rate_value: f64 = rate_text.parse().unwrap_or(-1.0);
    let rate = round_to_cents(rate_value);
    if !is_valid_rate(rate) {
        println!(
            "Error: Hourly rate must be more than $0 and at most ${:.0}.",
            MAX_RATE
        );
        return;
    }

    // Calculations
    let regular_pay = calculate_regular_pay(hours, rate);
    let overtime_pay = calculate_overtime_pay(hours, rate);
    let gross_pay = calculate_gross_pay(regular_pay, overtime_pay);
    let taxes = calculate_taxes(gross_pay);
    let net_pay = calculate_net_pay(gross_pay, taxes);

    print_summary(&name, hours, rate, gross_pay, overtime_pay, taxes, net_pay);
}
