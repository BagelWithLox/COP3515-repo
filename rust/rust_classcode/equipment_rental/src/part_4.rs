use std::fs;
use std::io;

const SEPARATOR: &str = "------------------------------------------------";
const TITLE: &str = "University Equipment Rental System";
const VERSION: &str = "Version 4.0";
const INVENTORY_FILE: &str = "equipment.txt";

// ---------------------------------------------------------------
// CCR-004: each piece of equipment is now one Equipment object.
// (Replaces the tuple (id, name, category, available) from CCR-003.)
// ---------------------------------------------------------------
struct Equipment {
    id: i32,
    name: String,
    category: String,
    available: bool,
}

impl Equipment {
    // Builds an Equipment object. The &str values are copied into Strings (heap).
    fn new(id: i32, name: &str, category: &str, available: bool) -> Equipment {
        Equipment {
            id,
            name: name.to_string(),
            category: category.to_string(),
            available,
        }
    }

    // One-line view used for the inventory list: 1001 Laptop Computer Available
    fn summary(&self) {
        println!(
            "{} {} {} {}",
            self.id,
            self.name,
            self.category,
            availability_text(self.available)
        );
    }

    // Full view of one item.
    fn display(&self) {
        println!("ID: {}", self.id);
        println!("Name: {}", self.name);
        println!("Category: {}", self.category);
        if self.available {
            println!("Available: Yes");
        } else {
            println!("Available: No");
        }
    }

    // Rents the item if it is available; otherwise reports it is already rented.
    fn rent(&mut self) {
        if self.available {
            self.available = false;
            println!("{} rented.", self.name);
        } else {
            println!("{} is already rented.", self.name);
        }
    }

    // Returns the item if it is rented; otherwise reports it is already available.
    fn return_item(&mut self) {
        if self.available {
            println!("{} is already available.", self.name);
        } else {
            self.available = true;
            println!("{} returned.", self.name);
        }
    }
}

// ---------------------------------------------------------------
// CCR-002: parsing one CSV line (only the id type changed to i32)
// Returns (is_valid, id, name, category, available).
// If is_valid is false, the other values are placeholders.
// ---------------------------------------------------------------
fn parse_record(line: &str) -> (bool, i32, String, String, bool) {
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

    let id = match id_text.trim().parse::<i32>() {
        Ok(number) => number,
        Err(_) => return (false, 0, String::new(), String::new(), false),
    };
    // IDs must be positive (this also rejects 0, as in CCR-003).
    if id <= 0 {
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
fn find_equipment(inventory: &Vec<Equipment>, id: i32) -> Option<usize> {
    let mut index = 0;
    while index < inventory.len() {
        if inventory[index].id == id {
            return Some(index);
        }
        index = index + 1;
    }
    None
}

// Reads every line of the file text, adds valid records to the inventory,
// and reports invalid or duplicate records without stopping.
fn load_inventory(contents: &str, inventory: &mut Vec<Equipment>) {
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
            None => inventory.push(Equipment::new(id, &name, &category, available)),
        }
    }
}

// Prints every item: one line each, or the full multi-line view if detailed is true.
fn display_inventory(inventory: &Vec<Equipment>, detailed: bool) {
    println!("Equipment Inventory");
    println!();

    if inventory.len() == 0 {
        println!("No equipment in inventory.");
        return;
    }

    for item in inventory {
        if detailed {
            item.display();
            println!();
        } else {
            item.summary();
        }
    }
}

// Looks up equipment by ID and prints its details or a not-found message.
fn search_equipment(inventory: &Vec<Equipment>, id: i32) {
    match find_equipment(inventory, id) {
        Some(index) => {
            println!("Equipment Found");
            inventory[index].display();
        }
        None => println!("Equipment Not Found"),
    }
}

// Rents the equipment if it exists (the method checks availability).
fn rent_equipment(inventory: &mut Vec<Equipment>, id: i32) {
    match find_equipment(inventory, id) {
        Some(index) => inventory[index].rent(),
        None => println!("Equipment Not Found"),
    }
}

// Returns the equipment if it exists (the method checks availability).
fn return_equipment(inventory: &mut Vec<Equipment>, id: i32) {
    match find_equipment(inventory, id) {
        Some(index) => inventory[index].return_item(),
        None => println!("Equipment Not Found"),
    }
}

// Reads commands from the keyboard until QUIT or end of input.
fn run_commands(inventory: &mut Vec<Equipment>) {
    println!("Commands: SEARCH <id>, RENT <id>, RETURN <id>, LIST, QUIT");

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
            "LIST" => display_inventory(inventory, true),
            "SEARCH" | "RENT" | "RETURN" => match argument.parse::<i32>() {
                Ok(id) => {
                    if command == "SEARCH" {
                        search_equipment(inventory, id);
                    } else if command == "RENT" {
                        rent_equipment(inventory, id);
                    } else {
                        return_equipment(inventory, id);
                    }
                }
                Err(_) => println!("Invalid equipment ID. Usage: {} <id>", command),
            },
            _ => {
                println!("Unknown command. Use SEARCH <id>, RENT <id>, RETURN <id>, LIST, or QUIT.")
            }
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

    let mut inventory: Vec<Equipment> = Vec::new();
    load_inventory(&contents, &mut inventory);

    display_inventory(&inventory, false);
    run_commands(&mut inventory);
}
