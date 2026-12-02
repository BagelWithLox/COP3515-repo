use std::fs;

const SEPARATOR: &str = "------------------------------------------------";
const TITLE: &str = "University Equipment Rental System";
const VERSION: &str = "Version 2.0";
const INVENTORY_FILE: &str = "equipment.txt";

// Parses one CSV line: id,name,category,available
// Returns a tuple: (is_valid, id, name, category, available)
// If is_valid is false, the other values are placeholders and must be ignored.
fn parse_record(line: &str) -> (bool, u32, String, String, bool) {
    // Split into exactly four fields. A missing comma means too few fields.
    let (id_text, rest) = match line.split_once(',') {
        Some(pair) => pair,
        None => return (false, 0, String::new(), String::new(), false),
    };
    let (name_text, rest) = match rest.split_once(',') {
        Some(pair) => pair,
        None => return (false, 0, String::new(), String::new(), false),
    };
    let (category_text, available_text) = match rest.split_once(',') {
        Some(pair) => pair,
        None => return (false, 0, String::new(), String::new(), false),
    };

    // Another comma in the last field means too many fields.
    if available_text.contains(',') {
        return (false, 0, String::new(), String::new(), false);
    }

    // ID must be a positive whole number (negative, decimal, or text fails).
    let id = match id_text.trim().parse::<u32>() {
        Ok(number) => number,
        Err(_) => return (false, 0, String::new(), String::new(), false),
    };
    if id == 0 {
        return (false, 0, String::new(), String::new(), false);
    }

    // Name and category must not be empty (spaces inside them are allowed).
    let name = name_text.trim();
    let category = category_text.trim();
    if name.is_empty() || category.is_empty() {
        return (false, 0, String::new(), String::new(), false);
    }

    // Availability must be true or false (any capitalization).
    let available = match available_text.trim().to_lowercase().as_str() {
        "true" => true,
        "false" => false,
        _ => return (false, 0, String::new(), String::new(), false),
    };

    (true, id, name.to_string(), category.to_string(), available)
}

fn main() {
    // Open the file first so a missing file shows only the error message.
    let contents = match fs::read_to_string(INVENTORY_FILE) {
        Ok(text) => text,
        Err(_) => {
            println!("ERROR");
            println!("Unable to open {}", INVENTORY_FILE);
            println!("Please verify that the file exists.");
            return;
        }
    };

    println!("{}", SEPARATOR);
    println!("{}", TITLE);
    println!("{}", VERSION);
    println!("{}", SEPARATOR);
    println!();
    println!("Equipment Inventory");
    println!();

    let mut records_seen = 0;

    for raw_line in contents.lines() {
        // Remove a possible byte-order mark (added by some editors) and
        // surrounding spaces. lines() already handles both \n and \r\n.
        let line = raw_line.trim_start_matches('\u{feff}').trim();

        // Blank lines are ignored.
        if line.is_empty() {
            continue;
        }
        records_seen = records_seen + 1;

        let (valid, id, name, category, available) = parse_record(line);

        if valid {
            assert!(id > 0);
            assert!(!name.is_empty());
            assert!(!category.is_empty());

            println!("ID: {}", id);
            println!("Name: {}", name);
            println!("Category: {}", category);
            if available {
                println!("Available: Yes");
            } else {
                println!("Available: No");
            }
            println!();
        } else {
            println!("ERROR: Invalid equipment record");
            println!();
        }
    }

    if records_seen == 0 {
        println!("No equipment records found in {}.", INVENTORY_FILE);
    }
}
