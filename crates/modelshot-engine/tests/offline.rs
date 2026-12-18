use modelshot_core::{
    bench::{Plan, Settings},
    study::*,
};
use modelshot_engine::{Capture, Permissions, judge};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

fn server(replies: Vec<(u16, String)>) -> (String, thread::JoinHandle<Vec<serde_json::Value>>) {
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", socket.local_addr().unwrap());
    socket.set_nonblocking(true).unwrap();
    let handle = thread::spawn(move || {
        let mut requests = Vec::new();
        for (code, body) in replies {
            let start = Instant::now();
            let mut s = loop {
                match socket.accept() {
                    Ok((s, _)) => break s,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && start.elapsed() < Duration::from_secs(8) =>
                    {
                        thread::sleep(Duration::from_millis(10))
                    }
                    _ => panic!("expected a local request"),
                }
            };
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut reader = BufReader::new(&s);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert!(line.starts_with("POST /v1/chat/completions "));
            let mut len = 0;
            loop {
                line.clear();
                assert!(reader.read_line(&mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                let line = line.to_lowercase();
                assert!(!line.starts_with("authorization:"));
                if let Some(s) = line.strip_prefix("content-length: ") {
                    len = s.trim().parse::<usize>().unwrap();
                }
            }
            let mut bytes = vec![0; len];
            reader.read_exact(&mut bytes).unwrap();
            requests.push(serde_json::from_slice(&bytes).unwrap());
            write!(s,"HTTP/1.1 {code} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        requests
    });
    (address, handle)
}

fn response(text: &str) -> String {
    serde_json::json!({"model":"fixture-1","choices":[{"message":{"content":text},"finish_reason":"stop"}],"usage":{"prompt_tokens":10,"completion_tokens":4}}).to_string()
}

#[test]
fn retry_uses_budget_and_never_sends_hidden_data() {
    let (url, handle) = server(vec![
        (429, "rate limit".into()),
        (200, response("candidate")),
    ]);
    let plan = Plan::new(Settings::default(), 42, 1).unwrap();
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    m.retries = 1;
    m.prices = Some(Prices {
        input_per_million: 1_000_000,
        output_per_million: 1_000_000,
    });
    let prompt = plan.tasks[0].prompt.clone();
    m.budget_micros = Some(2 * (prompt.len() as u64 + 512 + 512));
    let record = Capture {
        model: m,
        plan,
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    let requests = handle.join().unwrap();
    assert_eq!(requests.len(), 2);
    for req in requests {
        assert_eq!(
            req,
            serde_json::json!({"model":"local","max_tokens":512,"messages":[{"role":"user","content":prompt}]})
        );
    }
    let obs = &record.run().observations;
    assert_eq!(obs[0].response.prior_failures, [Status::RateLimited]);
    assert_eq!(obs[0].response.usage.estimated_cost_micros, Some(14));
    assert!(
        obs[1..]
            .iter()
            .all(|o| o.response.status == Status::BudgetSkipped && o.original.fraction().is_none())
    );
}

#[test]
fn ai_review_is_reproducible_without_recontacting_the_judge() {
    let plan = Plan::new(
        Settings {
            writing: true,
            ..Default::default()
        },
        580,
        1,
    )
    .unwrap();
    let demo = Capture {
        model: Model::new(Provider::Mock, "perfect".into()),
        plan,
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    let text=serde_json::json!({"marks":[{"pass":true,"evidence":"R1"},{"pass":false,"evidence":"missing R2"},{"pass":true,"evidence":"R3"}]}).to_string();
    let (url, handle) = server(vec![(200, response(&text))]);
    let mut m = Model::new(Provider::Compatible, "judge".into());
    m.endpoint = Some(url);
    let revised = judge(&demo, "replay-007", 1, m, false).unwrap();
    assert_eq!(handle.join().unwrap().len(), 1);
    let loaded = Record::decode(&revised.encode().unwrap()).unwrap();
    let (task, obs) = loaded.run().find("replay-007", 1).unwrap();
    assert_eq!(obs.original.points(), None);
    assert_eq!(
        obs.effective(task, Some(Method::Ai)).unwrap().points(),
        Some((2, 3))
    );
    assert_eq!(
        obs.reviews[0].judge.as_ref().unwrap().response.raw.as_ref(),
        Some(&text)
    );
}

#[test]
fn code_is_inert_without_an_explicit_opt_in() {
    let plan = Plan::new(
        Settings {
            code: true,
            ..Default::default()
        },
        1,
        1,
    )
    .unwrap();
    let demo = Capture {
        model: Model::new(Provider::Mock, "perfect".into()),
        plan,
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    let (_, obs) = demo.run().find("replay-007", 1).unwrap();
    assert_eq!(
        obs.execution.as_ref().unwrap().status,
        ExecutionStatus::Disabled
    );
    assert_eq!(obs.original.points(), None);
    assert!(demo.regrade().is_ok());
}
