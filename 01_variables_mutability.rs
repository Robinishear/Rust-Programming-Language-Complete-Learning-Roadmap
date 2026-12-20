const MAX_USERS: u32 = 100;

fn main() {
    let name = "Robin";

    let mut age = 20;
    println!("Initial age: {age}");
    age = 21;

    let x = 5;
    let x = x * 2;

    let outer = "Bangladesh";
    {
        let inner = "Dhobaura";
        println!("{} - {}", outer, inner);
    }

    println!("Name:{}, Age:{}, x:{}, Max:{}", name, age, x, MAX_USERS);
}