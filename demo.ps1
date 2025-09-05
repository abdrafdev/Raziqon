# Raziqon Blockchain Demo Script
# This script demonstrates all features of the blockchain

Write-Host "`n===================================" -ForegroundColor Cyan
Write-Host "   RAZIQON BLOCKCHAIN DEMO" -ForegroundColor Yellow
Write-Host "   Featuring the RZQ Token" -ForegroundColor Yellow
Write-Host "===================================`n" -ForegroundColor Cyan

# Step 1: Create wallets
Write-Host "[1] Creating wallets..." -ForegroundColor Green
$wallet1 = & cargo run --release -- create-wallet 2>&1 | Select-String "Address" | Out-String
Write-Host $wallet1

# Step 2: Mine a block
Write-Host "`n[2] Mining a block..." -ForegroundColor Green
& cargo run --release -- mine

# Step 3: View the blockchain
Write-Host "`n[3] Current blockchain state:" -ForegroundColor Green
& cargo run --release -- print-chain

# Step 4: Run comprehensive examples
Write-Host "`n[4] Running transaction demonstration..." -ForegroundColor Green
& cargo run --release --example transaction_demo

Write-Host "`n[5] Running mining demonstration..." -ForegroundColor Green
& cargo run --release --example mining_demo

Write-Host "`n===================================" -ForegroundColor Cyan
Write-Host "   Demo Complete!" -ForegroundColor Yellow
Write-Host "   Total RZQ in circulation" -ForegroundColor Yellow
Write-Host "===================================`n" -ForegroundColor Cyan
