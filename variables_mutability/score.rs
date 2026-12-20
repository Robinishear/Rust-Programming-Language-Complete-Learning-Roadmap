fn main() {
    // Create the first immutable score variable with a value of 10.
    let score = 10;

    // Shadow score with a new mutable variable using the previous value.
    let mut score = score;

    // Print the starting score.
    println!("Start score: {}", score);

    // Update the mutable variable from 10 to 50.
    score = 50;

    // Print the updated mutable score.
    println!("Updated score: {}", score);

    // Shadow score again and calculate a new final value from the previous one.
    let score = score + 10;

    // Print the final score.
    println!("Final score: {}", score);
}
