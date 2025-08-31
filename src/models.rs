use serde::{Deserialize, Serialize};
use noetikdb::types::{FragmentId, Metadata};
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: FragmentId,
    pub text: String,
    pub metadata: Option<Metadata>,
    pub created_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub limit: Option<usize>,
    pub rewrite_query: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<Document>,
    pub total_found: u64,
    pub query_time_ms: u64,
}