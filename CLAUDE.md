# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a simple Rust project implementing a number guessing game. Players are prompted to guess a randomly generated number between 1-100, with feedback on whether their guess is too high, too low, or correct.

## Build and Development Commands

- **Build the project**: `cargo build`
- **Build in release mode**: `cargo build --release`
- **Run the application**: `cargo run`
- **Run with optimizations**: `cargo run --release`
- **Format code**: `cargo fmt`
- **Check code for errors without building**: `cargo check`

## Project Structure

- `src/main.rs`: Single file containing the entire game implementation
- `Cargo.toml`: Package manifest and dependency declarations
- `Cargo.lock`: Locked dependency versions for reproducible builds

## Dependencies

- **rand** (0.8.5): Used for generating random numbers via `rand::thread_rng().gen_range()`

## Architecture Notes

The project is intentionally simple with all logic in `main.rs`:

1. **Game Loop**: The program runs in an infinite loop until the player guesses correctly
2. **Random Number Generation**: Uses `rand::thread_rng()` to generate a secret number between 1-100
3. **Input Handling**: Reads user input via `std::io::stdin()` and parses it as a u32
4. **Comparison Logic**: Uses Rust's `match` statement with the `Ordering` enum for comparison results
5. **Debugging Output**: The code currently prints the secret number at startup (line 13) - this is for development purposes

## Notes for Future Development

- The secret number is currently printed for debugging; remove or gate this behind a debug flag when publishing
- The project uses Rust 2024 edition as specified in Cargo.toml (note: this may be non-standard; verify actual Rust version expectations)
- Error handling uses `.expect()` which will panic on invalid input; consider implementing proper error handling if needed
