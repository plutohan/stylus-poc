#!/bin/bash
set -e

# Load environment variables
source "$(dirname "$0")/../.env"

CONTRACT_ADDRESS="${STYLUS_CONTRACT_ADDRESS}"
RPC="${RPC_URL}"

echo "Testing SobelProcessor contract at: $CONTRACT_ADDRESS"
echo "RPC: $RPC"
echo ""

# Test 1: Simple 3x3 image with vertical edge
# Image:  0   255   0
#         0   255   0
#         0   255   0
# Expected: Center pixel (1,1) should be 0 (symmetric, no edge detected)

echo "=== Test 1: 3x3 vertical line (symmetric) ==="
# Encode: uint8[] = [0,255,0,0,255,0,0,255,0], width=3, height=3
# Using cast to call the view function

RESULT=$(cast call "$CONTRACT_ADDRESS" \
  "applySobel(uint8[],uint32,uint32)(uint8[])" \
  "[0,255,0,0,255,0,0,255,0]" 3 3 \
  --rpc-url "$RPC" 2>&1)

echo "Input:  [0,255,0,0,255,0,0,255,0] (3x3)"
echo "Output: $RESULT"
echo ""

# Test 2: 4x3 image with horizontal edge
# Image:  0    0   255  255
#         0    0   255  255
#         0    0   255  255
# Expected: Strong edge at (1,1) where black meets white

echo "=== Test 2: 4x3 with horizontal edge ==="
RESULT=$(cast call "$CONTRACT_ADDRESS" \
  "applySobel(uint8[],uint32,uint32)(uint8[])" \
  "[0,0,255,255,0,0,255,255,0,0,255,255]" 4 3 \
  --rpc-url "$RPC" 2>&1)

echo "Input:  [0,0,255,255,0,0,255,255,0,0,255,255] (4x3)"
echo "Output: $RESULT"
echo ""

# Test 3: All black image (no edges)
echo "=== Test 3: 3x3 all black (no edges) ==="
RESULT=$(cast call "$CONTRACT_ADDRESS" \
  "applySobel(uint8[],uint32,uint32)(uint8[])" \
  "[0,0,0,0,0,0,0,0,0]" 3 3 \
  --rpc-url "$RPC" 2>&1)

echo "Input:  [0,0,0,0,0,0,0,0,0] (3x3)"
echo "Output: $RESULT"
echo ""

# Test 4: All white image (no edges)
echo "=== Test 4: 3x3 all white (no edges) ==="
RESULT=$(cast call "$CONTRACT_ADDRESS" \
  "applySobel(uint8[],uint32,uint32)(uint8[])" \
  "[255,255,255,255,255,255,255,255,255]" 3 3 \
  --rpc-url "$RPC" 2>&1)

echo "Input:  [255,255,255,255,255,255,255,255,255] (3x3)"
echo "Output: $RESULT"
echo ""

echo "=== All tests completed ==="
