use openai_test;

/// Provider has been IA backend
enum Provider {
    ChatGpt,
    Ollama,
    ClaudeCode,
}

fn main() {
    let _ = openai_test::main();
}
