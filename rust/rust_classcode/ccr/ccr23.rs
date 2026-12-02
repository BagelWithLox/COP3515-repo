// CCR-023 - Premier Vehicle Rentals - Rental Summary (Version 1.0)
//
// Processes ONE vehicle rental per run:
//   1. Reads customer, vehicle, and rental information from the employee.
//   2. Calculates the estimated rental cost.
//   3. Prints a formatted rental summary.
//
// Only language features through Lesson 27 are used: constants, structs,
// nested structs, functions, ownership, references, borrowing, derived
// Debug, user input, and formatted output (plus basic loop/if/match).

use std::io::{self, Write};

// ---------- Constants ----------

const COMPANY_NAME: &str = "Premier Vehicle Rentals";
const VERSION: &str = "Version 1.0";
const LINE: &str = "----------------------------------------";

// Business limits (assumptions to be confirmed with the customer).
const VIN_LENGTH: usize = 17;
const MAX_DAILY_RATE: f64 = 10000.00;
const MAX_RENTAL_DAYS: u32 = 365;

// ---------- Data records ----------

// Customer information is kept together in one record.
#[derive(Debug)]
struct Customer {
    id: String,
    name: String,
    license_number: String,
}

// Vehicle information is kept together in one record.
#[derive(Debug)]
struct Vehicle {
    vin: String,
    make: String,
    model: String,
    daily_rate: f64,
}

// Rental information is kept together in one record.
#[derive(Debug)]
struct Rental {
    agreement_number: String,
    days: u32,
}

// Nested structure: one complete rental is made of the three records above.
#[derive(Debug)]
struct RentalRecord {
    customer: Customer,
    vehicle: Vehicle,
    rental: Rental,
}

// ---------- Input helpers ----------

// Reads one line from the keyboard and removes surrounding whitespace.
// If the input ends unexpectedly (no more data), the program stops instead
// of asking forever.
fn read_line_trimmed() -> String {
    let mut text = String::new();
    let bytes_read = io::stdin()
        .read_line(&mut text)
        .expect("Failed to read input");

    if bytes_read == 0 {
        println!();
        println!("Input ended unexpectedly. Rental was not processed.");
        std::process::exit(1);
    }

    text.trim().to_string()
}

// Shows a label (without a newline) and reads the employee's answer.
fn prompt(label: &str) -> String {
    print!("{}: ", label);
    io::stdout().flush().expect("Failed to flush output");
    read_line_trimmed()
}

// Keeps asking until the employee types something other than blank.
fn read_required_text(label: &str) -> String {
    loop {
        let value = prompt(label);

        if value.is_empty() {
            println!("Error: {} cannot be empty. Please try again.", label);
        } else {
            return value;
        }
    }
}

// A VIN must be exactly 17 letters/digits.
fn is_valid_vin(vin: &str) -> bool {
    if vin.len() != VIN_LENGTH {
        return false;
    }

    for ch in vin.chars() {
        if !ch.is_ascii_alphanumeric() {
            return false;
        }
    }

    true
}

fn read_vin() -> String {
    loop {
        let vin = prompt("VIN");

        if is_valid_vin(&vin) {
            return vin;
        }

        println!(
            "Error: VIN must be exactly {} letters and digits (no spaces or symbols).",
            VIN_LENGTH
        );
    }
}

// A daily rate must be a real number (not NaN or infinity), greater than 0,
// no more than MAX_DAILY_RATE, and have at most 2 decimal places.
fn is_valid_rate(rate: f64) -> bool {
    if !rate.is_finite() {
        return false;
    }

    if rate <= 0.0 || rate > MAX_DAILY_RATE {
        return false;
    }

    let cents = rate * 100.0;
    (cents - cents.round()).abs() < 0.000001
}

fn read_daily_rate() -> f64 {
    loop {
        let text = prompt("Daily Rate");

        match text.parse::<f64>() {
            Ok(rate) => {
                if is_valid_rate(rate) {
                    return rate;
                }
                println!(
                    "Error: Daily rate must be greater than 0 and no more than ${:.2}, with at most 2 decimal places.",
                    MAX_DAILY_RATE
                );
            }
            Err(_) => println!("Error: Daily rate must be a number such as 55.00."),
        }
    }
}

// Rental days must be a whole number from 1 to MAX_RENTAL_DAYS.
// Parsing as u32 already rejects negatives, decimals, and text.
fn read_rental_days() -> u32 {
    loop {
        let text = prompt("Rental Days");

        match text.parse::<u32>() {
            Ok(days) => {
                if days >= 1 && days <= MAX_RENTAL_DAYS {
                    return days;
                }
                println!(
                    "Error: Rental days must be a whole number from 1 to {}.",
                    MAX_RENTAL_DAYS
                );
            }
            Err(_) => println!(
                "Error: Rental days must be a whole number from 1 to {}.",
                MAX_RENTAL_DAYS
            ),
        }
    }
}

// ---------- Record builders ----------

fn read_customer() -> Customer {
    let id = read_required_text("Customer ID");
    let name = read_required_text("Customer Name");
    let license_number = read_required_text("Driver's License");

    Customer {
        id,
        name,
        license_number,
    }
}

fn read_vehicle() -> Vehicle {
    let vin = read_vin();
    let make = read_required_text("Make");
    let model = read_required_text("Model");
    let daily_rate = read_daily_rate();

    Vehicle {
        vin,
        make,
        model,
        daily_rate,
    }
}

fn read_rental() -> Rental {
    let agreement_number = read_required_text("Rental Agreement");
    let days = read_rental_days();

    Rental {
        agreement_number,
        days,
    }
}

// ---------- Calculation ----------

// Estimated cost = daily rate x number of rental days.
// Borrows the records; it does not take ownership of them.
fn calculate_estimated_cost(vehicle: &Vehicle, rental: &Rental) -> f64 {
    vehicle.daily_rate * rental.days as f64
}

// ---------- Output ----------

fn print_rental_summary(record: &RentalRecord, estimated_cost: f64) {
    println!("{}", LINE);
    println!("{}", COMPANY_NAME);
    println!("Rental Summary");
    println!("{}", VERSION);
    println!("{}", LINE);

    println!("Customer Information");
    println!("Customer ID : {}", record.customer.id);
    println!("Customer Name : {}", record.customer.name);
    println!("Driver License : {}", record.customer.license_number);
    println!("{}", LINE);

    println!("Vehicle Information");
    println!("VIN : {}", record.vehicle.vin);
    println!("Make : {}", record.vehicle.make);
    println!("Model : {}", record.vehicle.model);
    println!("Daily Rate : ${:.2}", record.vehicle.daily_rate);
    println!("{}", LINE);

    println!("Rental Information");
    println!("Agreement Number : {}", record.rental.agreement_number);
    println!("Rental Days : {}", record.rental.days);
    println!("Estimated Cost : ${:.2}", estimated_cost);
    println!("{}", LINE);

    println!("Rental processed successfully.");
}

// ---------- Program entry ----------

fn main() {
    println!("{} - Enter Rental Information", COMPANY_NAME);
    println!();

    // Each function returns an owned record; ownership moves into `record`.
    let customer = read_customer();
    let vehicle = read_vehicle();
    let rental = read_rental();

    let record = RentalRecord {
        customer,
        vehicle,
        rental,
    };

    let estimated_cost = calculate_estimated_cost(&record.vehicle, &record.rental);

    println!();
    print_rental_summary(&record, estimated_cost);
}
