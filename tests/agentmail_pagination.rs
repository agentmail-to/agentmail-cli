use serde_json::{json, Value};
use tokio::process::Command;
use wiremock::{
    matchers::{method, path, query_param},
    Mock, MockServer, ResponseTemplate,
};

fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agentmail"));
    cmd.env("AGENTMAIL_API_KEY", "fixture")
        .env("NO_PROXY", "127.0.0.1");
    cmd
}

#[tokio::test]
async fn resume_search_through_an_empty_page_without_duplicating_the_cursor() {
    let server = MockServer::start().await;
    for (token, page) in [
        ("start", json!({"inboxes":[],"next_page_token":"a+/=&?"})),
        (
            "a+/=&?",
            json!({"inboxes":[{"inbox_id":"found"}],"next_page_token":null}),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path("/v0/inboxes/search"))
            .and(query_param("page_token", token))
            .and(query_param("q", "alpha"))
            .respond_with(ResponseTemplate::new(200).set_body_json(page))
            .expect(1)
            .mount(&server)
            .await;
    }
    let output = cli()
        .args([
            "inboxes",
            "search",
            "--q",
            "alpha",
            "--page-token",
            "start",
            "--page-all",
            "--page-delay",
            "0",
            "--format",
            "json",
            "--base-url",
            &server.uri(),
        ])
        .output()
        .await
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let pages: Vec<Value> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[1]["inboxes"][0]["inbox_id"], "found");
    for request in server.received_requests().await.unwrap() {
        assert_eq!(
            request
                .url
                .query_pairs()
                .filter(|(k, _)| k == "page_token")
                .count(),
            1
        );
    }
}

#[tokio::test]
async fn pagination_flags_are_scoped_to_paginated_operations() {
    for (args, expected) in [
        (vec!["inboxes", "messages", "list"], true),
        (vec!["threads", "get"], true),
        (vec!["inboxes", "get"], false),
        (vec!["inboxes", "messages", "send"], false),
    ] {
        let output = cli().args(&args).arg("--help").output().await.unwrap();
        assert!(output.status.success(), "{args:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).contains("--page-all"),
            expected,
            "{args:?}"
        );
    }
}

#[tokio::test]
async fn page_limit_stops_even_with_more_results_and_default_stays_single_page() {
    for flags in [
        vec![],
        vec!["--page-all", "--page-limit", "2", "--page-delay", "0"],
    ] {
        let server = MockServer::start().await;
        let expected = if flags.is_empty() { 1 } else { 2 };
        Mock::given(method("GET"))
            .and(path("/v0/inboxes"))
            .respond_with(|req: &wiremock::Request| {
                let token = if req.url.query().is_none() {
                    "second"
                } else {
                    "third"
                };
                ResponseTemplate::new(200)
                    .set_body_json(json!({"inboxes":[],"next_page_token":token}))
            })
            .expect(expected)
            .mount(&server)
            .await;
        let out = cli()
            .args([
                "inboxes",
                "list",
                "--base-url",
                &server.uri(),
                "--format",
                "json",
            ])
            .args(flags)
            .output()
            .await
            .unwrap();
        assert!(out.status.success());
        let pages: Vec<_> = serde_json::Deserializer::from_slice(&out.stdout)
            .into_iter::<Value>()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(pages.len() as u64, expected);
        assert_eq!(pages[0]["next_page_token"], "second");
    }
}

#[test]
fn require_both_cursor_fields_and_respect_explicit_configuration() {
    use fern_cli_sdk::openapi::{discovery::PaginationConfig, load_openapi_spec};

    let mut spec = json!({
        "openapi":"3.0.1",
        "info":{"title":"AgentMail","version":"1"},
        "components":{"schemas":{"PageToken":{"type":"string"}}},
        "paths":{"/inboxes":{"get":{
            "operationId":"listInboxes",
            "parameters":[{"in":"query","name":"page_token","schema":{"type":"string"}}],
            "responses":{"200":{"description":"OK","content":{"application/json":{
                "schema":{"type":"object","properties":{
                    "inboxes":{"type":"array","items":{"type":"object"}},
                    "next_page_token":{"$ref":"#/components/schemas/PageToken"}
                }}
            }}}}
        }}}
    });
    let parse = |spec: &Value| {
        let doc = load_openapi_spec(&spec.to_string(), "agentmail").unwrap();
        doc.resources
            .values()
            .flat_map(|r| r.methods.values())
            .next()
            .unwrap()
            .pagination
            .clone()
    };
    assert!(
        matches!(parse(&spec),Some(PaginationConfig::Cursor{results,..}) if results=="inboxes")
    );
    let mut missing = spec.clone();
    missing["paths"]["/inboxes"]["get"]["parameters"] = json!([]);
    assert!(parse(&missing).is_none());
    let mut ambiguous = spec.clone();
    let fields = &mut ambiguous["paths"]["/inboxes"]["get"]["responses"]["200"]["content"]
        ["application/json"]["schema"]["properties"];
    fields["other"] = json!({"type":"array","items":{"type":"string"}});
    assert!(parse(&ambiguous).is_none());
    spec["paths"]["/inboxes"]["get"]["x-fern-pagination"] = json!(false);
    assert!(parse(&spec).is_none());
    spec["paths"]["/inboxes"]["get"]["x-fern-pagination"] = json!({
        "cursor":"$request.after","next_cursor":"$response.more","results":"$response.data"
    });
    assert!(matches!(parse(&spec),Some(PaginationConfig::Cursor{cursor,..}) if cursor=="after"));
}
