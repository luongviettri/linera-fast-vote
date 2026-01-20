# Linera Fast Vote

A fast voting application built on the Linera blockchain platform. Each time a user clicks the button, the vote count is automatically incremented by 1.

## 📋 Description

Linera Fast Vote is a simple blockchain application that allows users to vote by incrementing a counter. The application is built with Rust and uses the Linera SDK to take advantage of Linera blockchain features such as high speed and scalability.

## ✨ Features

- ✅ Simple voting: Each button click increases the vote count by 1
- ✅ GraphQL API: Query and mutate data via GraphQL
- ✅ Blockchain-based: Data is securely stored on the Linera blockchain
- ✅ State management: Efficient state management using Linera Views

## 🛠️ Requirements

- Rust 1.86.0 or newer
- Linera SDK 0.15.8
- Cargo (comes with Rust)

## 📦 Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd linera-fast-vote
```

2. Install dependencies:
```bash
cargo build
```

## 🚀 Usage

### Run tests

```bash
cargo test
```

### Build contract and service

```bash
# Build contract
cargo build --release --bin my_counter_contract

# Build service
cargo build --release --bin my_counter_service
```

### Deploying on Linera

After building, you can deploy the contract and service to the Linera network. Refer to the Linera documentation for instructions on deploying applications.

## 📁 Project Structure

```
linera-fast-vote/
├── src/
│   ├── lib.rs          # Defines ABI and Operation
│   ├── contract.rs     # Contract logic - handles operations
│   ├── service.rs      # Service logic - GraphQL API
│   └── state.rs        # State management
├── tests/
│   └── single_chain.rs # Integration tests
├── Cargo.toml          # Dependencies and configuration
└── README.md           # Project documentation
```

## 🔧 Technology Used

- **Linera SDK 0.15.8**: Main blockchain framework
- **Linera Views 0.15.8**: State management
- **Async GraphQL 7.0.17**: GraphQL API
- **Rust 2021 Edition**: Programming language

## 📝 API

### GraphQL Query

Query the current vote count:

```graphql
query {
  value
}
```

### GraphQL Mutation

Increment the vote count by 1:

```graphql
mutation {
  increment
}
```

## 🧪 Testing

The project includes unit tests for both contract and service:

```bash
# Run all tests
cargo test

# Run tests for contract
cargo test --bin my_counter_contract

# Run tests for service
cargo test --bin my_counter_service
```

## 📄 License

[Add license information if available]

## 👥 Contribution

All contributions are welcome! Please create an issue or pull request.

## 📞 Contact

[Add contact information if needed]
