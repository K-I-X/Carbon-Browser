//! Answers worked out here.

/// A heading or a title that asks something.
pub fn is_question(text: &str) -> bool {
    let text = text.trim();
    let first = crate::words::split(text).into_iter().next().map(|w| w.exact).unwrap_or_default();
    let asks = ["how", "what", "why", "when", "where", "who", "which", "can", "does", "do", "is", "are", "should", "كيف", "ما", "ماذا", "لماذا", "متي", "اين", "من", "هل", "كم"];
    text.ends_with(['?', '؟']) || matches!(first.as_str(), "how" | "why" | "كيف" | "لماذا") || asks.contains(&first.as_str()) && text.ends_with(['?', '؟'])
}
