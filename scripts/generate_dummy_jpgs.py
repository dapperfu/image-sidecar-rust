#!/usr/bin/env python3
"""
Generate dummy but valid JPG files for testing and demonstration.

This script creates minimal valid JPG files that can be used for sidecar
demonstrations. The files are very small (1x1 pixel) but are valid JPG format.

Usage:
    python scripts/generate_dummy_jpgs.py [--count COUNT] [--output OUTPUT_DIR]

Args:
    --count: Number of JPG files to generate (default: 20)
    --output: Output directory (default: demo_images/)
"""

import argparse
import logging
import sys
from pathlib import Path
from typing import Optional

try:
    from PIL import Image
except ImportError:
    print("Error: PIL (Pillow) is required. Install with: pip install Pillow")
    sys.exit(1)


def generate_dummy_jpg(
    output_path: Path,
    width: int = 1,
    height: int = 1,
    quality: int = 95,
) -> None:
    """Generate a minimal valid JPG file.
    
    Args:
        output_path: Path where the JPG file should be created
        width: Image width in pixels (default: 1)
        height: Image height in pixels (default: 1)
        quality: JPEG quality (default: 95)
    
    Raises:
        OSError: If file cannot be written
    """
    # Create a minimal image (1x1 pixel, RGB)
    img = Image.new("RGB", (width, height), color=(128, 128, 128))
    
    # Save as JPEG
    img.save(output_path, "JPEG", quality=quality)
    
    logging.info(f"Generated: {output_path}")


def generate_multiple_jpgs(
    output_dir: Path,
    count: int = 20,
    prefix: str = "demo",
) -> None:
    """Generate multiple dummy JPG files.
    
    Args:
        output_dir: Directory where JPG files should be created
        count: Number of JPG files to generate
        prefix: Filename prefix (default: "demo")
    
    Raises:
        OSError: If directory cannot be created or files cannot be written
    """
    output_dir.mkdir(parents=True, exist_ok=True)
    
    logging.info(f"Generating {count} dummy JPG files in {output_dir}")
    
    for i in range(1, count + 1):
        filename = f"{prefix}_{i:03d}.jpg"
        output_path = output_dir / filename
        generate_dummy_jpg(output_path)
    
    logging.info(f"Successfully generated {count} JPG files")


def main() -> None:
    """Main entry point."""
    parser = argparse.ArgumentParser(
        description="Generate dummy but valid JPG files for testing"
    )
    parser.add_argument(
        "--count",
        type=int,
        default=20,
        help="Number of JPG files to generate (default: 20)",
    )
    parser.add_argument(
        "--output",
        type=str,
        default="demo_images",
        help="Output directory (default: demo_images/)",
    )
    parser.add_argument(
        "--verbose",
        "-v",
        action="store_true",
        help="Enable verbose logging",
    )
    
    args = parser.parse_args()
    
    # Setup logging
    log_level = logging.DEBUG if args.verbose else logging.INFO
    logging.basicConfig(
        level=log_level,
        format="%(levelname)s: %(message)s",
    )
    
    output_dir = Path(args.output)
    
    try:
        generate_multiple_jpgs(output_dir, count=args.count)
        print(f"\n✓ Successfully generated {args.count} JPG files in {output_dir}")
    except Exception as e:
        logging.error(f"Error generating JPG files: {e}")
        sys.exit(1)


if __name__ == "__main__":
    main()

