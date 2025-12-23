#!/usr/bin/env python3
"""
Demonstration of Python sidecar usage with dummy images.

This example shows how to use the Python sidecar implementation
with the demo_images directory.
"""

import json
from pathlib import Path
from typing import Dict, Any

try:
    from image_sidecar_rust import ImageSidecar, OperationType, SidecarFormat
except ImportError:
    print("Error: image_sidecar_rust package not installed.")
    print("Install with: pip install -e python/")
    exit(1)


def main() -> None:
    """Main demonstration function."""
    print("Python Sidecar Demonstration")
    print("===========================\n")

    sidecar = ImageSidecar()
    demo_dir = Path("demo_images")

    if not demo_dir.exists():
        print("Error: demo_images directory not found. Run scripts/generate_dummy_jpgs.py first.")
        return

    # Example 1: Create a sidecar for an image
    print("1. Creating sidecar for demo_001.jpg")
    image_path = demo_dir / "demo_001.jpg"
    data: Dict[str, Any] = {
        "custom_operation": {
            "success": True,
            "result": "example_data",
            "metadata": {
                "processed_at": "2024-12-19T10:30:00Z"
            }
        }
    }

    sidecar_info = sidecar.create_sidecar(str(image_path), "custom_operation", data)
    
    print(f"   Created sidecar: {sidecar_info['sidecar_path']}")
    print(f"   Operation: {sidecar_info['operation']}")
    print(f"   Data size: {sidecar_info['data_size']} bytes")
    print()

    # Example 2: Find all sidecars
    print("2. Finding all sidecars in demo_images")
    sidecars = sidecar.find_sidecars(str(demo_dir))
    print(f"   Found {len(sidecars)} sidecars")
    for i, sc in enumerate(sidecars[:3], 1):
        print(f"   {i}. {Path(sc['image_path']).name} -> {sc['operation']}")
    print()

    # Example 3: Get statistics
    print("3. Getting statistics")
    stats = sidecar.get_statistics(str(demo_dir))
    print(f"   Total images: {stats['total_images']}")
    print(f"   Total sidecars: {stats['total_sidecars']}")
    print(f"   Coverage: {stats['coverage_percentage']:.1f}%")
    print()

    # Example 4: Validate sidecars
    print("4. Validating sidecars")
    validation_results = sidecar.validate_sidecars(str(demo_dir))
    valid_count = sum(1 for r in validation_results if r['is_valid'])
    print(f"   Valid: {valid_count}/{len(validation_results)}")
    print()

    # Example 5: Convert format
    print("5. Converting sidecars to binary format")
    sidecar.set_default_format(SidecarFormat.BINARY)
    
    # Create a few more sidecars
    for i in range(2, 6):
        img_path = demo_dir / f"demo_{i:03d}.jpg"
        data = {
            "test_operation": {
                "value": i,
                "data": [1, 2, 3]
            }
        }
        sidecar.create_sidecar(str(img_path), "test_operation", data)
    
    converted = sidecar.convert_directory_format(str(demo_dir), SidecarFormat.BINARY)
    print(f"   Converted {converted} sidecars to binary format")
    print()

    print("✓ Demonstration complete!")


if __name__ == "__main__":
    main()

