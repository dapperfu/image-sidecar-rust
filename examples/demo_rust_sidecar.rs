/**
 * Demonstration of Rust sidecar usage with dummy images.
 * 
 * This example shows how to use the Rust sidecar implementation
 * with the demo_images directory.
 */

use image_sidecar_rust::{ImageSidecar, SidecarFormat};
use serde_json::json;
use std::path::Path;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Rust Sidecar Demonstration");
    println!("==========================\n");

    let sidecar = ImageSidecar::new(None);
    let demo_dir = Path::new("demo_images");

    if !demo_dir.exists() {
        eprintln!("Error: demo_images directory not found. Run scripts/generate_dummy_jpgs.py first.");
        return Ok(());
    }

    // Example 1: Create a sidecar for an image
    println!("1. Creating sidecar for demo_001.jpg");
    let image_path = demo_dir.join("demo_001.jpg");
    let data = json!({
        "custom_operation": {
            "success": true,
            "result": "example_data",
            "metadata": {
                "processed_at": "2024-12-19T10:30:00Z"
            }
        }
    });

    let sidecar_info = sidecar
        .create_sidecar(&image_path, "custom_operation", data)
        .await?;
    
    println!("   Created sidecar: {:?}", sidecar_info.sidecar_path);
    println!("   Operation: {}", sidecar_info.operation.as_str());
    println!("   Data size: {} bytes", sidecar_info.data_size);
    println!();

    // Example 2: Find all sidecars
    println!("2. Finding all sidecars in demo_images");
    let sidecars = sidecar.find_sidecars(demo_dir).await?;
    println!("   Found {} sidecars", sidecars.len());
    for (i, sc) in sidecars.iter().take(3).enumerate() {
        println!("   {}. {} -> {}", i + 1, 
                 sc.image_path.file_name().unwrap().to_string_lossy(),
                 sc.operation.as_str());
    }
    println!();

    // Example 3: Get statistics
    println!("3. Getting statistics");
    let stats = sidecar.get_statistics(demo_dir).await?;
    println!("   Total images: {}", stats.total_images);
    println!("   Total sidecars: {}", stats.total_sidecars);
    println!("   Coverage: {:.1}%", stats.coverage_percentage);
    println!();

    // Example 4: Validate sidecars
    println!("4. Validating sidecars");
    let validation_results = sidecar.validate_sidecars(demo_dir).await?;
    let valid_count = validation_results.iter().filter(|r| r.is_valid).count();
    println!("   Valid: {}/{}", valid_count, validation_results.len());
    println!();

    // Example 5: Convert format
    println!("5. Converting sidecars to binary format");
    let mut sidecar_mut = ImageSidecar::new(None);
    sidecar_mut.set_default_format(SidecarFormat::Binary);
    
    // Create a few more sidecars in different formats
    for i in 2..=5 {
        let img_path = demo_dir.join(format!("demo_{:03}.jpg", i));
        let data = json!({
            "test_operation": {
                "value": i,
                "data": vec![1, 2, 3]
            }
        });
        let _ = sidecar_mut
            .create_sidecar(&img_path, "test_operation", data)
            .await?;
    }
    
    let converted = sidecar_mut
        .convert_directory_format(demo_dir, SidecarFormat::Binary)
        .await?;
    println!("   Converted {} sidecars to binary format", converted);
    println!();

    println!("✓ Demonstration complete!");

    Ok(())
}

