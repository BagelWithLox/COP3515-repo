use std::io::{self, Write};
use std::process;

const HOSPITAL_NAME: &str = "Memorial Community Hospital";
const VERSION: &str = "1.0";
const MAX_PATIENTS: usize = 10;
const MIN_TEMP: f64 = 95.0;
const MAX_TEMP: f64 = 110.0;
const DIVIDER: &str = "----------------------------------------";

struct Patient {
    id: usize, // the patient's number: patient 1 has ID 1, patient 2 has ID 2, and so on
    name: String,
    temperature: f64,
    blood_pressure: String,
}

// ---------- Input helpers ----------

/// Shows a prompt and returns the trimmed line the user typed.
/// Exits cleanly if input has ended (so re-prompt loops can never spin forever).
fn prompt(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => {
            println!("\nInput ended. Exiting program.");
            process::exit(0);
        }
        Ok(_) => {}
        Err(_) => {
            // For example, input that is not valid text. Exit politely instead of crashing.
            println!("\nCould not read the input. Exiting program.");
            process::exit(1);
        }
    }

    input.trim().to_string()
}

/// Reads a whole number between min and max (inclusive), re-prompting until valid.
fn read_whole_number(message: &str, min: usize, max: usize) -> usize {
    loop {
        let text = prompt(message);
        match text.parse::<usize>() {
            Ok(value) => {
                if value >= min && value <= max {
                    return value;
                }
                println!("  Please enter a number from {} to {}.", min, max);
            }
            Err(_) => println!("  That is not a valid whole number. Please try again."),
        }
    }
}

/// True only if the text is non-empty and made up of the digits 0-9.
/// (Rust's own number parsing would also accept a leading "+", which we do not want.)
fn is_all_digits(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    true
}

fn read_patient_name() -> String {
    loop {
        let text = prompt("  Name: ");
        if !text.is_empty() {
            return text;
        }
        println!("  Name cannot be blank. Please try again.");
    }
}

fn read_temperature() -> f64 {
    loop {
        let text = prompt("  Temperature (°F): ");
        match text.parse::<f64>() {
            Ok(value) => {
                if value >= MIN_TEMP && value <= MAX_TEMP {
                    return value;
                }
                println!(
                    "  Temperature must be between {:.1} and {:.1} °F.",
                    MIN_TEMP, MAX_TEMP
                );
            }
            Err(_) => println!("  That is not a valid temperature. Please try again."),
        }
    }
}

/// Blood pressure must be two whole numbers separated by "/", e.g. 118/76.
fn is_valid_blood_pressure(text: &str) -> bool {
    let parts: Vec<&str> = text.split('/').collect();
    if parts.len() != 2 {
        return false;
    }

    let systolic_text = parts[0].trim();
    let diastolic_text = parts[1].trim();

    if !is_all_digits(systolic_text) || !is_all_digits(diastolic_text) {
        return false;
    }

    let systolic = systolic_text.parse::<u32>();
    let diastolic = diastolic_text.parse::<u32>();

    match (systolic, diastolic) {
        (Ok(high), Ok(low)) => high > 0 && low > 0,
        _ => false,
    }
}

fn read_blood_pressure() -> String {
    loop {
        let text = prompt("  Blood Pressure (e.g. 118/76): ");
        if is_valid_blood_pressure(&text) {
            return text.replace(" ", "");
        }
        println!("  Blood pressure must be two numbers separated by a slash, like 118/76.");
    }
}

fn read_patient(number: usize) -> Patient {
    println!("Patient {} (ID {})", number, number);
    let name = read_patient_name();
    let temperature = read_temperature();
    let blood_pressure = read_blood_pressure();

    Patient {
        id: number,
        name,
        temperature,
        blood_pressure,
    }
}

/// Asks for a start and end position (1-based, inclusive) until the range is valid.
fn read_range(total: usize) -> (usize, usize) {
    loop {
        let start = read_whole_number("Display patients starting at number: ", 1, total);
        let end = read_whole_number("Through patient number: ", 1, total);

        if start <= end {
            return (start, end);
        }
        println!("  The starting number cannot be larger than the ending number. Try again.");
    }
}

/// Asks "yes or no" until the user gives a valid answer.
fn ask_yes_no(message: &str) -> bool {
    loop {
        let answer = prompt(message).to_lowercase();
        if answer == "y" || answer == "yes" {
            return true;
        }
        if answer == "n" || answer == "no" {
            return false;
        }
        println!("  Please answer y or n.");
    }
}

// ---------- Calculation and output ----------

fn average_temperature(patients: &[Patient]) -> f64 {
    let mut sum = 0.0;
    for patient in patients {
        sum += patient.temperature;
    }
    sum / patients.len() as f64
}

/// Shows a temperature exactly as entered: 99.1 -> "99.1", 98.0 -> "98.0", 98.65 -> "98.65".
fn format_temperature(value: f64) -> String {
    let text = value.to_string();
    if text.contains('.') {
        text
    } else {
        format!("{}.0", text)
    }
}

fn display_report(selected: &[Patient], total: usize) {
    println!();
    println!("{}", DIVIDER);
    println!("{}", HOSPITAL_NAME);
    println!("Patient Summary Report");
    println!("Version {}", VERSION);
    println!("{}", DIVIDER);

    for patient in selected {
        println!("Patient ID : {}", patient.id);
        println!("Name : {}", patient.name);
        println!(
            "Temperature : {}°F",
            format_temperature(patient.temperature)
        );
        println!("Blood Pressure : {}", patient.blood_pressure);
        println!("{}", DIVIDER);
    }

    println!("Displaying {} of {} patients.", selected.len(), total);
    println!(
        "Average Temperature : {:.2}°F",
        average_temperature(selected)
    );
    println!();
    println!("Report completed successfully.");
    println!();
}

// ---------- Main ----------

fn main() {
    println!("{}", HOSPITAL_NAME);
    println!("Daily Patient Entry (Version {})", VERSION);
    println!();

    let count_message = format!("Number of Patients (1-{}): ", MAX_PATIENTS);
    let count = read_whole_number(&count_message, 1, MAX_PATIENTS);

    let mut patients: Vec<Patient> = Vec::new();
    for number in 1..=count {
        println!();
        patients.push(read_patient(number));
    }

    println!();
    println!("All patient information entered.");

    loop {
        println!();
        let (start, end) = read_range(patients.len());

        // Slice of only the patients the user wants to see (1-based -> 0-based).
        let selected = &patients[start - 1..end];
        display_report(selected, patients.len());

        if !ask_yes_no("View another section of today's patients? (y/n): ") {
            break;
        }
    }

    println!("Goodbye.");
}
