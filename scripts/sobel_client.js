const { ethers } = require("ethers")
const fs = require("fs")
const path = require("path")

// This example assumes you have an RPC setup and a deployed contract address.
// Since we are in a POC environment without a real node, this serves as a structural example.

async function main() {
	// 1. Setup Provider & Wallet
	// Replace with actual RPC and Private Key
	const provider = new ethers.JsonRpcProvider("http://localhost:8547")
	const wallet = new ethers.Wallet(
		process.env.PRIVATE_KEY ||
			"0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80",
		provider
	)

	// 2. Setup Contract
	// We need the ABI. In a real workflow, you would get this from `cargo stylus export-abi`.
	// For this POC, we manually define the function signature.
	const abi = [
		"function applySobel(bytes image, uint32 width, uint32 height) external view returns (bytes)",
	]

	// Replace with your deployed contract address
	const contractAddress =
		process.env.CONTRACT_ADDRESS ||
		"0x0000000000000000000000000000000000000000"
	const contract = new ethers.Contract(contractAddress, abi, wallet)

	// 3. Prepare Image Data
	// For demonstration, let's create a simple 5x5 dummy image with a vertical line.
	// 0   0   255 0   0
	// 0   0   255 0   0
	// ...
	const width = 5
	const height = 5
	const pixels = [
		0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 0,
		0, 255, 0, 0,
	]
	const imageBuffer = Uint8Array.from(pixels)

	console.log("Input Image (Indices):", pixels)

	// 4. Call Contract
	try {
		console.log("Calling applySobel...")
		// Note: 'view' functions are free to call via eth_call (no gas if strictly reading/computing locally).
		// However, Stylus contracts are deployed code, so complex logic runs in the VM.
		const resultHex = await contract.applySobel(imageBuffer, width, height)

		// Ethers returns bytes as a hex string. Convert back to array.
		const resultBytes = ethers.getBytes(resultHex)

		console.log("Output Image (Sobel):", Array.from(resultBytes))
	} catch (error) {
		console.error("Error calling contract:", error)
	}
}

main().catch(console.error)
