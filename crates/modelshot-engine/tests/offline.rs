use modelshot_core::{
    bench::{Plan, Settings},
    study::*,
};
use modelshot_engine::{Capture, Control, Permissions, judge};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

fn server(replies: Vec<(u16, String)>) -> (String, thread::JoinHandle<Vec<serde_json::Value>>) {
    server_with_headers(replies, "")
}

fn server_with_headers(
    replies: Vec<(u16, String)>,
    headers: &'static str,
) -> (String, thread::JoinHandle<Vec<serde_json::Value>>) {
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
            // Winsock can inherit the listener's nonblocking mode. The
            // request reader below relies on a blocking stream with a timeout.
            s.set_nonblocking(false).unwrap();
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
            write!(s,"HTTP/1.1 {code} Test\r\n{headers}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        requests
    });
    (address, handle)
}

fn response(text: &str) -> String {
    serde_json::json!({"model":"fixture-1","choices":[{"message":{"content":text},"finish_reason":"stop"}],"usage":{"prompt_tokens":10,"completion_tokens":4}}).to_string()
}

/// An answer that ended after this many tokens and before its end.
fn cut(text: &str, tokens: u32) -> String {
    response(text).replace("\"stop\"", "\"length\"").replace(
        "\"completion_tokens\":4",
        &format!("\"completion_tokens\":{tokens}"),
    )
}

#[test]
fn retry_uses_budget_and_never_sends_hidden_data() {
    let (url, handle) = server(vec![(503, "busy".into()), (200, response("candidate"))]);
    let plan = Plan::new(Settings::default(), 42, 1).unwrap();
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    m.retries = 1;
    m.max_requests = Some(2);
    let prompt = plan.tasks[0].prompt.clone();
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
            serde_json::json!({"model":"local","max_tokens":4096,"messages":[{"role":"user","content":prompt}]})
        );
    }
    let obs = &record.run().observations;
    assert_eq!(obs[0].response.prior_failures, [Status::ProviderError]);
    assert!(obs[0].response.usage.charge.is_none());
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
    let revised = judge(&demo, "replay-007", 1, m, false, None, &|| false).unwrap();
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

#[test]
fn final_failure_is_visible_when_retry_exceeds_request_limit() {
    let (url, handle) = server(vec![(503, String::new())]);
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    m.retries = 2;
    m.max_requests = Some(1);
    let record = Capture {
        model: m,
        plan: Plan::new(Settings::default(), 2, 1).unwrap(),
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    assert_eq!(handle.join().unwrap().len(), 1);
    let obs = &record.run().observations;
    assert_eq!(obs[0].response.status, Status::ProviderError);
    assert_eq!(obs[1].response.status, Status::BudgetSkipped);
    let metrics = modelshot_core::analysis::summarize(&record, None);
    assert_eq!(metrics.operations.unreported, 1);
    assert_eq!(metrics.operations.retries, 0);
}

#[test]
fn malformed_judge_is_a_saved_failed_attempt_with_no_grade_change() {
    let record = Capture {
        model: Model::new(Provider::Mock, "perfect".into()),
        plan: Plan::new(
            Settings {
                writing: true,
                ..Default::default()
            },
            44,
            1,
        )
        .unwrap(),
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    let (url, handle) = server(vec![(200, response("not a verdict"))]);
    let mut m = Model::new(Provider::Compatible, "judge".into());
    m.endpoint = Some(url);
    let revised = judge(&record, "replay-007", 1, m, false, None, &|| false).unwrap();
    assert_eq!(handle.join().unwrap().len(), 1);
    let (task, obs) = revised.run().find("replay-007", 1).unwrap();
    assert_eq!(obs.effective(task, None).unwrap().fraction(), None);
    assert!(obs.reviews.is_empty());
    assert_eq!(
        obs.failed_judgments[0].judge.response.raw.as_deref(),
        Some("not a verdict")
    );
    assert_eq!(revised.run().kind, Kind::FailedJudgment);

    // A judge that reasons can use up its tokens before it writes anything.
    let (url, handle) = server(vec![(200, cut("", 4096))]);
    let mut m = Model::new(Provider::Compatible, "judge".into());
    m.endpoint = Some(url);
    let revised = judge(&record, "replay-007", 1, m, false, None, &|| false).unwrap();
    handle.join().unwrap();
    let (_, obs) = revised.run().find("replay-007", 1).unwrap();
    let judged = &obs.failed_judgments[0].judge.model;
    let cut = &obs.failed_judgments[0].judge.response;
    let why = modelshot_engine::unanswered(judged, cut, false);
    assert!(why.contains("output token cap"), "{why}");

    // The settings are checked before anything else, consent included.
    let mut m = Model::new(Provider::Anthropic, "judge".into());
    m.temperature = Some(1.5);
    let refused = judge(&record, "replay-007", 1, m, false, None, &|| false);
    let refused = refused.unwrap_err().to_string();
    assert!(refused.contains("between 0 and 1"), "{refused}");
}

#[test]
fn http_auth_or_excessive_retry_after_stops_before_another_call() {
    for (code, headers, expected) in [
        (401, "", Status::ProviderError),
        (403, "", Status::ProviderError),
        (429, "Retry-After: 600\r\n", Status::RateLimited),
        (503, "Retry-After: 600\r\n", Status::ProviderError),
    ] {
        let (url, handle) = server_with_headers(vec![(code, "denied".into())], headers);
        let mut m = Model::new(Provider::Compatible, "local".into());
        m.endpoint = Some(url);
        m.retries = 2;
        let record = Capture {
            model: m,
            plan: Plan::new(Settings::default(), 42, 1).unwrap(),
            parent_id: None,
            answers: None,
        }
        .run(Permissions::default(), |_, _, _| {})
        .unwrap();
        assert_eq!(handle.join().unwrap().len(), 1);
        assert!(modelshot_engine::no_completions(&record));
        let items = &record.run().observations;
        assert_eq!(items[0].response.status, expected);
        assert!(items[0].response.prior_failures.is_empty());
        assert!(
            items[1..]
                .iter()
                .all(|o| o.response.status == Status::NotSent)
        );
    }
}

#[test]
fn retry_after_is_respected_even_for_the_next_prompt() {
    let (url, handle) = server_with_headers(
        vec![(503, String::new()), (200, response("hello"))],
        "Retry-After: 1\r\n",
    );
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    m.max_requests = Some(2);
    let start = Instant::now();
    let record = Capture {
        model: m,
        plan: Plan::new(Settings::default(), 42, 1).unwrap(),
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    assert!(start.elapsed() >= Duration::from_secs(1));
    assert_eq!(handle.join().unwrap().len(), 2);
    assert!(!modelshot_engine::no_completions(&record));
    assert_eq!(
        record.run().observations[1].response.status,
        Status::Complete
    );
}

/// What a provider says whose quota is used up. No wait helps.
fn used_up() -> (u16, String) {
    (429, r#"{"error":{"type":"insufficient_quota"}}"#.into())
}

/// Listens to a run and never stops it.
#[derive(Default)]
struct Waits(Mutex<Vec<Duration>>);

impl Control for &Waits {
    fn stopped(&self) -> bool {
        false
    }
    fn waits(&self, time: Duration) {
        self.0.lock().unwrap().push(time);
    }
}

#[test]
fn a_question_is_asked_again_when_the_provider_takes_requests() {
    let limited = || (429, "slow down".to_owned());
    let hello = || (200, response("hello"));
    // More refusals than the three failures that end a run.
    let replies = vec![
        limited(),
        hello(),
        limited(),
        hello(),
        limited(),
        hello(),
        hello(),
    ];
    let (url, handle) = server_with_headers(replies, "Retry-After: 1\r\n");
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    // Refused requests take nothing from this limit.
    m.max_requests = Some(4);
    let home = std::env::temp_dir().join(format!("modelshot-waits-{}", std::process::id()));
    let waits = Waits::default();
    let capture = Capture {
        model: m,
        plan: Plan::new(Settings::default(), 42, 1).unwrap(),
        parent_id: None,
        answers: None,
    };
    let (record, _) = capture
        .save(
            &modelshot_engine::storage::Home(home.clone()),
            None,
            Permissions::default(),
            |_, _, _| {},
            &waits,
        )
        .unwrap();
    std::fs::remove_dir_all(home).unwrap();
    let requests = handle.join().unwrap();
    assert!(requests[0] == requests[1] && requests[2] == requests[3]);
    assert!(requests[1] != requests[2]);
    assert_eq!(*waits.0.lock().unwrap(), [Duration::from_secs(1); 3]);
    let answers = &record.run().observations;
    for answer in &answers[..4] {
        assert_eq!(answer.response.status, Status::Complete);
        assert!(answer.response.prior_failures.is_empty());
        // The wait is no part of the time that the model took.
        assert!(answer.response.latency_ms.unwrap() < 900);
    }
    assert!(
        answers[4..]
            .iter()
            .all(|o| o.response.status == Status::BudgetSkipped)
    );
    assert!(modelshot_engine::gave_up(&record).is_none());
}

/// A run that is stopped a moment after the server gave its last answer, so a
/// slow machine cannot stop it before its first request.
fn stopped_run<T>(model: Model, server: &thread::JoinHandle<T>) -> (Record, Duration) {
    let home = std::env::temp_dir().join(format!(
        "modelshot-stop-{}-{:?}",
        std::process::id(),
        thread::current().id()
    ));
    let answered = OnceLock::new();
    let since = || answered.get_or_init(Instant::now).elapsed();
    let capture = Capture {
        model,
        plan: Plan::new(Settings::default(), 42, 1).unwrap(),
        parent_id: None,
        answers: None,
    };
    let (record, _) = capture
        .save(
            &modelshot_engine::storage::Home(home.clone()),
            None,
            Permissions::default(),
            |_, _, _| {},
            || server.is_finished() && since() >= Duration::from_millis(300),
        )
        .unwrap();
    let took = since();
    std::fs::remove_dir_all(home).unwrap();
    (record, took)
}

#[test]
fn a_stop_sends_nothing_more_while_the_provider_asks_to_wait() {
    // The server takes one request. Another one would never be answered.
    let (url, handle) = server_with_headers(vec![(429, String::new())], "Retry-After: 30\r\n");
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    let (record, took) = stopped_run(m, &handle);
    assert_eq!(handle.join().unwrap().len(), 1);
    assert!(took < Duration::from_secs(10), "{took:?}");
    let responses = &record.run().observations;
    assert_eq!(responses[0].response.status, Status::RateLimited);
    assert!(
        responses[1..]
            .iter()
            .all(|o| o.response.status == Status::Cancelled)
    );
}

#[test]
fn a_stop_ends_the_retries_of_the_current_question() {
    let (url, handle) = server(vec![(503, "busy".into())]);
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    m.retries = 3;
    let (record, _) = stopped_run(m, &handle);
    assert_eq!(handle.join().unwrap().len(), 1);
    let first = &record.run().observations[0].response;
    // What happened to the only request stays on record.
    assert_ne!(first.status, Status::Cancelled);
    assert!(first.prior_failures.is_empty());
    assert_eq!(
        record.run().observations[1].response.status,
        Status::Cancelled
    );
}

#[test]
fn an_answer_that_stalls_halfway_is_a_timeout() {
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let handle = thread::spawn(move || {
        let (mut s, _) = socket.accept().unwrap();
        let mut start = [0; 512];
        let _ = s.read(&mut start).unwrap();
        s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 500\r\n\r\n{\"model\":")
            .unwrap();
        s.flush().unwrap();
        let _ = wait.recv_timeout(Duration::from_secs(20));
    });
    let mut m = Model::new(Provider::Compatible, "local".into());
    m.endpoint = Some(url);
    m.timeout_seconds = 1;
    m.max_requests = Some(1);
    let record = Capture {
        model: m,
        plan: Plan::new(Settings::default(), 42, 1).unwrap(),
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    let _ = done.send(());
    handle.join().unwrap();
    assert_eq!(
        record.run().observations[0].response.status,
        Status::Timeout
    );
}

#[test]
fn a_failed_run_names_its_own_reason() {
    let failed = |replies: Vec<(u16, String)>| {
        let (url, handle) = server(replies);
        let mut m = Model::new(Provider::Compatible, "local".into());
        m.endpoint = Some(url);
        m.max_requests = Some(1);
        let record = Capture {
            model: m,
            plan: Plan::new(Settings::default(), 42, 1).unwrap(),
            parent_id: None,
            answers: None,
        }
        .run(Permissions::default(), |_, _, _| {})
        .unwrap();
        handle.join().unwrap();
        modelshot_engine::failure(&record)
    };
    for (reply, words) in [
        ((200, cut("half an ans", 4096)), "output token cap"),
        (
            (200, cut("half an ans", 40)),
            "the context of the model was full. Start the local server with a longer context.",
        ),
        ((404, String::new()), "HTTP 404"),
        (
            (401, String::new()),
            "asks for a password or a key (HTTP 401)",
        ),
        (used_up(), "rate limit"),
        (
            (400, String::new()),
            "(HTTP 400). Check the model identifier, and leave out the settings that this model does not take.",
        ),
        (
            (500, String::new()),
            "(HTTP 500). Check the output of the local server.",
        ),
    ] {
        let why = failed(vec![reply]).unwrap();
        assert!(why.contains(words), "{words} in {why}");
    }
    assert!(failed(vec![(200, response("hello"))]).is_none());

    let hosted = |code: &str| {
        let mut response = Response::unavailable(Status::ProviderError);
        response.finish_reason = Some(code.into());
        let model = Model::new(Provider::Openai, "m".into());
        modelshot_engine::unanswered(&model, &response, false)
    };
    assert!(hosted("HTTP 401").contains("a new one at https://platform.openai.com/api-keys "));
    assert!(hosted("HTTP 503").ends_with("Try again later."));
}

#[test]
fn a_limit_does_not_hide_the_failure_that_ended_a_run() {
    let told = |last: Response, rest: Status, stop_at: bool| {
        let mut model = Model::new(Provider::Openrouter, "m".into());
        model.stop_at_usd = stop_at.then(|| "1".parse().unwrap());
        let plan = Plan::new(Settings::default(), 42, 1).unwrap();
        let answers = plan.tasks.iter().enumerate().map(|(i, task)| {
            let answer = match i {
                0 => last.clone(),
                _ => Response::unavailable(rest),
            };
            Observation::new(task, 1, answer, None).unwrap()
        });
        let answers = answers.collect();
        let record = Record::new(model, plan, None, answers).unwrap();
        modelshot_engine::gave_up(&record)
    };
    let mut unpaid = Response::unavailable(Status::ProviderError);
    unpaid.finish_reason = Some("HTTP 402".into());
    let credit = "so 11 of 12 requests were not sent. The provider requires payment (HTTP 402). Check the credit of the account.";
    let limited = Status::BudgetSkipped;
    for (rest, stop_at, why) in [
        (
            Status::NotSent,
            true,
            "The run stopped after earlier failures, ",
        ),
        (
            limited,
            true,
            "The last request failed and its cost is not known, ",
        ),
        (
            limited,
            false,
            "The last request failed and the request limit is used up, ",
        ),
    ] {
        let told = told(unpaid.clone(), rest, stop_at).unwrap();
        assert!(told.starts_with(why) && told.contains(credit), "{told}");
    }
    let mut answer = Response::answer("x".into());
    let unknown = told(answer.clone(), limited, true).unwrap();
    assert!(
        unknown.contains("did not report the whole cost"),
        "{unknown}"
    );
    // The limit that somebody set did what it is for.
    assert!(told(answer.clone(), limited, false).is_none());
    answer.usage.charge = Some(Charge {
        usd: "1".parse().unwrap(),
        source: ChargeSource::OpenRouterUsageCost,
        upstream_byok: Some(false),
    });
    assert!(told(answer.clone(), limited, true).is_none());
    // Somebody else's bill is no part of this charge.
    answer.usage.charge.as_mut().unwrap().upstream_byok = Some(true);
    let linked = told(answer, limited, true).unwrap();
    assert!(linked.contains("billed to your own account"), "{linked}");
}

#[test]
fn a_run_given_up_after_some_answers_says_why() {
    let hello = || (200, response("hello"));
    for (replies, words) in [
        (
            vec![hello(), (401, String::new())],
            ["10 of 12 requests were", "HTTP 401"],
        ),
        (
            vec![hello(), hello(), used_up()],
            ["9 of 12 requests were", "rate limit"],
        ),
        // The model answered before, so its name and options are right.
        (
            vec![
                hello(),
                (400, String::new()),
                (400, String::new()),
                (400, String::new()),
            ],
            ["8 of 12 requests were", "refused this question (HTTP 400)"],
        ),
    ] {
        let (url, handle) = server(replies);
        let mut m = Model::new(Provider::Compatible, "local".into());
        m.endpoint = Some(url);
        let record = Capture {
            model: m,
            plan: Plan::new(Settings::default(), 42, 1).unwrap(),
            parent_id: None,
            answers: None,
        }
        .run(Permissions::default(), |_, _, _| {})
        .unwrap();
        handle.join().unwrap();
        assert!(modelshot_engine::failure(&record).is_none());
        let why = modelshot_engine::gave_up(&record).unwrap();
        assert!(why.starts_with("The run stopped after "), "{why}");
        for words in words {
            assert!(why.contains(words), "{words} in {why}");
        }
    }
    let (a, _) = modelshot_engine::simulated(7).unwrap();
    assert!(modelshot_engine::gave_up(&a).is_none());
}
