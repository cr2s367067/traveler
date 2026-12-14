//! Spec FR-012: the server never calls an LLM; the user's assistant does the reasoning.
//! Fails if any LLM client crate shows up anywhere in the dependency tree.

const LLM_CRATES: &[&str] = &[
    "async-openai",
    "openai",
    "openai-api-rs",
    "anthropic",
    "anthropic-sdk",
    "misanthropy",
    "ollama-rs",
    "genai",
    "llm",
    "langchain-rust",
    "rig-core",
    "mistralai-client",
    "google-generative-ai-rs",
];

#[test]
fn no_llm_client_crates() {
    let lock =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).unwrap();
    let found: Vec<_> = lock
        .lines()
        .filter_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"'))
        .filter(|name| LLM_CRATES.contains(name))
        .collect();
    assert!(found.is_empty(), "LLM client crates found: {found:?}");
}
