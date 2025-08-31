use clap::{Parser, Subcommand};
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::EnvFilter;
use axum::Server;
use std::net::SocketAddr;
use crate::api::{AppState, create_router};
use crate::config::NoetikSearchConfig;
use crate::llm::LlmClient;

mod config;
mod llm;
mod api;
mod models;

#[derive(Parser)]
#[command(author, version, about = "NoetikSearch - Semantic Search with NoetikDB and Ollama")]
struct Cli {
    #[arg(short, long, value_name = "FILE")]
    config: Option<String>,
    #[arg(short, long, default_value = "info")]
    log_level: String,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Server {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(short, long, default_value = "8081")]
        port: u16,
    },
    Add {
        text: String,
        #[arg(short, long)]
        metadata: Option<String>,
    },
    Search {
        query: String,
        #[arg(short, long, default_value = "10")]
        limit: usize,
        #[arg(long)]
        rewrite: bool,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Initialize logging
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(&cli.log_level));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    // Load configuration
    let config = cli.config
        .map(|path| NoetikSearchConfig::load_from_file(path))
        .unwrap_or_else(|| NoetikSearchConfig::load())?;

    // Initialize HTTP client and state
    let client = reqwest::Client::new();
    let llm = LlmClient::new(config.llm.clone());
    let noetik_url = config.get_noetik_api_url();
    let state = Arc::new(AppState { 
        noetik_client: client.clone(), 
        noetik_url: noetik_url.clone(),
        llm 
    });

    // Execute command
    match cli.command {
        Commands::Server { host, port } => {
            info!("Starting NoetikSearch server at {}:{}", host, port);
            let app = create_router(state);
            let addr = SocketAddr::from((host.parse::<std::net::IpAddr>()?, port));
            Server::bind(&addr)
                .serve(app.into_make_service())
                .await?;
        }
        Commands::Add { text, metadata } => {
            let metadata: Option<serde_json::Value> = metadata.and_then(|m| serde_json::from_str(&m).ok());
            let payload = serde_json::json!({
                "text": text,
                "metadata": metadata
            });
            
            let noetik_url = format!("{}/fragments", noetik_url);
            let response = client
                .post(&noetik_url)
                .json(&payload)
                .send()
                .await?;
            
            if response.status().is_success() {
                let fragment: serde_json::Value = response.json().await?;
                println!("Document added: ID={}", fragment["id"].as_str().unwrap_or("unknown"));
            } else {
                println!("Failed to add document: {}", response.status());
            }
        }
        Commands::Search { query, limit, rewrite } => {
            let llm = LlmClient::new(config.llm.clone());
            
            // Use local LLM to rewrite query if requested
            let query_text = if rewrite {
                match llm.rewrite_query(&query).await {
                    Ok(rewritten) => {
                        println!("Query rewritten: '{}' -> '{}'", query, rewritten);
                        rewritten
                    }
                    Err(e) => {
                        eprintln!("LLM rewrite failed: {}", e);
                        query
                    }
                }
            } else {
                query
            };
            
            let payload = serde_json::json!({
                "text": query_text,
                "limit": limit,
                "search_type": "auto",
                "rewrite_query": false
            });
            
            let noetik_url = format!("{}/search", noetik_url);
            let response = client
                .post(&noetik_url)
                .json(&payload)
                .send()
                .await?;
            
            if response.status().is_success() {
                let results: serde_json::Value = response.json().await?;
                
                let total_found = results["total_found"].as_u64().unwrap_or(0);
                let query_time_ms = results["query_time_ms"].as_u64().unwrap_or(0);
                
                println!("Found {} results in {}ms", total_found, query_time_ms);
                
                if let Some(documents) = results["results"].as_array() {
                    for (i, doc) in documents.iter().enumerate() {
                        println!("{}. {}", i + 1, doc["fragment"]["text"].as_str().unwrap_or(""));
                        println!("   ID: {}", doc["fragment"]["id"].as_str().unwrap_or(""));
                        println!();
                    }
                } else {
                    println!("No results found");
                }
            } else {
                println!("Search failed: {}", response.status());
            }
        }
    }

    Ok(())
}