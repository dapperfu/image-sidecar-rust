/**
 * This code written by Claude Sonnet 4 (claude-3-5-sonnet-20241022)
 * Generated via Cursor IDE (cursor.sh) with AI assistance
 * Model: Anthropic Claude 3.5 Sonnet
 * Generation timestamp: 2024-12-19T13:00:00Z
 * Context: Comprehensive benchmark suite for sidecar format performance
 *
 * Technical details:
 * - LLM: Claude 3.5 Sonnet (2024-10-22)
 * - IDE: Cursor (cursor.sh)
 * - Generation method: AI-assisted pair programming
 * - Code style: Rust idiomatic with comprehensive error handling
 * - Dependencies: criterion, tokio, rayon, tempfile
 */
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use image_sidecar_rust::sidecar::formats::{FormatManager, SidecarFormat as Format};
use image_sidecar_rust::{ImageSidecar, SidecarFormat};
use serde_json::json;
use std::fs;
use tempfile::TempDir;

/// Create synthetic test data for benchmarks
fn create_test_sidecar_data(temp_dir: &TempDir, count: usize) -> std::path::PathBuf {
    let sidecar_dir = temp_dir.path().join("sidecars");
    fs::create_dir_all(&sidecar_dir).unwrap();

    for i in 0..count {
        let image_path = temp_dir.path().join(format!("image_{:04}.jpg", i));
        fs::write(&image_path, b"fake image data").unwrap();

        // Create sidecar with synthetic data (operation-agnostic)
        let sidecar_data = json!({
            "sidecar_info": {
                "operation_type": format!("test_operation_{}", i % 5),
                "created_at": "2024-12-19T10:30:00Z",
                "image_path": image_path.to_string_lossy()
            },
            "data": {
                "test_key": format!("value_{}", i),
                "numbers": (0..100).collect::<Vec<u32>>(),
                "nested": {
                    "level1": {
                        "level2": vec![1, 2, 3, 4, 5]
                    }
                }
            }
        });

        let sidecar_path = image_path.with_extension("json");
        fs::write(
            &sidecar_path,
            serde_json::to_string_pretty(&sidecar_data).unwrap(),
        )
        .unwrap();
    }

    temp_dir.path().to_path_buf()
}

/// Benchmark conversion performance between formats
fn benchmark_conversion_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("conversion_performance");

    // Benchmark JSON to Binary conversion
    group.bench_function("json_to_binary", |b| {
        let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 50);
        let rt = tokio::runtime::Runtime::new().unwrap();
        b.iter(|| {
            rt.block_on(async {
                let sidecar = ImageSidecar::new(None);
                let result = sidecar
                    .convert_directory_format(black_box(&test_dir), SidecarFormat::Binary)
                    .await;
                black_box(result)
            })
        })
    });

    // Benchmark JSON to Rkyv conversion
    group.bench_function("json_to_rkyv", |b| {
        let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 50);
        let rt = tokio::runtime::Runtime::new().unwrap();
        b.iter(|| {
            rt.block_on(async {
                let sidecar = ImageSidecar::new(None);
                let result = sidecar
                    .convert_directory_format(black_box(&test_dir), SidecarFormat::Rkyv)
                    .await;
                black_box(result)
            })
        })
    });

    group.finish();
}

/// Benchmark reading performance for different formats
fn benchmark_reading_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("reading_performance");

    // Benchmark JSON reading
    group.bench_function("read_json", |b| {
        let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 100);
        let rt = tokio::runtime::Runtime::new().unwrap();
        b.iter(|| {
            rt.block_on(async {
                let sidecar = ImageSidecar::new(Some(16));
                let result = sidecar.validate_sidecars(black_box(&test_dir)).await;
                black_box(result)
            })
        })
    });

    // Benchmark Binary reading (after conversion)
    group.bench_function("read_binary", |b| {
        let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 100);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let sidecar = ImageSidecar::new(None);
        // Convert to binary first
        rt.block_on(async {
            let _ = sidecar
                .convert_directory_format(&test_dir, SidecarFormat::Binary)
                .await;
        });

        b.iter(|| {
            rt.block_on(async {
                let sidecar = ImageSidecar::new(Some(16));
                let result = sidecar.validate_sidecars(black_box(&test_dir)).await;
                black_box(result)
            })
        })
    });

    group.finish();
}

/// Benchmark parallel processing with different worker counts
fn benchmark_parallel_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("parallel_processing");

    let worker_counts = vec![1, 2, 4, 8, 16, 32];

    for workers in worker_counts {
        group.bench_with_input(
            BenchmarkId::new("validation", workers),
            &workers,
            |b, &workers| {
                let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 200);
                let rt = tokio::runtime::Runtime::new().unwrap();
                b.iter(|| {
                    rt.block_on(async {
                        let sidecar = ImageSidecar::new(Some(workers));
                        let result = sidecar.validate_sidecars(black_box(&test_dir)).await;
                        black_box(result)
                    })
                })
            },
        );
    }

    group.finish();
}

/// Benchmark file size analysis
fn benchmark_file_size_analysis(c: &mut Criterion) {
    let mut group = c.benchmark_group("file_size_analysis");

    // Benchmark format statistics
    group.bench_function("format_statistics", |b| {
        let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 100);
        let rt = tokio::runtime::Runtime::new().unwrap();
        b.iter(|| {
            rt.block_on(async {
                let sidecar = ImageSidecar::new(None);
                let result = sidecar.get_format_statistics(black_box(&test_dir)).await;
                black_box(result)
            })
        })
    });

    // Benchmark general statistics
    group.bench_function("general_statistics", |b| {
        let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 100);
        let rt = tokio::runtime::Runtime::new().unwrap();
        b.iter(|| {
            rt.block_on(async {
                let sidecar = ImageSidecar::new(None);
                let result = sidecar.get_statistics(black_box(&test_dir)).await;
                black_box(result)
            })
        })
    });

    group.finish();
}

/// Benchmark serialization/deserialization performance
fn benchmark_serialization_performance(c: &mut Criterion) {
    use serde_json::json;

    let mut group = c.benchmark_group("serialization_performance");

    // Create sample data (operation-agnostic)
    let sample_data = json!({
        "sidecar_info": {
            "operation_type": "test_operation",
            "created_at": "2024-12-19T10:30:00Z",
            "image_path": "/path/to/image.jpg"
        },
        "data": {
            "test_key": "test_value",
            "numbers": (0..1000).collect::<Vec<u32>>(),
            "nested": {
                "level1": {
                    "level2": {
                        "array": vec![1, 2, 3, 4, 5],
                        "string": "test string"
                    }
                }
            }
        }
    });

    let format_manager = FormatManager::new();

    // Benchmark JSON serialization
    group.bench_function("json_serialize", |b| {
        b.iter(|| {
            let serializer = format_manager.get_serializer(Format::Json);
            let result = serializer.serialize(black_box(&sample_data));
            black_box(result)
        })
    });

    // Benchmark JSON deserialization
    group.bench_function("json_deserialize", |b| {
        let serializer = format_manager.get_serializer(Format::Json);
        let json_bytes = serializer.serialize(&sample_data).unwrap();

        b.iter(|| {
            let result = serializer.deserialize(black_box(&json_bytes));
            black_box(result)
        })
    });

    // Benchmark Binary serialization
    group.bench_function("binary_serialize", |b| {
        b.iter(|| {
            let serializer = format_manager.get_serializer(Format::Binary);
            let result = serializer.serialize(black_box(&sample_data));
            black_box(result)
        })
    });

    // Benchmark Binary deserialization
    group.bench_function("binary_deserialize", |b| {
        let serializer = format_manager.get_serializer(Format::Binary);
        let binary_bytes = serializer.serialize(&sample_data).unwrap();

        b.iter(|| {
            let result = serializer.deserialize(black_box(&binary_bytes));
            black_box(result)
        })
    });

    group.finish();
}

/// Benchmark memory usage and allocation patterns
fn benchmark_memory_usage(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_usage");

    // Benchmark with different worker counts to see memory scaling
    let worker_counts = vec![1, 4, 16];

    for workers in worker_counts {
        group.bench_with_input(
            BenchmarkId::new("memory_scaling", workers),
            &workers,
            |b, &workers| {
                let test_dir = create_test_sidecar_data(&TempDir::new().unwrap(), 100);
                let rt = tokio::runtime::Runtime::new().unwrap();
                b.iter(|| {
                    rt.block_on(async {
                        let sidecar = ImageSidecar::new(Some(workers));
                        let result = sidecar.validate_sidecars(black_box(&test_dir)).await;
                        black_box(result)
                    })
                })
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    benchmark_conversion_performance,
    benchmark_reading_performance,
    benchmark_parallel_processing,
    benchmark_file_size_analysis,
    benchmark_serialization_performance,
    benchmark_memory_usage
);
criterion_main!(benches);
