use std::fs;
use std::io;

const SEPARATOR: &str = "------------------------------------------------";
const TITLE: &str = "University Equipment Rental System";
const VERSION: &str = "Version 3.0";
const INVENTORY_FILE: &str = "equipment.txt";

// The inventory is a Vec of tuples: (id, name, category, available)
//   .0 = id (u32)   .1 = name (String)   .2 = category (String)   .3 = available (bool)

// ---------------------------------------------------------------
// CCR-002: parsing one CSV line (unchanged)
// Returns (is_valid, id, name, category, available).
// If is_valid is false, the other values are placeholders.
// ---------------------------------------------------------------
fn parse_record(line: &str) -> (bool, u32, String, String, bool) {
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

    // A fourth comma means too many fields.
    if available_text.contains(',') {
        return (false, 0, String::new(), String::new(), false);
    }

    let id = match id_text.trim().parse::<u32>() {
        Ok(number) => number,
        Err(_) => return (false, 0, String::new(), String::new(), false),
    };
    if id == 0 {
        return (false, 0, String::new(), String::new(), false);
    }

    let name = name_text.trim();
    let category = category_text.trim();
    if name.is_empty() || category.is_empty() {
        return (false, 0, String::new(), String::new(), false);
    }

    let available = match available_text.trim().to_lowercase().as_str() {
        "true" => true,
        "false" => false,
        _ => return (false, 0, String::new(), String::new(), false),
    };

    (true, id, name.to_string(), category.to_string(), available)
}

// Converts availability to the text shown to the user.
fn availability_text(available: bool) -> String {
    if available {
        "Available".to_string()
    } else {
        "Not Available".to_string()
    }
}

// Returns the position of the equipment with this ID, or None if not found.
fn find_equipment(inventory: &Vec<(u32, String, String, bool)>, id: u32) -> Option<usize> {
    let mut index = 0;
    while index < inventory.len() {
        if inventory[index].0 == id {
            return Some(index);
        }
        index = index + 1;
    }
    None
}

// Reads every line of the file text, adds valid records to the inventory,
// and reports invalid or duplicate records without stopping.
fn load_inventory(contents: &str, inventory: &mut Vec<(u32, String, String, bool)>) {
    for raw_line in contents.lines() {
        // Remove a possible byte-order mark and surrounding spaces.
        let line = raw_line.trim_start_matches('\u{feff}').trim();

        if line.is_empty() {
            continue;
        }

        let (valid, id, name, category, available) = parse_record(line);

        if !valid {
            println!("ERROR: Invalid equipment record");
            continue;
        }

        // Equipment IDs must be unique.
        match find_equipment(inventory, id) {
            Some(_) => println!("ERROR: Duplicate equipment ID {}", id),
            None => inventory.push((id, name, category, available)),
        }
    }
}

// Prints every item in the inventory, one per line.
fn display_inventory(inventory: &Vec<(u32, String, String, bool)>) {
    println!("Equipment Inventory");
    println!();

    if inventory.len() == 0 {
        println!("No equipment in inventory.");
        return;
    }

    for item in inventory {
        println!(
            "{} {} {} {}",
            item.0,
            item.1,
            item.2,
            availability_text(item.3)
        );
    }
}

// Looks up equipment by ID and prints its details or a not-found message.
fn search_equipment(inventory: &Vec<(u32, String, String, bool)>, id: u32) {
    match find_equipment(inventory, id) {
        Some(index) => {
            println!("Equipment Found");
            println!("ID: {}", inventory[index].0);
            println!("Name: {}", inventory[index].1);
            println!("Category: {}", inventory[index].2);
            println!("Status: {}", availability_text(inventory[index].3));
        }
        None => println!("Equipment Not Found"),
    }
}

// Rents the equipment if it exists and is available.
fn rent_equipment(inventory: &mut Vec<(u32, String, String, bool)>, id: u32) {
    match find_equipment(inventory, id) {
        Some(index) => {
            assert!(index < inventory.len());
            if inventory[index].3 {
                inventory[index].3 = false;
                println!("Rental Successful");
                println!("{} has been rented.", inventory[index].1);
            } else {
                println!("Equipment Not Available");
                println!("{} is currently rented.", inventory[index].1);
            }
        }
        None => println!("Equipment Not Found"),
    }
}

// Reads commands from the keyboard until QUIT or end of input.
fn run_commands(inventory: &mut Vec<(u32, String, String, bool)>) {
    println!("Commands: SEARCH <id>, RENT <id>, LIST, QUIT");

    loop {
        println!();
        println!("Enter command:");

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => break, // end of input
            Ok(_) => {}
            Err(_) => {
                println!("ERROR");
                println!("Unable to read input.");
                break;
            }
        }

        let text = input.trim();
        if text.is_empty() {
            continue;
        }

        let (command_text, argument) = match text.split_once(' ') {
            Some((first, rest)) => (first, rest.trim()),
            None => (text, ""),
        };
        let command = command_text.to_uppercase();

        match command.as_str() {
            "QUIT" | "EXIT" => break,
            "LIST" => display_inventory(inventory),
            "SEARCH" | "RENT" => match argument.parse::<u32>() {
                Ok(id) => {
                    if command == "SEARCH" {
                        search_equipment(inventory, id);
                    } else {
                        rent_equipment(inventory, id);
                    }
                }
                Err(_) => println!("Invalid equipment ID. Usage: {} <id>", command),
            },
            _ => println!("Unknown command. Use SEARCH <id>, RENT <id>, LIST, or QUIT."),
        }
    }

    println!();
    println!("Goodbye.");
}

fn main() {
    // CCR-002: open the file first so a missing file shows only the error.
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

    let mut inventory: Vec<(u32, String, String, bool)> = Vec::new();
    load_inventory(&contents, &mut inventory);

    display_inventory(&inventory);
    run_commands(&mut inventory);
}
