# Record Batch Memory Estimation

A Rust project for evaluating and comparing different methods of estimating memory usage for Apache Arrow Record Batches. This project generates test data, measures real-world memory consumption, and compares two estimation approaches to determine which provides more accurate memory predictions.

## Benchmark Results & Conclusions

**Key findings**: The `by_slice` method (`get_slice_memory_size()`) provides highly accurate estimates with error rates typically **1-3%**, making it the preferred choice when accuracy is critical. However, it is **40-50x slower** than the `by_buffer` method (`get_buffer_memory_size()`), which is much faster but significantly overestimates memory usage with error rates often exceeding **1000%+** (up to 12,000%+ for large column counts). This demonstrates a clear accuracy-performance trade-off: use `by_slice` when precision matters, and `by_buffer` when speed is the priority and overestimation is acceptable.

### Accuracy Comparison

The following chart shows error rates across different row/column combinations, clearly demonstrating the superior accuracy of the `by_slice` method:

![Estimation Error Comparison](results/estimation_error.svg)

**Summary**: The `by_slice` method consistently provides accurate estimates with error rates between 1-3% across all tested configurations (10-100 columns, 1k-100k rows). In contrast, the `by_buffer` method significantly overestimates memory usage, with error rates ranging from 800% to over 12,000%, making it unreliable for accurate memory planning.

### Performance Comparison

While `by_slice` is more accurate, `by_buffer` is significantly faster. The performance benchmark results show:

![Performance Benchmark](results/benchmark_performance.svg)

**Summary**: Performance benchmarks reveal that `by_buffer` is **40-50x faster** than `by_slice`:
- **10 columns**: `by_buffer` ~13.7ns vs `by_slice` ~540ns (40x faster)
- **20 columns**: `by_buffer` ~22.7ns vs `by_slice` ~1.06µs (47x faster)
- **50 columns**: `by_buffer` ~62.2ns vs `by_slice` ~2.63µs (42x faster)
- **100 columns**: `by_buffer` ~112.9ns vs `by_slice` ~5.30µs (47x faster)

### Recommendations

- **Use `by_slice`** when:
  - Accurate memory estimation is critical
  - Memory planning and resource allocation depend on precise estimates
  - Performance overhead is acceptable (microseconds per estimation)

- **Use `by_buffer`** when:
  - Speed is the primary concern
  - Overestimation is acceptable (e.g., for conservative memory limits)
  - Rough estimates are sufficient for the use case

## Overview

This project implements and compares two memory estimation methods for Arrow Record Batches:

1. **`estimate_memory_usage_by_slice`**: Uses `get_slice_memory_size()` via ArrayData conversion
2. **`estimate_memory_usage`**: Uses Arrow's built-in `get_buffer_memory_size()` method

The project generates test data with various configurations, measures actual memory usage using RSS (Resident Set Size), and calculates error rates to determine which method provides more accurate estimates.

## Features

- **Comprehensive Testing**: Tests multiple combinations of column counts (10, 20, 50, 100) and row counts (1k, 10k, 50k, 100k)
- **Random Data Generation**: Creates record batches with randomly selected data types (Int32, Int64, Float64, Utf8)
- **Real-World Memory Measurement**: Uses RSS from `/proc/{pid}/smaps` to measure actual memory consumption
- **Statistical Accuracy**: Reads each batch 100 times and averages results for more reliable measurements
- **Visualization**: Generates SVG charts comparing error rates and performance between estimation methods
- **Jemalloc Integration**: Supports jemalloc for more accurate memory tracking

## Requirements

- Rust (edition 2021)
- Python 3 with matplotlib (for visualization)
- jemalloc (optional, for accurate memory measurements)

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd record-batch-mem-estimation
```

2. Build the project:
```bash
cargo build --release
```

3. Install Python dependencies (for visualization):
```bash
pip install matplotlib
```

## Usage

### Running Memory Estimation Tests

The main binary `estimate` generates test data, serializes it, reads it back, and compares estimation methods:

```bash
# Standard run
cargo run --release --bin estimate

# With jemalloc for accurate memory tracking
LD_PRELOAD=/usr/lib/x86_64-linux-gnu/libjemalloc.so \
MALLOC_CONF='dirty_decay_ms:0,muzzy_decay_ms:0,retain:false' \
./target/release/estimate
```

### Generating Visualizations

After running the estimate command, generate visualization charts:

```bash
# Generate accuracy comparison chart
python3 visualize_results.py

# Generate performance benchmark chart from saved results
python3 visualize_benchmark_from_file.py
```

This will generate:
1. `results/estimation_error.svg` - Accuracy comparison chart
2. `results/benchmark_performance.svg` - Performance comparison chart

### Running Performance Benchmarks

Run the performance benchmarks to measure execution time:

```bash
cargo bench --bench memory_size_benchmark
```

To save benchmark results for visualization:

```bash
cargo bench --bench memory_size_benchmark > results/benchmark.txt
python3 visualize_benchmark_from_file.py
```

### Standalone Serialization

The `serialize` binary can be used to generate and serialize record batches:

```bash
cargo run --release --bin serialize
```

## Project Structure

```
record-batch-mem-estimation/
├── src/
│   ├── lib.rs                    # Shared estimation functions
│   ├── bin/
│   │   ├── estimate.rs          # Main estimation and comparison tool
│   │   └── serialize.rs         # Standalone serialization tool
│   └── main.rs
├── benches/
│   └── memory_size_benchmark.rs  # Performance benchmarks
├── results/
│   ├── estimation_error.svg      # Accuracy comparison visualization
│   ├── benchmark_performance.svg # Performance comparison visualization
│   └── benchmark.txt             # Saved benchmark results
├── assets/                       # Generated Arrow IPC files
├── visualize_results.py          # Python script for accuracy visualization
├── visualize_benchmark_from_file.py  # Python script for performance visualization
├── Cargo.toml
└── README.md
```

## How It Works

### Phase 1: Generation and Serialization

1. Generates record batches with random data types for each column
2. Creates combinations of:
   - **Columns**: 10, 20, 50, 100
   - **Rows**: 1,000, 10,000, 50,000, 100,000
3. Serializes each batch to Arrow IPC format in the `assets/` directory

### Phase 2: Reading, Estimation, and Comparison

For each serialized batch:

1. **Warmup**: Reads the batch once to warm up caches
2. **Measurement**: Reads the batch 100 times and measures total RSS increase
3. **Averaging**: Calculates average memory usage per read
4. **Estimation**: Applies both estimation methods
5. **Comparison**: Calculates error rates against real-world usage

### Estimation Methods

#### Method 1: `estimate_memory_usage_by_slice`
- Uses `array.to_data().get_slice_memory_size()`
- Includes array overhead (~100 bytes per array)
- Includes schema and RecordBatch overhead
- **Result**: Highly accurate (1-3% error) but slower

#### Method 2: `estimate_memory_usage`
- Uses `array.get_buffer_memory_size()`
- Includes all buffers (data, null bitmaps, offsets)
- Includes array, schema, and RecordBatch overhead
- **Result**: Fast (40-50x faster) but overestimates significantly (1000%+ error)

## Key Findings

1. **Accuracy**: `get_slice_memory_size()` provides much more accurate memory estimates than `get_buffer_memory_size()`
2. **Performance**: `get_buffer_memory_size()` is 40-50x faster but at the cost of accuracy
3. **Scalability**: Error rates remain consistent across different data sizes for the `by_slice` method
4. **Overestimation**: The `by_buffer` method consistently overestimates, especially for variable-length types (strings)
5. **Real-World Validation**: RSS measurements confirm that `by_slice` closely matches actual memory consumption

## License

[Add your license here]

## Contributing

[Add contribution guidelines here]
