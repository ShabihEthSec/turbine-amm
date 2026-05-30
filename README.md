# Turbine AMM

Turbine AMM is a high-performance, decentralized Automated Market Maker (AMM) built on the Solana blockchain using the Anchor Framework. It implements the standard Constant Product formula (`x * y = k`) to facilitate decentralized token swaps, liquidity provision, and yield generation.

---

## 🚀 Features

- **Constant Product Market Making**: Implements the `x * y = k` curve for price discovery.
- **Permissionless Pool Creation**: Initialize liquidity pools for any pair of SPL tokens.
- **Liquidity Management**: Support for depositing assets to earn LP tokens and withdrawing assets by burning LP tokens.
- **Slippage Protection**: Built-in checks for minimum output amounts and maximum input limits.
- **High-Performance Testing**: Utilizes LiteSVM for lightning-fast instruction testing without the overhead of a full local validator.
- **Security Oriented**: Written in Rust with Anchor's safety checks and PDA (Program Derived Address) based vault management.

---

## 🏗 Architecture

The program is organized into modular instruction handlers:

### Initialize

Sets up the AMM config, creates the LP token mint, and initializes the token vaults.

### Deposit

Allows users to provide liquidity. Minting LP tokens is proportional to the value added to the pool.

### Withdraw

Allows users to burn LP tokens to receive their share of the underlying assets.

### Swap

Facilitates token swaps between token X and token Y with automated fee collection.

---

## Program State

### Config

Stores pool metadata, fees, authority details, and seed information.

### Vaults

Secure PDAs that hold the pool's token reserves.

---

## 🛠 Prerequisites

- Rust
- Solana CLI
- Anchor Framework

---

## 📦 Installation

### Clone the repository

```bash
git clone https://github.com/ShabihEthSec/turbine-amm.git
cd turbine-amm
```

### Install dependencies

```bash
yarn install
```

### Build the program

```bash
anchor build
```

---

## 🧪 Testing

This project uses LiteSVM for testing, which provides faster execution than the standard `solana-test-validator`.

Run the Rust integration tests:

```bash
cargo test -- --nocapture
```

### Test Coverage

- **test_initialize** – Verification of pool setup and PDA derivation.
- **test_deposit** – Adding liquidity and verifying LP token minting.
- **test_withdraw** – Burning LP tokens and retrieving vault assets.
- **test_swap** – Executing swaps and validating constant product math.

---

## 🔧 Configuration

The AMM logic utilizes the `constant-product-curve` crate.

### Default Parameters

- **Fee:** 30 basis points (0.3%)
- **Precision:** Supports up to 6 decimal places for curve calculations.

Fee structures and decimals are configurable during the initialization phase.

---

## 🔐 Security

This project was developed with security as a priority:

### PDA Authority

Only the program can sign for vault transactions.

### Boxed Accounts

Uses `Box<Account<...>>` to manage stack space and prevent stack frame overflows.

### Signer Verification

All state-changing instructions require valid user signatures.

---

## 📜 License

This project is licensed under the MIT License. See the `LICENSE` file for details.

---

## 👨‍💻 Developed By

**ShabihEthSec**

GitHub: https://github.com/ShabihEthSec

---

## 📝 Note on Previous Error

If you encounter a `u64.to_le_bytes()` array mismatch when deriving PDAs, ensure the byte array is coerced into a slice using `.as_ref()`:

```rust
Pubkey::find_program_address(
    &[b"config", 123u64.to_le_bytes().as_ref()],
    &program_id,
);
```

This ensures the PDA seeds have the correct type expected by `find_program_address`.
