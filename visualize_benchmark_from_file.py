#!/usr/bin/env python3
import re
import matplotlib.pyplot as plt
from pathlib import Path
import sys

def parse_benchmark_file(file_path):
    """Parse the benchmark file and extract timing data."""
    data = {}
    
    with open(file_path, 'r') as f:
        lines = f.readlines()
    
    for i, line in enumerate(lines):
        # Match benchmark name: record_batch_10_columns/estimate_memory_usage_by_slice
        match = re.search(r'record_batch_(\d+)_columns/(estimate_memory_usage_by_\w+)', line)
        if match:
            columns = int(match.group(1))
            method = match.group(2)
            
            # Look ahead for the time line (should be on next line)
            if i + 1 < len(lines):
                time_line = lines[i + 1]
                # Match time: "time:   [540.07 ns 540.40 ns 540.80 ns]"
                # Format is [min unit1 median unit2 max unit3]
                time_match = re.search(r'time:\s+\[([\d.]+)\s+(\S+)\s+([\d.]+)\s+(\S+)\s+([\d.]+)\s+(\S+)\]', time_line)
                if time_match:
                    # Extract median time (middle value) and its unit
                    median_time = float(time_match.group(3))
                    unit_str = time_match.group(4).strip()
                    
                    # Extract unit (ns, µs, ms)
                    if 'µs' in unit_str or 'us' in unit_str:
                        unit = 'µs'
                    elif 'ms' in unit_str:
                        unit = 'ms'
                    else:
                        unit = 'ns'
                    
                    # Convert to nanoseconds for consistent comparison
                    if unit == 'ns':
                        time_ns = median_time
                    elif unit == 'µs':
                        time_ns = median_time * 1000
                    elif unit == 'ms':
                        time_ns = median_time * 1_000_000
                    else:
                        time_ns = median_time
                    
                    if columns not in data:
                        data[columns] = {}
                    data[columns][method] = time_ns
    
    return data

def create_visualization(data):
    """Create a visualization of the benchmark results."""
    if not data:
        print("No data to visualize")
        return None
    
    # Sort columns
    columns = sorted(data.keys())
    
    # Extract data for plotting
    by_slice_times = []
    by_buffer_times = []
    
    for col in columns:
        by_slice_times.append(data[col].get('estimate_memory_usage_by_slice', 0))
        by_buffer_times.append(data[col].get('estimate_memory_usage_by_buffer', 0))
    
    # Create figure
    fig, ax = plt.subplots(figsize=(12, 8))
    
    x = range(len(columns))
    width = 0.35
    
    bars1 = ax.bar([i - width/2 for i in x], by_slice_times, width, 
                   label='by_slice', color='#2ecc71', alpha=0.8)
    bars2 = ax.bar([i + width/2 for i in x], by_buffer_times, width, 
                   label='by_buffer', color='#e74c3c', alpha=0.8)
    
    ax.set_xlabel('Number of Columns', fontsize=12, fontweight='bold')
    ax.set_ylabel('Time (nanoseconds)', fontsize=12, fontweight='bold')
    ax.set_title('Performance Comparison: by_slice vs by_buffer\nMemory Estimation Methods', 
                 fontsize=14, fontweight='bold')
    ax.set_xticks(x)
    ax.set_xticklabels(columns)
    ax.legend(fontsize=11)
    ax.grid(True, alpha=0.3, axis='y')
    
    # Use log scale for y-axis since by_slice is much slower
    ax.set_yscale('log')
    ax.set_ylabel('Time (nanoseconds) - Log Scale', fontsize=12, fontweight='bold')
    
    # Add value labels on bars
    for bars in [bars1, bars2]:
        for bar in bars:
            height = bar.get_height()
            # Format time nicely
            if height >= 1000:
                label = f'{height/1000:.2f}µs'
            else:
                label = f'{height:.1f}ns'
            ax.text(bar.get_x() + bar.get_width()/2., height,
                   label,
                   ha='center', va='bottom', fontsize=9, rotation=0)
    
    # Add speedup annotation
    for i, col in enumerate(columns):
        if by_slice_times[i] > 0 and by_buffer_times[i] > 0:
            speedup = by_slice_times[i] / by_buffer_times[i]
            ax.text(i, max(by_slice_times[i], by_buffer_times[i]) * 1.5,
                   f'{speedup:.1f}x\nslower',
                   ha='center', va='bottom', fontsize=8, 
                   bbox=dict(boxstyle='round', facecolor='wheat', alpha=0.5))
    
    plt.tight_layout()
    return fig

def main():
    # Create results directory
    results_dir = Path('results')
    results_dir.mkdir(exist_ok=True)
    
    # Read benchmark file
    benchmark_file = results_dir / 'benchmark.txt'
    if not benchmark_file.exists():
        print(f"Error: {benchmark_file} not found")
        sys.exit(1)
    
    # Parse the file
    print(f"Parsing {benchmark_file}...")
    data = parse_benchmark_file(benchmark_file)
    
    if not data:
        print("No data found in benchmark file")
        sys.exit(1)
    
    print(f"Found data for {len(data)} column configurations")
    for cols, methods in data.items():
        print(f"  {cols} columns: {list(methods.keys())}")
    
    # Create visualization
    print("Creating visualization...")
    fig = create_visualization(data)
    
    if fig is None:
        print("Failed to create visualization")
        sys.exit(1)
    
    # Save to SVG
    output_path = results_dir / 'benchmark_performance.svg'
    fig.savefig(output_path, format='svg', bbox_inches='tight', dpi=150)
    print(f"Visualization saved to {output_path}")
    
    plt.close()

if __name__ == '__main__':
    main()
