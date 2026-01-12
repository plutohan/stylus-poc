# On-Chain Image Processing with Arbitrum Stylus

A full image processing suite running entirely on-chain, demonstrating capabilities **impossible in Solidity**.

## What This Does

This project deploys a WASM-based smart contract to Arbitrum that performs real-time image processing. Users can upload any image and apply filters that are computed entirely on-chain by the Stylus VM.

### Available Filters

| Filter | Description | Possible in Solidity? |
|--------|-------------|----------------------|
| **Sobel** | Edge detection (3x3 convolution) | No |
| **Box Blur** | 3x3 average smoothing | No |
| **Gaussian Blur** | 5x5 weighted blur | No |
| **Sharpen** | Edge enhancement | No |
| **Emboss** | 3D relief effect | No |
| **Invert** | Negative colors | Yes |
| **Threshold** | Binary black/white | Yes |
| **Showcase** | Chains blur + sharpen + sobel | No |

## Why Stylus?

Solidity contracts are limited by EVM gas costs, making complex computations prohibitively expensive. Stylus runs WASM at near-native speed, enabling:

- **Convolution kernels** - Multiple nested loops over pixel data
- **Chained operations** - Apply multiple filters in one call
- **Large data processing** - Handle thousands of pixels per call

## Deployed Contract

- **Network:** Arbitrum Sepolia
- **Address:** `0x08e1fa4a6cc71130a1d0a4fae37a4d0649221e4c`
- **Size:** 9.3 KB WASM
- **Arbiscan:** [View Contract](https://sepolia.arbiscan.io/address/0x08e1fa4a6cc71130a1d0a4fae37a4d0649221e4c)

## Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [cargo-stylus](https://github.com/OffchainLabs/cargo-stylus): `cargo install cargo-stylus`
- [Node.js](https://nodejs.org/) (for web UI)

### Run the Web UI

```bash
npm install
npx serve
```

Open http://localhost:3000 to use the image processor.

### Deploy Your Own

1. Set up environment:
```bash
cp .env.example .env
# Edit .env with your private key
```

2. Check the contract:
```bash
cargo stylus check
```

3. Deploy:
```bash
source .env
cargo stylus deploy --endpoint $RPC_URL --private-key $PRIV_KEY
```

## Contract Interface

```solidity
interface IImageProcessor {
    function sobel(uint8[] image, uint32 width, uint32 height) external view returns (uint8[]);
    function blur(uint8[] image, uint32 width, uint32 height) external view returns (uint8[]);
    function gaussianBlur(uint8[] image, uint32 width, uint32 height) external view returns (uint8[]);
    function sharpen(uint8[] image, uint32 width, uint32 height) external view returns (uint8[]);
    function emboss(uint8[] image, uint32 width, uint32 height) external view returns (uint8[]);
    function invert(uint8[] image, uint32 width, uint32 height) external view returns (uint8[]);
    function threshold(uint8[] image, uint32 width, uint32 height, uint8 thresh) external view returns (uint8[]);
    function showcase(uint8[] image, uint32 width, uint32 height) external view returns (uint8[]);
}
```

## Project Structure

```
├── src/
│   └── lib.rs          # Stylus contract with image filters
├── scripts/
│   └── sobel_image.js  # Node.js script to test filters
├── image/
│   └── arbitrum-logo.png
├── index.html          # Web UI
├── Cargo.toml
└── .env.example
```

## Tech Stack

- **Smart Contract:** Rust + Stylus SDK
- **Network:** Arbitrum Sepolia (Stylus testnet)
- **Frontend:** Vanilla HTML/JS + ethers.js
- **Image Processing:** Canvas API (browser) + on-chain WASM

## License

MIT
