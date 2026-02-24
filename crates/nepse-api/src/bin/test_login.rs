use reqwest::Client;
#[tokio::main]
async fn main() {
    let client = Client::builder().cookie_store(true).build().unwrap();
    let url = "https://tms26.nepalstock.com.np/authApi/authenticate";
    let body = serde_json::json!({
        "userName": "dummy",
        "password": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b"dummy123"),
        "jwt": "",
        "otp": "",
        "captchaIdentifier": "uuid-dummy",
        "userCaptcha": "abcd",
    });
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("content-type", "application/json".parse().unwrap());
    headers.insert("origin", "https://tms26.nepalstock.com.np".parse().unwrap());
    headers.insert("referer", "https://tms26.nepalstock.com.np/login".parse().unwrap());
    headers.insert("user-agent", "Mozilla/5.0...".parse().unwrap());

    println!("Sending request...");
    let res = client.post(url).headers(headers).json(&body).send().await.unwrap();
    println!("Status: {}", res.status());
    println!("Headers: {:#?}", res.headers());
    let bytes = res.bytes().await.unwrap();
    println!("Body: {}", String::from_utf8_lossy(&bytes));
}
