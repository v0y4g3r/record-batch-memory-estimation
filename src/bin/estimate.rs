use arrow::array::{ArrayRef, Float64Array, Int32Array, Int64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use arrow_ipc::reader::FileReader;
use arrow_ipc::writer::FileWriter;
use rand::Rng;
use std::fs::File;
use std::io::BufReader;
use std::process;
use std::sync::Arc;

fn estimate_memory_usage_by_slice(batches: &[RecordBatch]) -> usize {
    let mut total_bytes = 0;

    for batch in batches {
        for column in batch.columns() {
            let array = column.as_ref();
            total_bytes += array.to_data().get_slice_memory_size().unwrap();

            // Add overhead for the array structure itself (metadata, vtable, etc.)
            // Rough estimate: ~100 bytes per array for the Array struct overhead
            total_bytes += 100;
        }
    }

    // Add schema overhead (field names, types, metadata)
    total_bytes += batches[0].schema().fields().len() * 64;
    // Add RecordBatch structure overhead
    total_bytes += 128;
    total_bytes
}

fn estimate_memory_usage(batches: &[RecordBatch]) -> usize {
    let mut total_bytes = 0;

    for batch in batches {
        for column in batch.columns() {
            let array = column.as_ref();
            // Use Arrow's built-in buffer memory size calculation
            // This includes all buffers: data, null bitmaps, offsets (for variable-length types)
            total_bytes += array.get_buffer_memory_size();

            // Add overhead for the array structure itself (metadata, vtable, etc.)
            // Rough estimate: ~100 bytes per array for the Array struct overhead
            total_bytes += 100;
        }
    }

    // Add schema overhead (field names, types, metadata)
    total_bytes += batches[0].schema().fields().len() * 64;

    // Add RecordBatch structure overhead
    total_bytes += 128;

    total_bytes
}

fn create_record_batch(num_columns: usize, num_rows: usize) -> RecordBatch {
    let mut rng = rand::thread_rng();
    let mut fields = Vec::new();
    let mut columns: Vec<ArrayRef> = Vec::new();

    // Define data types to randomly choose from
    let data_types = vec![
        DataType::Int32,
        DataType::Int64,
        DataType::Float64,
        DataType::Utf8,
    ];

    for i in 0..num_columns {
        // Randomly select a data type
        let data_type = data_types[rng.gen_range(0..data_types.len())].clone();

        let field_name = format!("col_{}_{:?}", i, data_type);
        fields.push(Field::new(field_name, data_type.clone(), false));

        // Generate data based on the selected type
        match data_type {
            DataType::Int32 => {
                let values: Vec<i32> = (0..num_rows)
                    .map(|_| rng.gen_range(-1_000_000..1_000_000))
                    .collect();
                columns.push(Arc::new(Int32Array::from(values)) as ArrayRef);
            }
            DataType::Int64 => {
                let values: Vec<i64> = (0..num_rows)
                    .map(|_| rng.gen_range(-1_000_000_000..1_000_000_000))
                    .collect();
                columns.push(Arc::new(Int64Array::from(values)) as ArrayRef);
            }
            DataType::Float64 => {
                let values: Vec<f64> = (0..num_rows)
                    .map(|_| rng.gen_range(-1000.0..1000.0))
                    .collect();
                columns.push(Arc::new(Float64Array::from(values)) as ArrayRef);
            }
            DataType::Utf8 => {
                let values: Vec<String> = (0..num_rows)
                    .map(|j| format!("string_value_{}_{}", i, j))
                    .collect();
                columns.push(Arc::new(StringArray::from(values)) as ArrayRef);
            }
            _ => panic!("Unsupported data type"),
        }
    }

    let schema = Schema::new(fields);
    RecordBatch::try_new(Arc::new(schema), columns).expect("Failed to create RecordBatch")
}

fn serialize_to_ipc(
    batch: &RecordBatch,
    file_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(file_path)?;
    let mut writer = FileWriter::try_new(file, &batch.schema())?;
    writer.write(batch)?;
    writer.finish()?;
    Ok(())
}

fn read_record_batch(file_path: &str) -> Result<Vec<RecordBatch>, Box<dyn std::error::Error>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut file_reader = FileReader::try_new(reader, None)?;

    // Read the first (and likely only) batch
    let mut batches = vec![];
    if let Some(batch_result) = file_reader.next() {
        batches.push(batch_result.unwrap());
    } else {
        return Err("No record batch found in file".into());
    }
    Ok(batches)
}

fn get_rss_from_smaps() -> Result<usize, Box<dyn std::error::Error>> {
    let pid = process::id();
    let smaps_path = format!("/proc/{}/smaps", pid);

    let content = std::fs::read_to_string(&smaps_path)?;

    let mut total_rss = 0usize;

    for line in content.lines() {
        if line.starts_with("Rss:") {
            if let Some(value) = line.split_whitespace().nth(1) {
                if let Ok(kb) = value.parse::<usize>() {
                    total_rss += kb;
                }
            }
        }
    }

    // Convert from KB to bytes
    Ok(total_rss * 1024)
}

fn format_bytes(bytes: usize) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if bytes >= 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.2} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} bytes", bytes)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create assets directory if it doesn't exist
    std::fs::create_dir_all("./assets")?;

    let column_counts = vec![10, 20, 50, 100];
    let row_counts = vec![1_000, 10_000, 50_000, 100_000];

    // ===== Phase 1: Generate and Serialize =====
    println!("\n=== Phase 1: Generating and Serializing Record Batches ===\n");

    let mut file_paths = Vec::new();

    for &num_columns in &column_counts {
        for &num_rows in &row_counts {
            let batch = create_record_batch(num_columns, num_rows);
            // Serialize to file
            let file_name = format!("record_batch_{}cols_{}rows.arrow", num_columns, num_rows);
            let file_path = format!("./assets/{}", file_name);
            serialize_to_ipc(&batch, &file_path)?;
            file_paths.push((file_path, num_columns, num_rows));
        }
    }

    println!("All batches serialized successfully!\n");

    // ===== Phase 2: Read, Estimate, and Compare =====
    println!("=== Phase 2: Reading, Estimating, and Comparing ===\n");

    for (file_path, num_columns, num_rows) in &file_paths {
        println!("--- {} columns × {} rows ---", num_columns, num_rows);

        // Warmup: Read once before measuring
        let _ = read_record_batch(file_path)?;

        // Read the batch 10 times and measure total memory increase
        let base_rss = get_rss_from_smaps()?;

        let mut total_batches = vec![];
        for _ in 0..100 {
            let batches = read_record_batch(file_path)?;
            total_batches.push(batches);
        }

        // Measure RSS after all 10 reads
        let final_rss = get_rss_from_smaps()?;
        let total_rss_increase = final_rss.saturating_sub(base_rss);
        let avg_rss = total_rss_increase / 100;

        // Estimate using both methods (using batches from first read)
        let batches = total_batches.first().unwrap();
        let estimated_by_slice = estimate_memory_usage_by_slice(&batches);
        let estimated_by_buffer = estimate_memory_usage(&batches);

        // Calculate error rates against average real-world memory usage
        let error_by_slice = if avg_rss > 0 {
            ((estimated_by_slice as f64 - avg_rss as f64).abs() / avg_rss as f64) * 100.0
        } else {
            0.0
        };
        let error_by_buffer = if avg_rss > 0 {
            ((estimated_by_buffer as f64 - avg_rss as f64).abs() / avg_rss as f64) * 100.0
        } else {
            0.0
        };

        println!("  Real-world memory usage (RSS): {}", format_bytes(avg_rss));
        println!(
            "  Estimated memory (by_slice):   {} (error: {:.2}%)",
            format_bytes(estimated_by_slice),
            error_by_slice
        );
        println!(
            "  Estimated memory (by_buffer):  {} (error: {:.2}%)",
            format_bytes(estimated_by_buffer),
            error_by_buffer
        );

        println!();
    }

    println!("All tests completed successfully!");
    Ok(())
}
