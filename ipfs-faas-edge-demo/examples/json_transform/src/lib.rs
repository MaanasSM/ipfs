// use serde::{Deserialize, Serialize};
// use std::io::{self, Read, Write};

// #[derive(Deserialize, Serialize)]
// struct InputData {
//     name: String,
//     age: i32,
//     email: String,
// }

// #[derive(Serialize)]
// struct OutputData {
//     full_name: String,
//     age_group: String,
//     contact: String,
//     processed_at: String,
// }

// fn transform_data(input: InputData) -> OutputData {
//     let age_group = match input.age {
//         0..=17 => "minor",
//         18..=64 => "adult", 
//         _ => "senior",
//     };

//     OutputData {
//         full_name: format!("User: {}", input.name),
//         age_group: age_group.to_string(),
//         contact: input.email,
//         // processed_at: chrono::Utc::now().to_rfc3339(),
//         processed_at: "WASM-safe timestamp unavailable".to_string(),
//     }
// }

// #[no_mangle]
// // pub extern "C" fn _start() {
// //     let mut input = String::new();
// //     io::stdin().read_to_string(&mut input).unwrap();
    
// //     let input_data: InputData = serde_json::from_str(&input).unwrap();
// //     let output_data = transform_data(input_data);
    
// //     let output_json = serde_json::to_string_pretty(&output_data).unwrap();
// //     print!("{}", output_json);
// // }

// #[no_mangle]
// pub extern "C" fn _start() {
//     let input = std::fs::read_to_string("sample.json").expect("Failed to read input file");

//     let input_data: InputData = serde_json::from_str(&input).unwrap();
//     let output_data = transform_data(input_data);
    
//     let output_json = serde_json::to_string_pretty(&output_data).unwrap();
//     println!("{}", output_json);
// }


// // For testing without WASI
// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn test_transform() {
//         let input = InputData {
//             name: "John Doe".to_string(),
//             age: 30,
//             email: "john@example.com".to_string(),
//         };
        
//         let output = transform_data(input);
//         assert_eq!(output.full_name, "User: John Doe");
//         assert_eq!(output.age_group, "adult");
//     }
// }


use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};

#[derive(Deserialize, Serialize)]
struct InputData {
    name: String,
    age: i32,
    email: String,
}

#[derive(Serialize)]
struct OutputData {
    full_name: String,
    age_group: String,
    contact: String,
    processed_at: String,
}

fn transform_data(input: InputData) -> OutputData {
    let age_group = match input.age {
        0..=17 => "minor",
        18..=64 => "adult",
        _ => "senior",
    };

    OutputData {
        full_name: format!("User: {}", input.name),
        age_group: age_group.to_string(),
        contact: input.email,
        processed_at: "WASM-safe timestamp unavailable".to_string(),
    }
}

#[no_mangle]
pub extern "C" fn _start() {
    // Print a banner (visible in both local + IPFS runs)
    println!("=== JSON Transform WASM Running ===");

    // Try reading from file inside sandbox
    match fs::read_to_string("sample.json") {
        Ok(input) => {
            let input_data: InputData =
                serde_json::from_str(&input).expect("Invalid JSON format in sample.json");
            let output_data = transform_data(input_data);
            let output_json =
                serde_json::to_string_pretty(&output_data).expect("Serialization failed");
            println!("{}", output_json);
        }
        Err(e) => {
            // Helpful debug output if file isn't visible
            eprintln!("Error: Could not read 'sample.json' → {e}");
            eprintln!("Hint: Run with --dir .:.  to mount current directory.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform() {
        let input = InputData {
            name: "John Doe".to_string(),
            age: 30,
            email: "john@example.com".to_string(),
        };

        let output = transform_data(input);
        assert_eq!(output.full_name, "User: John Doe");
        assert_eq!(output.age_group, "adult");
    }
}
