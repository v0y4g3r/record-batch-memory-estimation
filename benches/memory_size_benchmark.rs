//! Benchmark to compare performance of two memory size calculation methods:
//! 1. `Array::get_buffer_memory_size()` - Direct method on Array trait
//! 2. `array.to_data().get_slice_memory_size().unwrap()` - Via ArrayData conversion
//!
//! Tests both Int64 and String (Utf8) arrays across various sizes to understand
//! the performance characteristics of each method.

use arrow::array::{ArrayRef, Int64Array, StringArray};
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::sync::Arc;

fn create_int64_array(size: usize) -> ArrayRef {
    let values: Vec<i64> = (0..size).map(|i| i as i64).collect();
    Arc::new(Int64Array::from(values)) as ArrayRef
}

fn create_string_array(size: usize) -> ArrayRef {
    let values: Vec<String> = (0..size)
        .map(|i| format!("string_value_{}_with_some_padding", i))
        .collect();
    Arc::new(StringArray::from(values)) as ArrayRef
}

fn benchmark_comparison_int64(c: &mut Criterion) {
    let sizes = vec![100, 1_000, 10_000, 100_000, 1_000_000];

    for size in sizes {
        let array = create_int64_array(size);

        let mut group = c.benchmark_group(&format!("comparison_int64_{}", size));

        group.bench_function("get_buffer_memory_size", |b| {
            b.iter(|| black_box(array.get_buffer_memory_size()))
        });

        group.bench_function("get_slice_memory_size", |b| {
            b.iter(|| black_box(array.to_data().get_slice_memory_size().unwrap()))
        });

        group.finish();
    }
}

fn benchmark_comparison_string(c: &mut Criterion) {
    let sizes = vec![100, 1_000, 10_000, 100_000];

    for size in sizes {
        let array = create_string_array(size);

        let mut group = c.benchmark_group(&format!("comparison_string_{}", size));

        group.bench_function("get_buffer_memory_size", |b| {
            b.iter(|| black_box(array.get_buffer_memory_size()))
        });

        group.bench_function("get_slice_memory_size", |b| {
            b.iter(|| black_box(array.to_data().get_slice_memory_size().unwrap()))
        });

        group.finish();
    }
}

criterion_group!(
    benches,
    benchmark_comparison_int64,
    benchmark_comparison_string
);
criterion_main!(benches);
