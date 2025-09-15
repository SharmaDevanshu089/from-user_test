# Example: Using from-user

This is a minimal showcase project demonstrating how to use the [from-user]() library for simplified input handling in Rust.
🚀 Features Demonstrated
Reading a raw string input (single_line)
Reading and validating a numeric input (number)
Automatic retry on invalid inputs
📦 Dependencies
Add the crate to your Cargo.toml:
[dependencies]
from-user = "0.2.3"

▶️ Example Code
use from_user::{single_line, number};

fn main() {
println!("Enter your name:");
let name = single_line();
println!("Hello, {}", name.trim());

    println!("Enter your age:");
    let age = number();
    println!("You are {} years old.", age);
    }

🏃 Running the Example
cargo run

📌 Notes
Invalid input automatically re-prompts the user.
Example is for showcase only; the library is designed to be reused in other projects.
Made with ❤️ in Rust 🦀
convert this to readme.md file with all markdown and improvise

Here’s a polished **README.md** version of your example with improved formatting, structure, and readability:

***

# Example: Using `from-user`

This is a minimal showcase project demonstrating how to use the [`from-user`](https://crates.io/crates/from-user) library for simplified input handling in Rust.

***

## 🚀 Features Demonstrated

- Reading a raw string input (`single_line`)
- Reading and validating a numeric input (`number`)
- Automatic retry on invalid inputs
- Minimal boilerplate for user interactions

***

## 📦 Dependencies

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
from-user = "0.2.3"
```


***

## ▶️ Example Code

```rust
use from_user::{single_line, number};

fn main() {
    println!("Enter your name:");
    let name = single_line();
    println!("Hello, {}", name.trim());

    println!("Enter your age:");
    let age = number();
    println!("You are {} years old.", age);
}
```


***

## 🏃 Running the Example

To run the project:

```bash
cargo run
```

When executed, the program will:

1. Ask for your **name** and greet you.
2. Ask for your **age**, ensuring valid numeric input.
3. Automatically re-prompt if invalid input is provided.

***

## 📌 Notes

- Invalid input automatically **re-prompts** until the user enters a valid value.
- This example is for demonstration only; the library is designed to be **reused across projects**.
- Great for **beginner-friendly CLI apps** or scripts where quick and safe input handling is required.

***

Made with ❤️ in **Rust** 🦀

***