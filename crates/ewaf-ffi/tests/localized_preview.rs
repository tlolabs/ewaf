use ewaf_ffi::request;
use serde_json::{json, Value};

#[test]
fn bounded_year_preview_normalizes_query_and_preserves_plan_metadata() {
    let preview = |search, limit| {
        let input = json!({
            "op": "plan",
            "plan": {"start": "01-01-0001", "end": "12-31-9999", "weekday": 5},
            "search": search,
            "limit": limit
        });
        let response: Value = serde_json::from_str(&request(input.to_string().as_bytes())).unwrap();
        assert_eq!(response["ok"], true);
        assert_eq!(response["value"]["count"], 521_723);
        assert_eq!(response["value"]["requiresConfirmation"], true);
        response["value"]["dates"].clone()
    };
    assert_eq!(preview("", 1), json!(["01-04-0001"]));
    assert_eq!(preview("\u{200f}", 1), json!([]));
    assert_eq!(preview("００００", 200), json!([]));
    for query in ["９９９９", "٩٩٩٩", "99\u{200f}99"] {
        assert_eq!(preview(query, 0), json!([]));
        assert_eq!(preview(query, 1), json!(["01-07-9999"]));
        assert_eq!(preview(query, 200), preview("9999", 200));
    }
}
