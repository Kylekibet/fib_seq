use std::io;

fn main() {
    println!("Enter the number of Fibonacci numbers to generate:");

    let number_of_terms: u32 = loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse() {
            Ok(num) => break num,
            Err(_) => {
                println!("Please enter a valid number.");
                continue;
            }
        }
    };

    if number_of_terms == 0 {
        return;
    }

    let mut previous_num: u128 = 0;
    let mut current_num: u128 = 1;

    print!("{previous_num}");

    for _ in 1..number_of_terms {
        print!(", {current_num}");
        let next_num = previous_num + current_num;
        previous_num = current_num;
        current_num = next_num;
    }
    println!();
}