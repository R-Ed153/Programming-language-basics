use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::io;

fn main() {
    println!("Add employees with their departments in the following format:");
    println!("Format: Add '#Name' to '#Department'");
    let mut employer_list: HashMap<String, Vec<String>> = HashMap::new();
    loop {
        println!("Press 'q' to exit");
        let mut user_input = String::new();
        let mut user_input_vec: Vec<String> = vec![];
        io::stdin()
            .read_line(&mut user_input)
            .expect("Enter a valid string!");
        user_input = match user_input.trim() {
            "q" => {
                break;
            }
            value => String::from(value),
        };
        user_input_vec = user_input
            .split_whitespace()
            .map(|word| word.to_string())
            .collect();
        println!("{:#?}", user_input_vec);
        match employer_list.entry((user_input_vec[3]).clone()) {
            Entry::Occupied(mut entry) => {
                entry.get_mut().push((user_input_vec[1]).clone());
            }
            Entry::Vacant(entry) => {
                entry.insert(vec![(user_input_vec[1]).clone()]);
            }
        };
    }
    println!("{:#?}", employer_list);
}
