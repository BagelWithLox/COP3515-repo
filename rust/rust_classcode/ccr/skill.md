# Skill: Build a Rust CLI Program from a Client Change Request

## Purpose
Turn a business-language Client Change Request (CCR) into a working Rust
command-line program using only the language features taught so far
(through Lesson 21).

## Process
1. **Read the CCR** and underline the business needs (what must be entered,
   what must be shown, what is out of scope).
2. **Translate to software requirements**: inputs, processing, outputs.
3. **List questions for the customer** before coding.
4. **Choose data structures**: when the count is unknown, use a `Vec<String>`
   rather than a fixed-size array.
5. **Choose control flow**: `loop` for "until the user says stop";
   `while` with an index to walk a Vec; `match` for validating Y/N answers.
6. **Implement** in small steps: input loop, then report.
7. **Test** against every example scenario and the edge cases.
8. **Check the acceptance criteria** one by one.

## Rust features used
- `let` / `let mut`, `const`
- `String`, `Vec<String>`, `push`, `len`, indexing
- `io::stdin().read_line`, `trim`, `to_uppercase`
- `loop`, `while`, `break`
- `match` with multiple patterns (`"Y" | "YES"`)
- `if` / `else`, booleans, `!`
- `println!` with `{}` formatting
- Comments

## Features deliberately avoided
Functions, structs, `for` loops, iterators, closures, and anything beyond
Lesson 21.

## Design decisions
- Blank names are rejected and re-prompted.
- Y/N answers are case-insensitive; invalid answers re-prompt.
- Names are stored in entry order, so first = index 0, last = `len() - 1`.
- If input ends unexpectedly (EOF), the program stops cleanly.

## Questions asked of the customer
1. Should blank names be rejected? (Assumed yes.)
2. Should "y"/"n" be case-insensitive? Is "yes"/"no" acceptable? (Assumed yes.)
3. Can the same name be entered twice (two different people with one name)? (Assumed yes.)
4. What if the employee ends with zero customers? (Assumed a "No customers" message.)
5. Is there a maximum name length or any character restriction?
6. Should the prompt show "(Y/N)" to guide employees?
7. Should the version number remain "Version 1.0"?

## Testing checklist
- [ ] Scenario 1 (3 customers)
- [ ] Scenario 2 (1 customer; first = last)
- [ ] Many customers (10+)
- [ ] Blank name, then valid name
- [ ] Invalid Y/N answer, then valid
- [ ] Lowercase `y` / `n`
