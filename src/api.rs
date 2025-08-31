use axum::{
    extract::{State, Json},
    routing::{get, post},
    Router,
    response::{IntoResponse, Json as ResponseJson, Response},
    http::StatusCode,
};
use reqwest::Client;
use std::sync::Arc;
use serde_json::json;
use uuid::Uuid;
use super::{llm::LlmClient, models::{Document, SearchRequest, SearchResponse}};

#[derive(Clone)]
pub struct AppState {
    pub noetik_client: Client,
    pub noetik_url: String,
    pub llm: LlmClient,
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/documents", post(add_document))
        .route("/api/search", post(search))
        .route("/api/stats", get(get_stats))
        .with_state(state)
}

pub async fn add_document(
    State(state): State<Arc<AppState>>,
    Json(doc): Json<Document>,
) -> Response {
    let payload = json!({
        "text": doc.text,
        "metadata": doc.metadata
    });

    let url = format!("{}/fragment", state.noetik_url);
    
    match state.noetik_client.post(&url)
        .json(&payload)
        .send()
        .await 
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(fragment) => {
                        let document = Document {
                            id: Uuid::parse_str(fragment["id"].as_str().unwrap_or("00000000-0000-0000-0000-000000000000"))
                                .unwrap_or_else(|_| Uuid::nil()),
                            text: fragment["text"].as_str().unwrap_or("").to_string(),
                            metadata: None, // We'll handle metadata conversion separately if needed
                            created_at: chrono::Utc::now(),
                        };
                        (StatusCode::CREATED, ResponseJson(document)).into_response()
                    }
                    Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to parse NoetikDB response: {}", e)).into_response()
                }
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, format!("NoetikDB API error: {}", response.status())).into_response()
            }
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to connect to NoetikDB: {}", e)).into_response()
    }
}

pub async fn search(
    State(state): State<Arc<AppState>>,
    Json(request): Json<SearchRequest>,
) -> Response {
    // Use local LLM to rewrite query if requested
    let query_text = if request.rewrite_query {
        match state.llm.rewrite_query(&request.query).await {
            Ok(rewritten) => rewritten,
            Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, format!("LLM error: {}", e)).into_response()
        }
    } else {
        request.query
    };

    let payload = json!({
        "text": query_text,
        "limit": request.limit.unwrap_or(10),
        "search_type": "auto",
        "rewrite_query": false
    });

    let url = format!("{}/search", state.noetik_url);
    
    match state.noetik_client.post(&url)
        .json(&payload)
        .send()
        .await 
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(results) => {
                            let documents: Vec<Document> = results["results"]
                            .as_array()
                            .unwrap_or(&vec![])
                            .iter()
                            .map(|result| Document {
                                id: Uuid::parse_str(result["fragment"]["id"].as_str().unwrap_or("00000000-0000-0000-0000-000000000000"))
                                    .unwrap_or_else(|_| Uuid::nil()),
                                text: result["fragment"]["text"].as_str().unwrap_or("").to_string(),
                                metadata: None, // We'll handle metadata conversion separately if needed
                                created_at: chrono::Utc::now(),
                            })
                            .collect();

                        let response = SearchResponse {
                            results: documents,
                            total_found: results["total_found"].as_u64().unwrap_or(0),
                            query_time_ms: results["query_time_ms"].as_u64().unwrap_or(0),
                        };

                        (StatusCode::OK, ResponseJson(response)).into_response()
                    }
                    Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to parse search results: {}", e)).into_response()
                }
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, format!("NoetikDB search error: {}", response.status())).into_response()
            }
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to connect to NoetikDB: {}", e)).into_response()
    }
}

pub async fn get_stats(
    State(state): State<Arc<AppState>>,
) -> Response {
    let url = format!("{}/stats", state.noetik_url);
    
    match state.noetik_client.get(&url).send().await {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(stats) => (StatusCode::OK, ResponseJson(stats)).into_response(),
                    Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to parse stats: {}", e)).into_response()
                }
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, format!("NoetikDB stats error: {}", response.status())).into_response()
            }
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to connect to NoetikDB: {}", e)).into_response()
    }
}