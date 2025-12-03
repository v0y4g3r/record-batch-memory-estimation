#!/usr/bin/env python3
import subprocess
import re
import matplotlib.pyplot as plt
import matplotlib.patches as mpatches
from pathlib import Path
import sys

def parse_output(output):
    """Parse the estimate output and extract data."""
    data = []
    
    # Pattern to match: "--- 10 columns × 1000 rows ---"
    # Then extract error rates from the following lines
    lines = output.split('\n')
    i = 0
    while i < len(lines):
        line = lines[i]
        match = re.search(r'--- (\d+) columns × (\d+) rows ---', line)
        if match:
            columns = int(match.group(1))
            rows = int(match.group(2))
            error_slice = None
            error_buffer = None
            
            # Look for error rates in the next few lines
            for j in range(i+1, min(i+10, len(lines))):
                error_slice_match = re.search(r'Estimated memory \(by_slice\):.*\(error: ([\d.]+)%\)', lines[j])
                error_buffer_match = re.search(r'Estimated memory \(by_buffer\):.*\(error: ([\d.]+)%\)', lines[j])
                
                if error_slice_match:
                    error_slice = float(error_slice_match.group(1))
                if error_buffer_match:
                    error_buffer = float(error_buffer_match.group(1))
            
            # Check if we found both error rates
            if error_slice is not None and error_buffer is not None:
                data.append({
                    'columns': columns,
                    'rows': rows,
                    'error_by_slice': error_slice,
                    'error_by_buffer': error_buffer
                })
        
        i += 1
    
    return data

def create_visualization(data):
    """Create a visualization of the estimation errors."""
    if not data:
        print("No data to visualize")
        return
    
    # Create figure with subplots
    fig, axes = plt.subplots(2, 2, figsize=(14, 10))
    fig.suptitle('Memory Estimation Error Comparison: by_slice vs by_buffer', fontsize=16, fontweight='bold')
    
    # Group data by row count
    row_groups = {}
    for item in data:
        rows = item['rows']
        if rows not in row_groups:
            row_groups[rows] = []
        row_groups[rows].append(item)
    
    # Sort row groups
    sorted_rows = sorted(row_groups.keys())
    
    # Create plots for each row count (up to 4 subplots)
    for idx, rows in enumerate(sorted_rows):
        if idx >= 4:  # Only show first 4 row counts
            break
        
        ax = axes[idx // 2, idx % 2]
        group_data = sorted(row_groups[rows], key=lambda x: x['columns'])
        
        columns = [d['columns'] for d in group_data]
        error_slice = [d['error_by_slice'] for d in group_data]
        error_buffer = [d['error_by_buffer'] for d in group_data]
        
        x = range(len(columns))
        width = 0.35
        
        bars1 = ax.bar([i - width/2 for i in x], error_slice, width, label='by_slice', color='#2ecc71', alpha=0.8)
        bars2 = ax.bar([i + width/2 for i in x], error_buffer, width, label='by_buffer', color='#e74c3c', alpha=0.8)
        
        ax.set_xlabel('Number of Columns', fontsize=10)
        ax.set_ylabel('Error Rate (%)', fontsize=10)
        ax.set_title(f'{rows:,} rows', fontsize=12, fontweight='bold')
        ax.set_xticks(x)
        ax.set_xticklabels(columns)
        ax.legend(loc='upper left')
        ax.grid(True, alpha=0.3, axis='y')
        
        # Use log scale for y-axis if errors are very high
        if max(max(error_slice), max(error_buffer)) > 100:
            ax.set_yscale('log')
            ax.set_ylabel('Error Rate (%) - Log Scale', fontsize=10)
        
        # Add value labels on bars (for by_slice only, as it's usually much smaller)
        for bar in bars1:
            height = bar.get_height()
            if height > 0:
                ax.text(bar.get_x() + bar.get_width()/2., height,
                       f'{height:.1f}%',
                       ha='center', va='bottom', fontsize=8)
    
    plt.tight_layout()
    return fig

def main():
    # Create results directory
    results_dir = Path('results')
    results_dir.mkdir(exist_ok=True)
    
    # Run the estimate command
    print("Running estimate command...")
    cmd = [
        'bash', '-c',
        "LD_PRELOAD=/usr/lib/x86_64-linux-gnu/libjemalloc.so MALLOC_CONF='dirty_decay_ms:0,muzzy_decay_ms:0,retain:false' ./target/release/estimate"
    ]
    
    try:
        result = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            cwd=Path.cwd()
        )
        output = result.stdout + result.stderr
    except Exception as e:
        print(f"Error running command: {e}")
        sys.exit(1)
    
    # Parse the output
    print("Parsing output...")
    data = parse_output(output)
    
    if not data:
        print("No data found in output. Output was:")
        print(output[:500])
        sys.exit(1)
    
    print(f"Found {len(data)} data points")
    
    # Create visualization
    print("Creating visualization...")
    fig = create_visualization(data)
    
    # Save to SVG
    output_path = results_dir / 'estimation_error.svg'
    fig.savefig(output_path, format='svg', bbox_inches='tight', dpi=150)
    print(f"Visualization saved to {output_path}")
    
    plt.close()

if __name__ == '__main__':
    main()
