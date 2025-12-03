use arrow::record_batch::RecordBatch;

/// Estimate memory usage using `get_slice_memory_size()` method.
/// 
/// This method converts arrays to ArrayData and uses `get_slice_memory_size()`
/// to estimate memory usage. It includes overhead for array structures,
/// schema, and RecordBatch metadata.
pub fn estimate_memory_usage_by_slice(batches: &[RecordBatch]) -> usize {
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

/// Estimate memory usage using `get_buffer_memory_size()` method.
/// 
/// This method uses Arrow's built-in `get_buffer_memory_size()` which includes
/// all buffers: data, null bitmaps, offsets (for variable-length types).
/// It also includes overhead for array structures, schema, and RecordBatch metadata.
pub fn estimate_memory_usage(batches: &[RecordBatch]) -> usize {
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
