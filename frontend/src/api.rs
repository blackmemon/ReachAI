//! Calls to the server API. Browser: HttpOnly cookie + CSRF header. Native check build: bearer token.
use serde_json::Value;

#[derive(Clone, Default, Debug)]
pub struct Api {
    pub base: String,
    pub bearer: Option<String>,
    pub csrf: String,
}

#[derive(Debug, Clone)]
pub struct Bytes {
    pub name: String,
    pub data: Vec<u8>,
}

fn http() -> reqwest::Client {
    reqwest::Client::new()
}

impl Api {
    pub fn new() -> Self {
        Api {
            base: crate::platform::origin(),
            ..Default::default()
        }
    }

    fn req(&self, method: &str, path: &str) -> reqwest::RequestBuilder {
        let m = reqwest::Method::from_bytes(method.as_bytes()).unwrap_or(reqwest::Method::GET);
        let mut r = http().request(m, format!("{}{}", self.base, path));
        #[cfg(target_arch = "wasm32")]
        {
            r = r.fetch_credentials_include();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            r = r.header("x-client", "cli");
        }
        if let Some(t) = &self.bearer {
            r = r.bearer_auth(t);
        }
        if !self.csrf.is_empty() && method != "GET" {
            r = r.header("x-csrf-token", &self.csrf);
        }
        r
    }

    pub async fn call(
        self,
        method: &'static str,
        path: String,
        body: Option<Value>,
    ) -> Result<Value, String> {
        let mut r = self.req(method, &path);
        if let Some(b) = body {
            r = r.json(&b);
        }
        let resp = r
            .send()
            .await
            .map_err(|_| "The server cannot be reached. Please try again.".to_string())?;
        let ok = resp.status().is_success();
        let v: Value = resp.json().await.unwrap_or(Value::Null);
        if ok {
            Ok(v)
        } else {
            Err(v
                .get("error")
                .and_then(|e| e.as_str())
                .unwrap_or("Something went wrong.")
                .to_string())
        }
    }

    pub async fn upload(
        self,
        path: String,
        filename: String,
        data: Vec<u8>,
    ) -> Result<Value, String> {
        let resp = self
            .req("POST", &path)
            .header("x-filename", filename)
            .body(data)
            .send()
            .await
            .map_err(|_| "The server cannot be reached. Please try again.".to_string())?;
        let ok = resp.status().is_success();
        let v: Value = resp.json().await.unwrap_or(Value::Null);
        if ok {
            Ok(v)
        } else {
            Err(v
                .get("error")
                .and_then(|e| e.as_str())
                .unwrap_or("Upload failed.")
                .to_string())
        }
    }

    pub async fn download(self, path: String) -> Result<Bytes, String> {
        let resp = self
            .req("GET", &path)
            .send()
            .await
            .map_err(|_| "The server cannot be reached.".to_string())?;
        if !resp.status().is_success() {
            let v: Value = resp.json().await.unwrap_or(Value::Null);
            return Err(v
                .get("error")
                .and_then(|e| e.as_str())
                .unwrap_or("Download failed.")
                .to_string());
        }
        let name = resp
            .headers()
            .get("content-disposition")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split("filename=").nth(1))
            .map(|s| s.trim_matches('"').to_string())
            .unwrap_or_else(|| "download".into());
        let data = resp
            .bytes()
            .await
            .map_err(|_| "Download failed.".to_string())?
            .to_vec();
        Ok(Bytes { name, data })
    }
}
