# image-sidecar-rust Python Package

High-performance Rust implementation for image JSON sidecar operations.

## Installation

### From Git Repository

```bash
pip install git+https://github.com/dapperfu/image-sidecar-rust.git#subdirectory=python
```

### Local Development Installation

```bash
cd python
pip install -e .
```

Or from the repository root:

```bash
pip install -e python/
```

### Building from Source

This package uses [maturin](https://github.com/PyO3/maturin) to build the Rust extension.

```bash
# Install maturin if not already installed
pip install maturin

# Build the package
cd python
maturin develop --release --features python
```

## Requirements

- Python >= 3.8
- Rust toolchain (for building from source)
- maturin >= 1.0, < 2.0 (for building from source)

## Features

- **High Performance**: 3-10x faster than pure Python implementations
- **Operation-Agnostic**: Store any dictionary data with any keys
- **Multiple Formats**: Support for JSON, Binary (.bin), and Rkyv (.rkyv) formats
- **Massive Parallelism**: Uses rayon for data parallelism across CPU cores
- **Zero-Copy Operations**: Minimizes memory allocations and copying

## Usage

```python
from image_sidecar_rust import ImageSidecar, OperationType, SidecarFormat

# Create a sidecar instance
sidecar = ImageSidecar(max_workers=16)

# Validate sidecar files
results = sidecar.validate_sidecars("/path/to/directory")

# Get statistics
stats = sidecar.get_statistics("/path/to/directory")

# Create a new sidecar (operation-agnostic - any string is valid)
sidecar_info = sidecar.create_sidecar(
    "/path/to/image.jpg",
    "my_custom_operation",  # Any operation string is valid
    {"key": "value", "data": [1, 2, 3]}  # Any dictionary data
)

# Find all sidecars
sidecars = sidecar.find_sidecars("/path/to/directory")

# Convert between formats
converted = sidecar.convert_directory_format("/path/to/directory", SidecarFormat.BINARY)
```

## Development

See the main repository README for development instructions.

## License

MIT License - see LICENSE file in the repository root for details.

