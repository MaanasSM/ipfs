// use clap::{Parser, Subcommand};
// use reqwest::Client;
// use serde::{Deserialize, Serialize};
// use std::fs;
// use std::path::Path;
// use anyhow::{Result, anyhow};

// #[derive(Parser)]
// #[command(name = "deff")]
// #[command(about = "IPFS FaaS CLI tool")]
// struct Cli {
//     #[command(subcommand)]
//     command: Commands,
// }

// #[derive(Subcommand)]
// enum Commands {
//     /// Deploy a WASM function to IPFS
//     Deploy {
//         /// Path to the WASM file
//         wasm_path: String,
//     },
//     /// Invoke a function
//     Invoke {
//         /// Function CID
//         func_cid: String,
//         /// Input CID
//         input_cid: String,
//     },
//     /// Check status
//     Status,
// }

// #[derive(Serialize, Deserialize)]
// struct FunctionCall {
//     func_cid: String,
//     input_cid: String,
//     price: i32,
// }

// #[derive(Serialize, Deserialize)]
// struct InvokeResponse {
//     call_id: String,
//     status: String,
// }

// struct IpfsClient {
//     client: Client,
//     base_url: String,
// }

// impl IpfsClient {
//     fn new() -> Self {
//         Self {
//             client: Client::new(),
//             base_url: "http://localhost:5001".to_string(),
//         }
//     }

//     async fn add_file(&self, file_path: &str) -> Result<String> {
//         let file_content = fs::read(file_path)?;
        
//         let form = reqwest::multipart::Form::new()
//             .part("file", reqwest::multipart::Part::bytes(file_content)
//                 .file_name(Path::new(file_path).file_name().unwrap().to_str().unwrap()));

//         let response = self.client
//             .post(&format!("{}/api/v0/add", self.base_url))
//             .multipart(form)
//             .send()
//             .await?;

//         let text = response.text().await?;
        
//         // Parse IPFS response (simplified)
//         if let Some(hash_start) = text.find("\"Hash\":\"") {
//             let hash_start = hash_start + 8;
//             if let Some(hash_end) = text[hash_start..].find("\"") {
//                 return Ok(text[hash_start..hash_start + hash_end].to_string());
//             }
//         }
        
//         Err(anyhow!("Failed to parse IPFS response"))
//     }
// }

// struct SchedulerClient {
//     client: Client,
//     base_url: String,
// }

// impl SchedulerClient {
//     fn new() -> Self {
//         Self {
//             client: Client::new(),
//             base_url: "http://localhost:8080".to_string(),
//         }
//     }

//     async fn invoke(&self, func_cid: &str, input_cid: &str) -> Result<InvokeResponse> {
//         let call = FunctionCall {
//             func_cid: func_cid.to_string(),
//             input_cid: input_cid.to_string(),
//             price: 10,
//         };

//         let response = self.client
//             .post(&format!("{}/invoke", self.base_url))
//             .json(&call)
//             .send()
//             .await?;

//         if response.status().is_success() {
//             let result: InvokeResponse = response.json().await?;
//             Ok(result)
//         } else {
//             Err(anyhow!("Failed to invoke function: {}", response.status()))
//         }
//     }

//     async fn status(&self) -> Result<serde_json::Value> {
//         let response = self.client
//             .get(&format!("{}/status", self.base_url))
//             .send()
//             .await?;

//         if response.status().is_success() {
//             let result: serde_json::Value = response.json().await?;
//             Ok(result)
//         } else {
//             Err(anyhow!("Failed to get status: {}", response.status()))
//         }
//     }
// }

// #[tokio::main]
// async fn main() -> Result<()> {
//     let cli = Cli::parse();

//     match cli.command {
//         Commands::Deploy { wasm_path } => {
//             println!("Deploying WASM function: {}", wasm_path);
            
//             if !Path::new(&wasm_path).exists() {
//                 return Err(anyhow!("WASM file not found: {}", wasm_path));
//             }

//             let ipfs = IpfsClient::new();
//             let cid = ipfs.add_file(&wasm_path).await?;
            
//             println!("Function deployed successfully!");
//             println!("Function CID: {}", cid);
//         }
//         Commands::Invoke { func_cid, input_cid } => {
//             println!("Invoking function {} with input {}", func_cid, input_cid);
            
//             let scheduler = SchedulerClient::new();
//             let result = scheduler.invoke(&func_cid, &input_cid).await?;
            
//             println!("Function invoked successfully!");
//             println!("Call ID: {}", result.call_id);
//             println!("Status: {}", result.status);
//         }
//         Commands::Status => {
//             println!("Checking system status...");
            
//             let scheduler = SchedulerClient::new();
//             let status = scheduler.status().await?;
            
//             println!("System Status:");
//             println!("{}", serde_json::to_string_pretty(&status)?);
//         }
//     }

//     Ok(())
// }


use clap::{Parser, Subcommand};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use anyhow::{Result, anyhow};

#[derive(Parser)]
#[command(name = "deff")]
#[command(about = "IPFS FaaS CLI tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Deploy a WASM function to IPFS
    Deploy {
        /// Path to the WASM file
        wasm_path: String,
    },
    /// Invoke a function
    Invoke {
        /// Function CID
        func_cid: String,
        /// Input CID
        input_cid: String,
    },
    /// Check status
    Status,
}

#[derive(Serialize, Deserialize)]
struct FunctionCall {
    func_cid: String,
    input_cid: String,
    price: i32,
}

#[derive(Serialize, Deserialize)]
struct InvokeResponse {
    call_id: String,
    status: String,
}

struct IpfsClient {
    client: Client,
    base_url: String,
}

impl IpfsClient {
    fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: "http://localhost:5001".to_string(),
        }
    }

    async fn add_file(&self, file_path: &str) -> Result<String> {
        let file_content = fs::read(file_path)?;

        // Safely extract file name as owned String
        let file_name = Path::new(file_path)
            .file_name()
            .and_then(|os_str| os_str.to_str())
            .map(|s| s.to_owned())
            .ok_or_else(|| anyhow!("Unable to extract file name"))?;

        let form = reqwest::multipart::Form::new()
            .part("file", reqwest::multipart::Part::bytes(file_content)
                .file_name(file_name));

        let response = self.client
            .post(&format!("{}/api/v0/add", self.base_url))
            .multipart(form)
            .send()
            .await?;

        let text = response.text().await?;

        // Parse IPFS response (simplified)
        if let Some(hash_start) = text.find("\"Hash\":\"") {
            let hash_start = hash_start + 8;
            if let Some(hash_end) = text[hash_start..].find('"') {
                return Ok(text[hash_start..hash_start + hash_end].to_string());
            }
        }

        Err(anyhow!("Failed to parse IPFS response"))
    }
}

struct SchedulerClient {
    client: Client,
    base_url: String,
}

impl SchedulerClient {
    fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: "http://localhost:8080".to_string(),
        }
    }

    async fn invoke(&self, func_cid: &str, input_cid: &str) -> Result<InvokeResponse> {
        let call = FunctionCall {
            func_cid: func_cid.to_string(),
            input_cid: input_cid.to_string(),
            price: 10,
        };

        let response = self.client
            .post(&format!("{}/invoke", self.base_url))
            .json(&call)
            .send()
            .await?;

        if response.status().is_success() {
            let result: InvokeResponse = response.json().await?;
            Ok(result)
        } else {
            Err(anyhow!("Failed to invoke function: {}", response.status()))
        }
    }

    async fn status(&self) -> Result<serde_json::Value> {
        let response = self.client
            .get(&format!("{}/status", self.base_url))
            .send()
            .await?;

        if response.status().is_success() {
            let result: serde_json::Value = response.json().await?;
            Ok(result)
        } else {
            Err(anyhow!("Failed to get status: {}", response.status()))
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Deploy { wasm_path } => {
            println!("Deploying WASM function: {}", wasm_path);

            if !Path::new(&wasm_path).exists() {
                return Err(anyhow!("WASM file not found: {}", wasm_path));
            }

            let ipfs = IpfsClient::new();
            let cid = ipfs.add_file(&wasm_path).await?;

            println!("Function deployed successfully!");
            println!("Function CID: {}", cid);
        }
        Commands::Invoke { func_cid, input_cid } => {
            println!("Invoking function {} with input {}", func_cid, input_cid);

            let scheduler = SchedulerClient::new();
            let result = scheduler.invoke(&func_cid, &input_cid).await?;

            println!("Function invoked successfully!");
            println!("Call ID: {}", result.call_id);
            println!("Status: {}", result.status);
        }
        Commands::Status => {
            println!("Checking system status...");

            let scheduler = SchedulerClient::new();
            let status = scheduler.status().await?;

            println!("System Status:");
            println!("{}", serde_json::to_string_pretty(&status)?);
        }
    }

    Ok(())
}
