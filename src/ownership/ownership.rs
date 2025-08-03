fn toplevel() {
    let name = String::from("Rustacean");
    borrow_and_print(&name);
    println!("{}", name);

    let mut other_name = String::from("Rustacean");
    add_suffix_mutable(&mut other_name);

    let name2 = String::from("Rustacean");
    let name2 = add_suffix(&name2);
}

fn print_and_consume(s: String) {
    println!("Consumed: {}", s)
}

fn borrow_and_print(s: &String) {
    println!("Borrowed: {}", s)
}

// Works but a little bit awkward - should stick with immutability in this case
// Save this for deeply nested data structures / when tight performance is absolutely necessary
fn add_suffix_mutable(name: &mut String) {
    name.push_str(" the crab")
}

fn add_suffix(name: &str) -> String {
    format!("{} the crab", name)
}