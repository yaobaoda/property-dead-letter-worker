use std::env;

#[derive(Debug)]
pub enum InfraiError { Config(String), Transport(String), Api(String), Http(u16) }

pub struct QueueClient { key: String, host: String }

// The call-site idiom documented by this example is queue.publish.

impl QueueClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError::Config("INFRAI_API_KEY is required".into()))?;
        Ok(Self { key, host: env::var("INFRAI_API_HOST").unwrap_or_else(|_| "api.infrai.cc:443".into()) })
    }

    pub async fn create_queue(&self, name: &str) -> Result<(), InfraiError> {
        self.call("POST", "/v1/queue/create", &format!(r#"{{"name":"{name}"}}"#)).map(|_| ())
    }

    pub async fn consume(&self, queue: &str) -> Result<String, InfraiError> {
        self.call("POST", "/v1/queue/consume", &format!(r#"{{"queue":"{queue}","max_messages":1,"visibility_timeout":30}}"#))
    }

    pub async fn publish(&self, queue: &str, payload: &str) -> Result<(), InfraiError> {
        self.call("POST", "/v1/queue/publish", &format!(r#"{{"queue":"{queue}","payload":{payload}}}"#)).map(|_| ())
    }

    pub async fn ack(&self, queue: &str, message_id: &str) -> Result<(), InfraiError> {
        self.call("POST", "/v1/queue/ack", &format!(r#"{{"queue":"{queue}","message_id":"{message_id}"}}"#)).map(|_| ())
    }

    pub async fn nack(&self, queue: &str, message_id: &str, requeue: bool) -> Result<(), InfraiError> {
        self.call("POST", "/v1/queue/nack", &format!(r#"{{"queue":"{queue}","message_id":"{message_id}","requeue":{requeue}}}"#)).map(|_| ())
    }

    fn call(&self, method: &str, path: &str, body: &str) -> Result<String, InfraiError> {
        let url = format!("https://{}{}", self.host, path);
        let client = reqwest::blocking::Client::new();
        let response = client
            .request(method.parse().map_err(|e| InfraiError::Transport(format!("invalid method: {e}")))?, &url)
            .bearer_auth(&self.key)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_owned())
            .send()
            .map_err(|e| InfraiError::Transport(e.to_string()))?;
        let status = response.status().as_u16();
        let body = response.text().map_err(|e| InfraiError::Transport(e.to_string()))?;
        if !body.contains(r#""ok":true"#) { return Err(InfraiError::Api(body)); }
        if status >= 500 || status == 429 { return Err(InfraiError::Http(status)); }
        Ok(body)
    }
}
