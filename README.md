# Record Batch Memory Estimation

A Rust project for evaluating and comparing different methods of estimating memory usage for Apache Arrow Record Batches. This project generates test data, measures real-world memory consumption, and compares two estimation approaches to determine which provides more accurate memory predictions.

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
- **Visualization**: Generates SVG charts comparing error rates between estimation methods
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
python3 visualize_results.py
```

This will:
1. Run the estimate command with jemalloc settings
2. Parse the output to extract error rates
3. Generate an SVG chart at `results/estimation_error.svg`

### Standalone Serialization

The `serialize` binary can be used to generate and serialize record batches:

```bash
cargo run --release --bin serialize
```

## Project Structure

```
record-batch-mem-estimation/
├── src/
│   ├── bin/
│   │   ├── estimate.rs      # Main estimation and comparison tool
│   │   └── serialize.rs     # Standalone serialization tool
│   └── main.rs
├── benches/
│   └── memory_size_benchmark.rs  # Performance benchmarks
├── results/
│   └── estimation_error.svg     # Generated visualization
├── assets/                       # Generated Arrow IPC files
├── visualize_results.py          # Python visualization script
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

#### Method 2: `estimate_memory_usage`
- Uses `array.get_buffer_memory_size()`
- Includes all buffers (data, null bitmaps, offsets)
- Includes array, schema, and RecordBatch overhead

## Results

Based on extensive testing, the project demonstrates that:

- **`by_slice` method** provides highly accurate estimates with error rates typically **1-3%**
- **`by_buffer` method** significantly overestimates memory usage with error rates often **1000%+** (up to 12,000%+ for large column counts)

The visualization chart shows error rates across different row/column combinations, clearly demonstrating the superior accuracy of the `by_slice` method.

## Key Findings

1. **Accuracy**: `get_slice_memory_size()` provides much more accurate memory estimates than `get_buffer_memory_size()`
2. **Scalability**: Error rates remain consistent across different data sizes for the `by_slice` method
3. **Overestimation**: The `by_buffer` method consistently overestimates, especially for variable-length types (strings)
4. **Real-World Validation**: RSS measurements confirm that `by_slice` closely matches actual memory consumption

## Benchmarks

Performance benchmarks comparing the two methods are available:

```bash
cargo bench
```

## License

[Add your license here]

## Contributing

[Add contribution guidelines here]
