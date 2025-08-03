pub fn variables() {
    let mut x = 5;
    println!("The value of x is {x}");
    x = 6;
    println!("The value of x is {x}");

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

}

pub fn block_scoped_variables() {
    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}

pub fn mutable_vs_shadowing() {
    // Shadowing allows us to switch the type of the var
    let spaces = "      "; // &str
    let spaces = spaces.len(); // usize

    // Mutability
    // let mut spaces = "     ";
    // spaces = spaces.len(); // expect &str but found usize
}