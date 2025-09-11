#!/bin/bash
# Docker build script for Raziqon Blockchain
set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
REGISTRY="${REGISTRY:-ghcr.io}"
REPO="${REPO:-raziqon/raziqon-blockchain}"
VERSION="${VERSION:-latest}"
PLATFORM="${PLATFORM:-linux/amd64,linux/arm64}"

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Function to check if docker is running
check_docker() {
    if ! docker info > /dev/null 2>&1; then
        print_error "Docker is not running or not accessible"
        exit 1
    fi
    print_success "Docker is running"
}

# Function to build image
build_image() {
    local image_type="$1"
    local dockerfile="$2"
    local tag="${REGISTRY}/${REPO}-${image_type}:${VERSION}"
    
    print_status "Building ${image_type} image: ${tag}"
    
    # Build arguments
    local build_args=(
        --platform "${PLATFORM}"
        --tag "${tag}"
        --file "${dockerfile}"
        --build-arg "VERSION=${VERSION}"
        --build-arg "BUILDKIT_INLINE_CACHE=1"
    )
    
    # Add cache from registry if available
    if docker manifest inspect "${tag}" > /dev/null 2>&1; then
        build_args+=(--cache-from "${tag}")
    fi
    
    # Build the image
    if docker buildx build "${build_args[@]}" .; then
        print_success "Successfully built ${image_type} image"
        
        # Tag as latest if this is a version build
        if [[ "${VERSION}" != "latest" ]]; then
            local latest_tag="${REGISTRY}/${REPO}-${image_type}:latest"
            docker tag "${tag}" "${latest_tag}"
            print_success "Tagged as latest: ${latest_tag}"
        fi
        
        return 0
    else
        print_error "Failed to build ${image_type} image"
        return 1
    fi
}

# Function to push image
push_image() {
    local image_type="$1"
    local tag="${REGISTRY}/${REPO}-${image_type}:${VERSION}"
    
    print_status "Pushing ${image_type} image: ${tag}"
    
    if docker push "${tag}"; then
        print_success "Successfully pushed ${image_type} image"
        
        # Push latest tag if this is a version build
        if [[ "${VERSION}" != "latest" ]]; then
            local latest_tag="${REGISTRY}/${REPO}-${image_type}:latest"
            docker push "${latest_tag}"
            print_success "Pushed latest tag: ${latest_tag}"
        fi
        
        return 0
    else
        print_error "Failed to push ${image_type} image"
        return 1
    fi
}

# Function to test image
test_image() {
    local image_type="$1"
    local tag="${REGISTRY}/${REPO}-${image_type}:${VERSION}"
    
    print_status "Testing ${image_type} image: ${tag}"
    
    case "${image_type}" in
        "blockchain")
            # Test blockchain node
            if docker run --rm "${tag}" raziqon --help > /dev/null; then
                print_success "Blockchain image test passed"
                return 0
            else
                print_error "Blockchain image test failed"
                return 1
            fi
            ;;
        "explorer")
            # Test explorer (basic container start test)
            local container_id
            container_id=$(docker run -d -p 8080:80 "${tag}")
            sleep 5
            
            if curl -f http://localhost:8080/health > /dev/null 2>&1; then
                print_success "Explorer image test passed"
                docker stop "${container_id}" > /dev/null
                docker rm "${container_id}" > /dev/null
                return 0
            else
                print_error "Explorer image test failed"
                docker stop "${container_id}" > /dev/null
                docker rm "${container_id}" > /dev/null
                return 1
            fi
            ;;
        *)
            print_warning "No test defined for ${image_type}"
            return 0
            ;;
    esac
}

# Function to scan image for vulnerabilities
scan_image() {
    local image_type="$1"
    local tag="${REGISTRY}/${REPO}-${image_type}:${VERSION}"
    
    print_status "Scanning ${image_type} image for vulnerabilities: ${tag}"
    
    # Check if trivy is installed
    if command -v trivy > /dev/null 2>&1; then
        if trivy image --exit-code 1 --severity HIGH,CRITICAL "${tag}"; then
            print_success "Security scan passed for ${image_type}"
            return 0
        else
            print_warning "Security scan found vulnerabilities in ${image_type}"
            return 1
        fi
    else
        print_warning "Trivy not installed, skipping security scan"
        return 0
    fi
}

# Function to generate SBOM
generate_sbom() {
    local image_type="$1"
    local tag="${REGISTRY}/${REPO}-${image_type}:${VERSION}"
    local sbom_file="sbom-${image_type}-${VERSION}.spdx.json"
    
    print_status "Generating SBOM for ${image_type} image"
    
    # Check if syft is installed
    if command -v syft > /dev/null 2>&1; then
        if syft "${tag}" -o spdx-json > "${sbom_file}"; then
            print_success "SBOM generated: ${sbom_file}"
            return 0
        else
            print_error "Failed to generate SBOM for ${image_type}"
            return 1
        fi
    else
        print_warning "Syft not installed, skipping SBOM generation"
        return 0
    fi
}

# Main function
main() {
    local action="${1:-build}"
    local target="${2:-all}"
    local push_flag="${3:-false}"
    
    print_status "Starting Docker build process"
    print_status "Action: ${action}, Target: ${target}, Push: ${push_flag}"
    
    # Check prerequisites
    check_docker
    
    # Setup buildx if not already done
    if ! docker buildx ls | grep -q "raziqon-builder"; then
        print_status "Setting up Docker buildx builder"
        docker buildx create --name raziqon-builder --use
        docker buildx inspect --bootstrap
    fi
    
    # Define images to build
    declare -A images
    images["blockchain"]="Dockerfile"
    images["explorer"]="Dockerfile.explorer"
    
    # Filter images based on target
    if [[ "${target}" != "all" ]]; then
        if [[ -z "${images[$target]:-}" ]]; then
            print_error "Unknown target: ${target}"
            print_status "Available targets: ${!images[*]} all"
            exit 1
        fi
        declare -A filtered_images
        filtered_images["${target}"]="${images[$target]}"
        images=()
        for key in "${!filtered_images[@]}"; do
            images["$key"]="${filtered_images[$key]}"
        done
    fi
    
    # Process each image
    local overall_success=true
    for image_type in "${!images[@]}"; do
        local dockerfile="${images[$image_type]}"
        
        print_status "Processing ${image_type} image"
        
        case "${action}" in
            "build")
                if ! build_image "${image_type}" "${dockerfile}"; then
                    overall_success=false
                fi
                
                if [[ "${push_flag}" == "true" ]]; then
                    if ! push_image "${image_type}"; then
                        overall_success=false
                    fi
                fi
                ;;
            "test")
                if ! test_image "${image_type}"; then
                    overall_success=false
                fi
                ;;
            "scan")
                if ! scan_image "${image_type}"; then
                    overall_success=false
                fi
                ;;
            "sbom")
                if ! generate_sbom "${image_type}"; then
                    overall_success=false
                fi
                ;;
            "all")
                if ! build_image "${image_type}" "${dockerfile}"; then
                    overall_success=false
                    continue
                fi
                
                if ! test_image "${image_type}"; then
                    overall_success=false
                    continue
                fi
                
                scan_image "${image_type}" || true  # Don't fail on security scan
                generate_sbom "${image_type}" || true  # Don't fail on SBOM generation
                
                if [[ "${push_flag}" == "true" ]]; then
                    if ! push_image "${image_type}"; then
                        overall_success=false
                    fi
                fi
                ;;
            *)
                print_error "Unknown action: ${action}"
                print_status "Available actions: build, test, scan, sbom, all"
                exit 1
                ;;
        esac
        
        echo ""  # Add spacing between images
    done
    
    # Final status
    if [[ "${overall_success}" == "true" ]]; then
        print_success "All operations completed successfully!"
        exit 0
    else
        print_error "Some operations failed!"
        exit 1
    fi
}

# Help function
show_help() {
    cat << EOF
Raziqon Blockchain Docker Build Script

Usage: $0 [ACTION] [TARGET] [PUSH]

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

PUSH:
    true     Push images to registry after build
    false    Don't push images (default)

ENVIRONMENT VARIABLES:
    REGISTRY    Container registry (default: ghcr.io)
    REPO        Repository name (default: raziqon/raziqon-blockchain)
    VERSION     Image version tag (default: latest)
    PLATFORM    Target platforms (default: linux/amd64,linux/arm64)

EXAMPLES:
    $0                                    # Build all images
    $0 build blockchain                   # Build only blockchain image
    $0 all explorer true                  # Build, test, scan explorer and push
    $0 test all                          # Test all images
    
    REGISTRY=docker.io REPO=myorg/raziqon VERSION=v1.0.0 $0 build all true

EOF
}

# Check for help flag
if [[ "${1:-}" == "--help" ]] || [[ "${1:-}" == "-h" ]]; then
    show_help
    exit 0
fi

# Run main function
main "$@"
