const { ethers } = require("ethers")
const sharp = require("sharp")
const path = require("path")
require("dotenv").config()

const ABI = [
	"function applySobel(uint8[] image, uint32 width, uint32 height) external view returns (uint8[])",
]

async function main() {
	const inputPath = process.argv[2] || path.join(__dirname, "../image/arbitrum-logo.png")
	const outputPath = inputPath.replace(/(\.[^.]+)$/, "_sobel$1")

	console.log("\n=== Sobel Edge Detection via Stylus Contract ===\n")
	console.log(`Input:  ${inputPath}`)
	console.log(`Output: ${outputPath}`)

	// Load and convert image to grayscale
	console.log("\n[1] Loading image...")
	const image = sharp(inputPath)
	const metadata = await image.metadata()
	const { width, height } = metadata
	console.log(`    Dimensions: ${width}x${height}`)

	const grayscaleBuffer = await image.grayscale().raw().toBuffer()
	const pixels = Array.from(grayscaleBuffer)
	console.log(`    Pixels: ${pixels.length}`)

	// Connect to contract
	console.log("\n[2] Connecting to Arbitrum Sepolia...")
	const provider = new ethers.JsonRpcProvider(process.env.RPC_URL)
	const network = await provider.getNetwork()
	console.log(`    Chain ID: ${network.chainId}`)
	console.log(`    Contract: ${process.env.STYLUS_CONTRACT_ADDRESS}`)

	const contract = new ethers.Contract(
		process.env.STYLUS_CONTRACT_ADDRESS,
		ABI,
		provider
	)

	// Call contract
	console.log("\n[3] Calling applySobel on-chain...")
	const startTime = Date.now()
	const result = await contract.applySobel(pixels, width, height)
	const elapsed = Date.now() - startTime
	console.log(`    Completed in ${elapsed}ms`)
	console.log(`    Output pixels: ${result.length}`)

	// Save result
	console.log("\n[4] Saving result...")
	const resultPixels = Uint8Array.from(result.map(Number))
	await sharp(resultPixels, { raw: { width, height, channels: 1 } })
		.png()
		.toFile(outputPath)
	console.log(`    Saved to: ${outputPath}`)

	console.log("\n=== Done ===\n")
}

main().catch(console.error)
