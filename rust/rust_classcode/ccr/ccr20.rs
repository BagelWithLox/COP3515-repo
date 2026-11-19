// Precision Document Editing Services
// CCR-020: Document Analysis Summary, Version 1.0
//
// Reads ONE line of text (a paragraph) and reports:
//   - total characters (letters, digits and spaces; punctuation excluded)
//   - total words
//   - the longest word(s)
//
// Uses only: variables/constants, String and &str, user input, loops,
// conditionals, functions and formatted output.

use std::io;

const LINE: &str = "----------------------------------------";

// Removes everything that is not a letter or digit from one token.
// Example: "don't," becomes "dont"
fn clean_word(token: &str) -> String {
    let mut cleaned = String::new();
    for c in token.chars() {
        if c.is_alphanumeric() {
            cleaned.push(c);
        }
    }
    cleaned
}

// Counts characters, ignoring punctuation: the letters and digits of
// every word, plus ONE space between each pair of words.
// Leading/trailing spaces, repeated spaces and stand-alone punctuation
// (like " - ") therefore never change the result.
fn count_characters(text: &str) -> usize {
    let mut count = 0;
    let mut words_seen = 0;

    for token in text.split_whitespace() {
        let length = clean_word(token).chars().count();
        if length > 0 {
            if words_seen > 0 {
                count += 1; // the space between words
            }
            count += length;
            words_seen += 1;
        }
    }
    count
}

// A word is a whitespace-separated token that contains at least one
// letter or digit. Tokens made only of punctuation (like "-" or "...")
// are not words.
fn count_words(text: &str) -> usize {
    let mut count = 0;
    for token in text.split_whitespace() {
        if clean_word(token).chars().count() > 0 {
            count += 1;
        }
    }
    count
}

// Length (in characters, punctuation removed) of the longest word.
fn longest_length(text: &str) -> usize {
    let mut longest = 0;
    for token in text.split_whitespace() {
        let length = clean_word(token).chars().count();
        if length > longest {
            longest = length;
        }
    }
    longest
}

// True if `word` is already in a ", "-separated list (ignoring case).
fn already_listed(list: &str, word: &str) -> bool {
    for item in list.split(", ") {
        if item.eq_ignore_ascii_case(word) {
            return true;
        }
    }
    false
}

// Builds "word1, word2, ..." of every word whose length equals `longest`,
// in order of first appearance, with the original capitalization.
// A word that repeats (ignoring case) is listed only once.
fn find_longest_words(text: &str, longest: usize) -> String {
    let mut result = String::new();
    for token in text.split_whitespace() {
        let word = clean_word(token);
        if word.chars().count() == longest && !already_listed(&result, &word) {
            if !result.is_empty() {
                result.push_str(", ");
            }
            result.push_str(&word);
        }
    }
    result
}

// Prompts until the employee enters usable text.
// Returns None only if input ends (or cannot be read) before any
// usable text was entered, so the program can exit cleanly instead
// of looping forever.
fn read_paragraph() -> Option<String> {
    loop {
        println!("Enter Paragraph:");

        let mut input = String::new();
        let bytes_read = io::stdin().read_line(&mut input).unwrap_or(0);

        if bytes_read == 0 {
            return None;
        }

        let text = input.trim();
        if count_words(text) == 0 {
            println!("Error: Please enter at least one word.");
            println!();
        } else {
            return Some(text.to_string());
        }
    }
}

fn print_report(text: &str) {
    let characters = count_characters(text);
    let words = count_words(text);
    let longest = longest_length(text);
    let longest_words = find_longest_words(text, longest);

    println!("{}", LINE);
    println!("Precision Document Editing Services");
    println!("Document Analysis Summary");
    println!("Version 1.0");
    println!("{}", LINE);
    println!("{:<12} : {}", "Characters", characters);
    println!("{:<12} : {}", "Words", words);
    println!("{:<12} : {}", "Longest Word", longest_words);
    println!("Analysis completed successfully.");
}

fn main() {
    let paragraph = read_paragraph();

    if paragraph.is_none() {
        println!("No text was entered. Exiting.");
        return;
    }

    print_report(&paragraph.unwrap());
}
