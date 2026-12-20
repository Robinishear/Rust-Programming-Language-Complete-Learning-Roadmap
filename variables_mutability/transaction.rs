fn main() {
    // Store the transaction ID, amount, and settlement status in one tuple.
    // The tuple is mutable because the settlement field will be updated later.
    let mut transaction_log: (u32, f64, bool) = (1001, 250.50, false);

    // Print the tuple before any changes are applied.
    println!("Initial: {:?}", transaction_log);

    // Tuple fields are zero-indexed, so index 2 contains is_settled.
    // Change this field from false to true to mark the transaction as settled.
    transaction_log.2 = true;

    // Print the tuple after changing the settlement status.
    println!("After settle: {:?}", transaction_log);

    // Create an updated tuple using the existing ID and settlement status.
    // Shadow transaction_log and increase the amount from 250.50 to 300.02.
    let transaction_log = (
        transaction_log.0,
        transaction_log.1 + 49.52,
        transaction_log.2,
    );

    // Destructure the tuple into separate variables for easier, named access.
    let (tx_id, amount, is_settled) = transaction_log;

    // Display the final transaction values using the destructured variables.
    println!("ID: {}, Amount: {}, Settled: {}", tx_id, amount, is_settled);
}
