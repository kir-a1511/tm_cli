#!/bin/bash

# Exit immediately if a command exits with a non-zero status
set -e

# Configuration
BINARY_NAME="tm_cli" # Change this to your actual binary name
TARGET_DIR="/usr/local/bin"

echo "Checking for Cargo..."
if ! command -v cargo &> /dev/null; then
    echo "Error: Cargo is not installed." >&2
    echo "Please install Rust and Cargo first: https://rustup.rs" >&2
    exit 1
fi

echo "Cargo found. Building the project in release mode..."
cargo build --release

echo "Installing the binary to $TARGET_DIR..."
# Using sudo because /usr/local/bin usually requires root privileges
if [ -f "target/release/$BINARY_NAME" ]; then
    sudo cp "target/release/$BINARY_NAME" "$TARGET_DIR/tm"
    sudo chmod +x "$TARGET_DIR/tm"
    echo "Success! You can now run '$BINARY_NAME' from anywhere."
else
    echo "Error: Binary target/release/$BINARY_NAME not found." >&2
    exit 1
fi
