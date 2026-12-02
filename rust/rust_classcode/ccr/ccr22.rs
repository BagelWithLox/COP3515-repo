use std::io;
use std::io::Write;
use std::process;

const DIVIDER: &str = "----------------------------------------"; // 40 hyphens
const MIN_GRADE: u32 = 0;
const MAX_GRADE: u32 = 100;
const MAX_ID_DIGITS: usize = 10;

// The ONE record for the student. main() owns it; every other function
// only borrows it, so there is never a second copy to get out of sync.
struct Student {
    id: String, // text, so leading zeros such as 00042 are preserved
    name: String,
    grade: u32,
}

// Print a prompt and read one trimmed line. Exits cleanly if input ends
// (Ctrl-D / end of piped input) so a re-prompt loop can never spin forever.
fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut line = String::new();
    let result = io::stdin().read_line(&mut line);
    if result.is_err() {
        // Input that is not valid text (e.g. stray binary bytes): report it
        // and return an empty line so the caller re-prompts instead of crashing.
        println!();
        println!("Error: that input could not be read as text.");
        return String::new();
    }
    let bytes = result.unwrap();
    if bytes == 0 {
        println!();
        println!("Input ended before all information was entered. Exiting.");
        process::exit(1);
    }
    line.trim().to_string()
}

fn read_name(prompt: &str) -> String {
    loop {
        let text = read_line(prompt);
        if text.len() > 0 {
            return text;
        }
        println!("Error: the name cannot be empty. Please try again.");
    }
}

fn read_id(prompt: &str) -> String {
    loop {
        let text = read_line(prompt);
        let mut all_digits = text.len() > 0 && text.len() <= MAX_ID_DIGITS;
        for c in text.chars() {
            if !c.is_ascii_digit() {
                all_digits = false;
            }
        }
        if all_digits {
            return text;
        }
        println!(
            "Error: the student ID must be 1 to {} digits (numbers only). Please try again.",
            MAX_ID_DIGITS
        );
    }
}

fn read_grade(prompt: &str) -> u32 {
    loop {
        let text = read_line(prompt);
        let parsed = text.parse::<u32>();
        if parsed.is_ok() {
            let value = parsed.unwrap();
            if value >= MIN_GRADE && value <= MAX_GRADE {
                return value;
            }
        }
        println!(
            "Error: the grade must be a whole number from {} to {}. Please try again.",
            MIN_GRADE, MAX_GRADE
        );
    }
}

// Changes the grade IN PLACE on the original record (mutable borrow).
fn update_grade(student: &mut Student, new_grade: u32) {
    student.grade = new_grade;
}

// Reads the original record (shared borrow). Cannot modify it.
fn print_report(student: &Student) {
    println!("{}", DIVIDER);
    println!("Hillsborough County School District");
    println!("Student Grade Report");
    println!("Version 1.0");
    println!("{}", DIVIDER);
    println!("Student ID : {}", student.id);
    println!("Student Name : {}", student.name);
    println!("Current Grade : {}", student.grade);
}

fn main() {
    let name = read_name("Student Name: ");
    let id = read_id("Student ID: ");
    let grade = read_grade("Current Grade: ");

    // The only Student in the program. `name` is moved in, not copied.
    let mut student = Student { id, name, grade };

    let new_grade = read_grade("Updated Grade: ");
    update_grade(&mut student, new_grade);

    println!();
    print_report(&student);
    println!("Grade updated successfully.");
}
