// Define a module-level constant that cannot be changed while the program runs.
const MAX_USERS: u32 = 100;

fn main() {
    // Store an immutable string value. It cannot be reassigned later.
    let name = "Robin";

    // Declare age as mutable so its value can be changed in this scope.
    let mut age = 20;

    // Display the initial age using Rust's captured-variable formatting.
    println!("Initial age: {age}");

    // Update the mutable age variable.
    age = 21;

    // Create an immutable variable with the initial value 5.
    let x = 5;

    // Shadow x by creating a new variable that multiplies the previous value.
    let x = x * 2;

    // Declare a variable in the outer scope.
    let outer = "Bangladesh";

    // This block creates an inner scope.
    {
        // Declare inner only inside this block.
        let inner = "Dhaka";

        // The block can read variables from the outer scope.
        println!("{} - {}", outer, inner);
    }

    // Display all final values, including the module-level constant.
    println!("Name: {}, Age: {}, x: {}, Max: {}", name, age, x, MAX_USERS);
}
