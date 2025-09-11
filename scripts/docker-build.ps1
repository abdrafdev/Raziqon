# PowerShell Docker build script for Raziqon Blockchain
param(
    [string]$Action = "build",
    [string]$Target = "all",
    [switch]$Push = $false,
    [switch]$Help = $false
)

# Configuration
$REGISTRY = if ($env:REGISTRY) { $env:REGISTRY } else { "ghcr.io" }
$REPO = if ($env:REPO) { $env:REPO } else { "raziqon/raziqon-blockchain" }
$VERSION = if ($env:VERSION) { $env:VERSION } else { "latest" }
$PLATFORM = if ($env:PLATFORM) { $env:PLATFORM } else { "linux/amd64,linux/arm64" }

# Function to print colored output
function Write-Status {
    param([string]$Message)
    Write-Host "[INFO] $Message" -ForegroundColor Blue
}

function Write-Success {
    param([string]$Message)
    Write-Host "[SUCCESS] $Message" -ForegroundColor Green
}

function Write-Warning {
    param([string]$Message)
    Write-Host "[WARNING] $Message" -ForegroundColor Yellow
}

function Write-Error {
    param([string]$Message)
    Write-Host "[ERROR] $Message" -ForegroundColor Red
}

# Function to show help
function Show-Help {
    @"
Raziqon Blockchain Docker Build Script (PowerShell)

Usage: .\docker-build.ps1 [-Action <ACTION>] [-Target <TARGET>] [-Push] [-Help]

ACTIONS:
    build    Build Docker images (default)
    test     Test Docker images
    scan     Scan images for vulnerabilities
    sbom     Generate Software Bill of Materials
    all      Build, test, scan, and generate SBOM

TARGETS:
    blockchain    Build only blockchain node image
    explorer      Build only explorer image
    all          Build all images (default)

FLAGS:
    -Push    Push images to registry after build
    -Help    Show this help message

ENVIRONMENT VARIABLES:
    REGISTRY    Container registry (default: ghcr.io)
    REPO        Repository name (default: raziqon/raziqon-blockchain)
    VERSION     Image version tag (default: latest)
    PLATFORM    Target platforms (default: linux/amd64,linux/arm64)

EXAMPLES:
    .\docker-build.ps1                                    # Build all images
    .\docker-build.ps1 -Action build -Target blockchain   # Build only blockchain image
    .\docker-build.ps1 -Action all -Target explorer -Push # Build, test, scan explorer and push
    .\docker-build.ps1 -Action test -Target all          # Test all images
    
    `$env:REGISTRY="docker.io"; `$env:REPO="myorg/raziqon"; `$env:VERSION="v1.0.0"; .\docker-build.ps1 -Action build -Target all -Push

"@
}

# Function to check if docker is running
function Test-Docker {
    try {
        $null = docker info 2>$null
        Write-Success "Docker is running"
        return $true
    }
    catch {
        Write-Error "Docker is not running or not accessible"
        return $false
    }
}

# Function to build image
function Build-Image {
    param(
        [string]$ImageType,
        [string]$Dockerfile
    )
    
    $tag = "${REGISTRY}/${REPO}-${ImageType}:${VERSION}"
    Write-Status "Building $ImageType image: $tag"
    
    # Build arguments
    $buildArgs = @(
        "buildx", "build",
        "--platform", $PLATFORM,
        "--tag", $tag,
        "--file", $Dockerfile,
        "--build-arg", "VERSION=$VERSION",
        "--build-arg", "BUILDKIT_INLINE_CACHE=1"
    )
    
    # Check if image exists for cache
    try {
        docker manifest inspect $tag 2>$null | Out-Null
        $buildArgs += @("--cache-from", $tag)
    }
    catch {
        # Image doesn't exist, no cache available
    }
    
    # Add current directory
    $buildArgs += "."
    
    # Build the image
    try {
        & docker @buildArgs
        if ($LASTEXITCODE -eq 0) {
            Write-Success "Successfully built $ImageType image"
            
            # Tag as latest if this is a version build
            if ($VERSION -ne "latest") {
                $latestTag = "${REGISTRY}/${REPO}-${ImageType}:latest"
                docker tag $tag $latestTag
                Write-Success "Tagged as latest: $latestTag"
            }
            
            return $true
        }
        else {
            Write-Error "Failed to build $ImageType image"
            return $false
        }
    }
    catch {
        Write-Error "Failed to build $ImageType image: $($_.Exception.Message)"
        return $false
    }
}

# Function to push image
function Push-Image {
    param([string]$ImageType)
    
    $tag = "${REGISTRY}/${REPO}-${ImageType}:${VERSION}"
    Write-Status "Pushing $ImageType image: $tag"
    
    try {
        docker push $tag
        if ($LASTEXITCODE -eq 0) {
            Write-Success "Successfully pushed $ImageType image"
            
            # Push latest tag if this is a version build
            if ($VERSION -ne "latest") {
                $latestTag = "${REGISTRY}/${REPO}-${ImageType}:latest"
                docker push $latestTag
                Write-Success "Pushed latest tag: $latestTag"
            }
            
            return $true
        }
        else {
            Write-Error "Failed to push $ImageType image"
            return $false
        }
    }
    catch {
        Write-Error "Failed to push $ImageType image: $($_.Exception.Message)"
        return $false
    }
}

# Function to test image
function Test-Image {
    param([string]$ImageType)
    
    $tag = "${REGISTRY}/${REPO}-${ImageType}:${VERSION}"
    Write-Status "Testing $ImageType image: $tag"
    
    switch ($ImageType) {
        "blockchain" {
            try {
                $output = docker run --rm $tag raziqon --help 2>$null
                if ($LASTEXITCODE -eq 0) {
                    Write-Success "Blockchain image test passed"
                    return $true
                }
                else {
                    Write-Error "Blockchain image test failed"
                    return $false
                }
            }
            catch {
                Write-Error "Blockchain image test failed: $($_.Exception.Message)"
                return $false
            }
        }
        "explorer" {
            try {
                $containerId = docker run -d -p 8080:80 $tag
                Start-Sleep -Seconds 5
                
                $response = Invoke-WebRequest -Uri "http://localhost:8080/health" -UseBasicParsing -TimeoutSec 10
                if ($response.StatusCode -eq 200) {
                    Write-Success "Explorer image test passed"
                    docker stop $containerId | Out-Null
                    docker rm $containerId | Out-Null
                    return $true
                }
                else {
                    Write-Error "Explorer image test failed"
                    docker stop $containerId | Out-Null
                    docker rm $containerId | Out-Null
                    return $false
                }
            }
            catch {
                Write-Error "Explorer image test failed: $($_.Exception.Message)"
                if ($containerId) {
                    docker stop $containerId | Out-Null
                    docker rm $containerId | Out-Null
                }
                return $false
            }
        }
        default {
            Write-Warning "No test defined for $ImageType"
            return $true
        }
    }
}

# Function to scan image for vulnerabilities
function Test-ImageSecurity {
    param([string]$ImageType)
    
    $tag = "${REGISTRY}/${REPO}-${ImageType}:${VERSION}"
    Write-Status "Scanning $ImageType image for vulnerabilities: $tag"
    
    # Check if trivy is installed
    try {
        trivy --version | Out-Null
        trivy image --exit-code 1 --severity HIGH,CRITICAL $tag
        if ($LASTEXITCODE -eq 0) {
            Write-Success "Security scan passed for $ImageType"
            return $true
        }
        else {
            Write-Warning "Security scan found vulnerabilities in $ImageType"
            return $false
        }
    }
    catch {
        Write-Warning "Trivy not installed, skipping security scan"
        return $true
    }
}

# Function to generate SBOM
function New-SBOM {
    param([string]$ImageType)
    
    $tag = "${REGISTRY}/${REPO}-${ImageType}:${VERSION}"
    $sbomFile = "sbom-${ImageType}-${VERSION}.spdx.json"
    
    Write-Status "Generating SBOM for $ImageType image"
    
    # Check if syft is installed
    try {
        syft --version | Out-Null
        syft $tag -o spdx-json | Out-File -FilePath $sbomFile -Encoding UTF8
        if ($LASTEXITCODE -eq 0) {
            Write-Success "SBOM generated: $sbomFile"
            return $true
        }
        else {
            Write-Error "Failed to generate SBOM for $ImageType"
            return $false
        }
    }
    catch {
        Write-Warning "Syft not installed, skipping SBOM generation"
        return $true
    }
}

# Main function
function Invoke-Main {
    Write-Status "Starting Docker build process"
    Write-Status "Action: $Action, Target: $Target, Push: $Push"
    
    # Check prerequisites
    if (-not (Test-Docker)) {
        exit 1
    }
    
    # Setup buildx if not already done
    $builderExists = docker buildx ls | Select-String "raziqon-builder"
    if (-not $builderExists) {
        Write-Status "Setting up Docker buildx builder"
        docker buildx create --name raziqon-builder --use
        docker buildx inspect --bootstrap
    }
    
    # Define images to build
    $images = @{
        "blockchain" = "Dockerfile"
        "explorer" = "Dockerfile.explorer"
    }
    
    # Filter images based on target
    if ($Target -ne "all") {
        if (-not $images.ContainsKey($Target)) {
            Write-Error "Unknown target: $Target"
            Write-Status "Available targets: $($images.Keys -join ', '), all"
            exit 1
        }
        $filteredImages = @{}
        $filteredImages[$Target] = $images[$Target]
        $images = $filteredImages
    }
    
    # Process each image
    $overallSuccess = $true
    foreach ($imageType in $images.Keys) {
        $dockerfile = $images[$imageType]
        
        Write-Status "Processing $imageType image"
        
        switch ($Action) {
            "build" {
                if (-not (Build-Image -ImageType $imageType -Dockerfile $dockerfile)) {
                    $overallSuccess = $false
                }
                
                if ($Push) {
                    if (-not (Push-Image -ImageType $imageType)) {
                        $overallSuccess = $false
                    }
                }
            }
            "test" {
                if (-not (Test-Image -ImageType $imageType)) {
                    $overallSuccess = $false
                }
            }
            "scan" {
                if (-not (Test-ImageSecurity -ImageType $imageType)) {
                    $overallSuccess = $false
                }
            }
            "sbom" {
                if (-not (New-SBOM -ImageType $imageType)) {
                    $overallSuccess = $false
                }
            }
            "all" {
                if (-not (Build-Image -ImageType $imageType -Dockerfile $dockerfile)) {
                    $overallSuccess = $false
                    continue
                }
                
                if (-not (Test-Image -ImageType $imageType)) {
                    $overallSuccess = $false
                    continue
                }
                
                # Don't fail on security scan or SBOM generation
                Test-ImageSecurity -ImageType $imageType | Out-Null
                New-SBOM -ImageType $imageType | Out-Null
                
                if ($Push) {
                    if (-not (Push-Image -ImageType $imageType)) {
                        $overallSuccess = $false
                    }
                }
            }
            default {
                Write-Error "Unknown action: $Action"
                Write-Status "Available actions: build, test, scan, sbom, all"
                exit 1
            }
        }
        
        Write-Host ""  # Add spacing between images
    }
    
    # Final status
    if ($overallSuccess) {
        Write-Success "All operations completed successfully!"
        exit 0
    }
    else {
        Write-Error "Some operations failed!"
        exit 1
    }
}

# Show help if requested
if ($Help) {
    Show-Help
    exit 0
}

# Run main function
Invoke-Main
