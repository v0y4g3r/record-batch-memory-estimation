//! Benchmark to compare performance of two memory size estimation methods:
//! 1. `estimate_memory_usage` - Uses `Array::get_buffer_memory_size()`
//! 2. `estimate_memory_usage_by_slice` - Uses `array.to_data().get_slice_memory_size()`
//!
//! Tests record batches with random data types across different column counts
//! to understand the performance characteristics of each method.

use arrow::array::{ArrayRef, Float64Array, Int32Array, Int64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use record_batch_mem_estimation::{estimate_memory_usage, estimate_memory_usage_by_slice};
use rand::Rng;
use std::sync::Arc;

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

fn benchmark_estimation_methods(c: &mut Criterion) {
    let column_counts = vec![10, 20, 50, 100];
    let num_rows = 10_000; // Fixed row count for consistent benchmarking

    for &num_columns in &column_counts {
        let batch = create_record_batch(num_columns, num_rows);
        let batches = vec![batch];

        let mut group = c.benchmark_group(&format!("record_batch_{}_columns", num_columns));
        group.sample_size(100); // Increase sample size for more accurate results

        group.bench_function("estimate_memory_usage_by_slice", |b| {
            b.iter(|| {
                black_box(estimate_memory_usage_by_slice(black_box(&batches)))
            })
        });

        group.bench_function("estimate_memory_usage_by_buffer", |b| {
            b.iter(|| {
                black_box(estimate_memory_usage(black_box(&batches)))
            })
        });

        group.finish();
    }
}

criterion_group!(benches, benchmark_estimation_methods);
criterion_main!(benches);
