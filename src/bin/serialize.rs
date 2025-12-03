use arrow::array::{ArrayRef, Int64Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use arrow_ipc::writer::FileWriter;
use std::fs::File;
use std::sync::Arc;

fn create_record_batch(num_columns: usize, num_rows: usize) -> RecordBatch {
    let num_string_cols = num_columns / 2;
    let num_int_cols = num_columns - num_string_cols;

    let mut fields = Vec::new();
    let mut columns: Vec<ArrayRef> = Vec::new();

    // Create string columns
    for i in 0..num_string_cols {
        fields.push(Field::new(
            format!("string_col_{}", i),
            DataType::Utf8,
            false,
        ));
        
        let string_values: Vec<String> = (0..num_rows)
            .map(|j| format!("string_value_{}_{}", i, j))
            .collect();
        let string_array = StringArray::from(string_values);
        columns.push(Arc::new(string_array) as ArrayRef);
    }

    // Create i64 columns
    for i in 0..num_int_cols {
        fields.push(Field::new(
            format!("int_col_{}", i),
            DataType::Int64,
            false,
        ));
        
        let int_values: Vec<i64> = (0..num_rows)
            .map(|j| (i * num_rows + j) as i64)
            .collect();
        let int_array = Int64Array::from(int_values);
        columns.push(Arc::new(int_array) as ArrayRef);
    }

    let schema = Schema::new(fields);
    RecordBatch::try_new(Arc::new(schema), columns).expect("Failed to create RecordBatch")
}

fn serialize_to_ipc(batch: &RecordBatch, file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(file_path)?;
    let mut writer = FileWriter::try_new(file, &batch.schema())?;
    writer.write(batch)?;
    writer.finish()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create assets directory if it doesn't exist
    std::fs::create_dir_all("./assets")?;

    let num_rows = 100000;
    let column_counts = vec![2, 10, 100];

    for num_columns in column_counts {
        println!("Creating RecordBatch with {} columns...", num_columns);
        let batch = create_record_batch(num_columns, num_rows);
        
        let file_path = format!("./assets/record_batch_{}_columns.arrow", num_columns);
        println!("Serializing to {}...", file_path);
        serialize_to_ipc(&batch, &file_path)?;
        println!("Successfully serialized {} columns to {}", num_columns, file_path);
    }

    println!("All record batches serialized successfully!");
    Ok(())
}
