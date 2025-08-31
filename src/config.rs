use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoetikSearchConfig {
    pub noetik_api: NoetikApiConfig,
    pub llm: LlmConfig,
    pub server: ServerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoetikApiConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub enabled: bool,
    pub ollama_url: String,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Default for NoetikSearchConfig {
    fn default() -> Self {
        Self {
            noetik_api: NoetikApiConfig {
                host: "127.0.0.1".to_string(),
                port: 8080,
            },
            llm: LlmConfig {
                enabled: true,
                ollama_url: "http://localhost:11434/api/generate".to_string(),
                model: "gemma3:1b".to_string(),
                max_tokens: 1000,
                temperature: 0.7,
            },
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8081,
            },
        }
    }
}

impl NoetikSearchConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        // Por ahora, usar solo defaults para evitar problemas de configuración
        Ok(NoetikSearchConfig::default())
    }

    pub fn load_from_file<P: AsRef<std::path::Path>>(_path: P) -> Result<Self, Box<dyn std::error::Error>> {
        // Por ahora, usar solo defaults
        Ok(NoetikSearchConfig::default())
    }
    
    pub fn get_noetik_api_url(&self) -> String {
        format!("http://{}:{}", self.noetik_api.host, self.noetik_api.port)
    }
}