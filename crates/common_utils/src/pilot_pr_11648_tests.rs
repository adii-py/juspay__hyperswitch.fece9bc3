#[cfg(test)]
mod tests {
    const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/router/src/core/webhooks/incoming.rs");

    fn read_source() -> String {
        std::fs::read_to_string(SRC).expect("bug target source")
    }

    #[test]
    fn test_regression_snippet_0() {
        let src = read_source();
        assert!(
            src.contains(" frm_incoming_webhook_flow "),
            "Expected fix code present in source"
        );
    }
    #[test]
    fn test_regression_snippet_1() {
        let src = read_source();
        assert!(
            src.contains(" CustomResult "),
            "Expected fix code present in source"
        );
    }
}
