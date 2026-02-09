# Multi-DEX Swap Router on Solana Using Beethoven and Pinocchio

## Overview

This project implements a high-performance Solana smart contract designed to enable users to perform token swaps across multiple decentralized exchanges (DEXs) through a unified interface. The contract leverages the Beethoven framework to provide protocol-agnostic cross-program invocation (CPI) routing and uses the Pinocchio framework to ensure efficient, low-overhead execution on Solana.  

The solution allows users to select the target protocol at runtime, including Jupiter and Titan, with the architecture designed for extensibility to incorporate additional DEXs or swap protocols in the future without requiring changes to the core contract logic.

## Features

- Unified instruction interface for performing swaps across multiple DEXs.  
- Protocol-agnostic CPI routing powered by Beethoven.  
- User-selectable swap targets, allowing dynamic choice of Jupiter, Titan, or any future supported protocol.  
- Modular design that supports the addition of new swap protocols via Beethoven features.  
- High-performance execution with minimal compute overhead using Pinocchio.  
- Safety-focused design with strict validation of accounts and supported protocols.

## Architecture

The contract is structured around three core components:

**1. Config State**  
A program-derived account that stores administrative information and a list of supported swap protocols. This allows administrators to add or remove protocols without changing the core logic of the contract.

**2. Swap Instruction**  
A single entry-point instruction that accepts a target program identifier and serialized instruction data corresponding to the desired swap protocol. This instruction is protocol-agnostic and relies on Beethoven to route the CPI appropriately.

**3. CPI Handlers**  
Dedicated handlers for each supported protocol parse the provided accounts into typed contexts and construct the required CPI instructions. Beethoven automatically dispatches the instruction to the correct protocol based on the first account in the remaining accounts list.

## Supported Protocols

The current implementation supports:

- Jupiter  
- Titan  

Support for additional protocols can be added by implementing the corresponding swap trait in Beethoven and enabling the feature flag in the project configuration.

## Safety and Validation

The contract enforces strict validation to ensure:

- Only supported protocols can be invoked.  
- All required accounts are present and correctly ordered.  
- CPI instructions are correctly constructed to prevent runtime failures.  

Errors are clearly defined for unsupported protocols, invalid accounts, or CPI execution failures.

## Installation

Clone the repository and configure your development environment for Solana and Rust development. Ensure that the Pinocchio framework and Beethoven crate are included as dependencies.

```bash
git clone https://github.com/subhdotsol/multidex-swap-router
cd multidex-swap-router
cargo build-bpf
