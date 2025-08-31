use reqwest::Client;
use serde_json::json;

#[derive(Clone)]
pub struct LlmClient {
    config: super::config::LlmConfig,
    client: Client,
}

impl LlmClient {
    pub fn new(config: super::config::LlmConfig) -> Self {
        Self {
            config,
            client: Client::new(),
        }
    }

    pub async fn rewrite_query(&self, query: &str) -> Result<String, Box<dyn std::error::Error>> {
        if !self.config.enabled {
            return Err("LLM integration is disabled".into());
        }

        let payload = json!({
            "model": self.config.model,
            "prompt": format!("Reescribe esta consulta de búsqueda en máximo 10 palabras, mantén el significado: '{}'", query),
            "stream": false,
            "options": {
                "temperature": self.config.temperature,
                "num_predict": 50
            }
        });

        let response = self
            .client
            .post(&self.config.ollama_url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("Failed to contact Ollama: {}", e))?;

        let status = response.status();
        if !status.is_success() {
            return Err(format!("Ollama request failed with status: {}", status).into());
        }

        let result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Ollama response: {}", e))?;

        let rewritten_query = result["response"]
            .as_str()
            .ok_or_else(|| "No rewritten query in response")?
            .trim()
            .to_string();

        Ok(rewritten_query)
    }
}