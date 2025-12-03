use arrow::record_batch::RecordBatch;
use arrow_ipc::reader::FileReader;
use std::fs::File;
use std::io::BufReader;
use std::process;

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

fn read_record_batch(file_path: &str) -> Result<Vec<RecordBatch>, Box<dyn std::error::Error>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut file_reader = FileReader::try_new(reader, None)?;

    // Read the first (and likely only) batch
    let mut batches = vec![];
    if let Some(batch_result) = file_reader.next() {
        batches.push(batch_result.unwrap());
    } else {
        return Err("No record batch found in file".into())
    }
    Ok(batches)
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
    let assets_dir = "./assets";

    println!();

    let files = vec![
        "record_batch_2_columns.arrow",
        "record_batch_10_columns.arrow",
        "record_batch_100_columns.arrow",
    ];

    // Load each batch and measure RSS incrementally
    let mut batch_actual_memory = Vec::new();

    for file_name in &files {
        let file_path = format!("{}/{}", assets_dir, file_name);
        let base_rss = get_rss_from_smaps()?;
        let _batch = read_record_batch(&file_path)?;
        let current_rss = get_rss_from_smaps()?;
        let rss_increase = current_rss.saturating_sub(base_rss);
        batch_actual_memory.push(rss_increase);
    }

    for file_name in &files {
        let file_path = format!("{}/{}", assets_dir, file_name);
        println!("Reading {}...", file_path);
        let base_rss = get_rss_from_smaps()?;
        let batches = read_record_batch(&file_path)?;

        // Read RSS after loading this batch
        let current_rss = get_rss_from_smaps()?;
        let rss_increase = current_rss.saturating_sub(base_rss);
        batch_actual_memory.push(rss_increase);

        let estimated_memory = estimate_memory_usage_by_slice(&batches);
        println!("  Estimated memory: {}", format_bytes(estimated_memory));
        println!("  Actual RSS increase: {}", format_bytes(rss_increase));
    }

    Ok(())
}
