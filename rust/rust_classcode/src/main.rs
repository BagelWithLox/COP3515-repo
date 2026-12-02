fn main() {
    let mut greeting = String::from("good ");
    println!("greening = {0}", greeting);
    greeting.push('m');
    println!("greening = {0}", greeting);
    greeting.push_str("orning");
    println!("greening = {0}", greeting);
}
