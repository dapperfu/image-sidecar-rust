# Demo Images

This directory contains dummy but valid JPG files for demonstrating sidecar functionality.

## Purpose

These files are minimal valid JPG images (1x1 pixel) that can be used to:
- Test sidecar creation and management
- Demonstrate sidecar operations from both Rust and Python
- Run examples and tutorials
- Test format conversions

## Regenerating Images

To regenerate these images, run:

```bash
python scripts/generate_dummy_jpgs.py --count 20 --output demo_images
```

Or from the repository root:

```bash
python3 scripts/generate_dummy_jpgs.py
```

## Usage

These images can be used with both Rust and Python sidecar implementations:

### Rust Example
```rust
use image_sidecar_rust::ImageSidecar;

let sidecar = ImageSidecar::new(None);
let result = sidecar.create_sidecar(
    &Path::new("demo_images/demo_001.jpg"),
    "my_operation",
    json!({"key": "value"})
).await;
```

### Python Example
```python
from image_sidecar_rust import ImageSidecar

sidecar = ImageSidecar()
result = sidecar.create_sidecar(
    "demo_images/demo_001.jpg",
    "my_operation",
    {"key": "value"}
)
```

## Note

These are minimal valid JPG files suitable for testing. They are not real images and should not be used for actual image processing tasks.

