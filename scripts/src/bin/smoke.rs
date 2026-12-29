// Smoke test the deployed API: health check, submit a score, list scores.
// Usage: cargo run --bin smoke [base_url]
//   base_url defaults to https://api.russjohnson09.com (or $API_URL)

use std::process::ExitCode;

fn base_url() -> String {
    std::env::args()
        .nth(1)
        .or_else(|| std::env::var("API_URL").ok())
        .unwrap_or_else(|| "https://api.russjohnson09.com".into())
        .trim_end_matches('/')
        .to_string()
}

fn check(name: &str, ok: bool, detail: &str) -> bool {
    println!("{:<24} {} {}", name, if ok { "PASS" } else { "FAIL" }, detail);
    ok
}

fn main() -> ExitCode {
    let base = base_url();
    println!("smoke test -> {base}");
    let mut ok = true;

    // 1. health
    match ureq::get(&format!("{base}/health")).call() {
        Ok(mut res) => {
            let body = res.body_mut().read_to_string().unwrap_or_default();
            ok &= check("GET /health", body.contains("\"ok\""), &body);
        }
        Err(e) => {
            ok &= check("GET /health", false, &e.to_string());
        }
    }

    // 1b. status (build identity)
    match ureq::get(&format!("{base}/status")).call() {
        Ok(mut res) => {
            let body = res.body_mut().read_to_string().unwrap_or_default();
            ok &= check(
                "GET /status",
                body.contains("build_time"),
                &body.chars().take(120).collect::<String>(),
            );
        }
        Err(e) => {
            ok &= check("GET /status", false, &e.to_string());
        }
    }

    // 2. submit a score
    let player = format!("smoke-{}", std::process::id());
    let payload = serde_json::json!({ "player": player, "score": 123 });
    match ureq::post(&format!("{base}/api/scores")).send_json(&payload) {
        Ok(mut res) => {
            let status = res.status().as_u16();
            let body = res.body_mut().read_to_string().unwrap_or_default();
            ok &= check("POST /api/scores", status == 201, &format!("{status} {body}"));
        }
        Err(e) => {
            ok &= check("POST /api/scores", false, &e.to_string());
        }
    }

    // 3. list scores contains the one we just posted
    match ureq::get(&format!("{base}/api/scores")).call() {
        Ok(mut res) => {
            let body = res.body_mut().read_to_string().unwrap_or_default();
            ok &= check(
                "GET /api/scores",
                body.contains(&player),
                &body.chars().take(120).collect::<String>(),
            );
        }
        Err(e) => {
            ok &= check("GET /api/scores", false, &e.to_string());
        }
    }

    ExitCode::from(if ok { 0 } else { 1 })
}
