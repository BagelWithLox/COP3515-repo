use std::io;

// Harbor View Restaurant - Waiting List Manager (CCR-018)
// Uses only features through Lesson 21: variables, Vec, String, loop, while,
// match, if/else, booleans, user input, and basic formatted output.

const LINE: &str = "----------------------------------------";

fn main() {
    // The number of customers is unknown ahead of time, so a Vec is used.
    let mut waiting_list: Vec<String> = Vec::new();
    let mut input_ended = false;

    // Keep accepting customers until the employee answers N.
    loop {
        // Ask for a name; re-prompt if the employee presses Enter on a blank line.
        let mut name = String::new();
        loop {
            println!("Customer Name:");
            let mut line = String::new();
            let bytes = io::stdin()
                .read_line(&mut line)
                .expect("Failed to read input");
            if bytes == 0 {
                input_ended = true;
                break;
            }
            name = line.trim().to_string();
            if name.is_empty() {
                println!("A name is required. Please try again.");
            } else {
                break;
            }
        }

        if input_ended {
            break;
        }

        waiting_list.push(name);

        // Ask whether another customer needs to be added; re-prompt on invalid answers.
        // Defaults to false (stop), so "N" and unexpected end of input both stop the loop.
        let mut add_another = false;
        loop {
            println!("Add another customer? (Y/N)");
            let mut answer = String::new();
            let bytes = io::stdin()
                .read_line(&mut answer)
                .expect("Failed to read input");
            if bytes == 0 {
                break;
            }
            let answer = answer.trim().to_uppercase();
            match answer.as_str() {
                "Y" | "YES" => {
                    add_another = true;
                    break;
                }
                "N" | "NO" => break,
                _ => println!("Please enter Y or N."),
            }
        }

        if !add_another {
            break;
        }
    }

    // Summary report
    println!();
    println!("{}", LINE);
    println!("Harbor View Restaurant");
    println!("Waiting List Summary");
    println!("Version 1.0");
    println!("{}", LINE);

    if waiting_list.is_empty() {
        println!("No customers are waiting.");
        println!("{}", LINE);
    } else {
        println!("Customers Waiting");
        let mut index = 0;
        while index < waiting_list.len() {
            println!("{}. {}", index + 1, waiting_list[index]);
            index += 1;
        }
        println!("{}", LINE);
        println!("Total Customers : {}", waiting_list.len());
        println!("First Customer  : {}", waiting_list[0]);
        println!("Last Customer   : {}", waiting_list[waiting_list.len() - 1]);
    }

    println!();
    println!("Waiting list completed successfully.");
}
