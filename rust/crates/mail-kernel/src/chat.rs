//! The conversation with a language model and the text it is sent as.

/// Who speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
}

/// ChatML with what a model needs around it, for example a closed think block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatFormat {
    pub prefix: &'static str,
    pub suffix: &'static str,
}

/// The prompt that makes the model write the next answer.
pub fn render_prompt(messages: &[ChatMessage], format: &ChatFormat) -> String {
    let mut prompt = String::from(format.prefix);
    for message in messages {
        push_start(&mut prompt, message.role);
        push_plain(&mut prompt, message.content.trim());
        prompt.push_str("<|im_end|>\n");
    }
    push_start(&mut prompt, Role::Assistant);
    prompt.push_str(format.suffix);
    prompt
}

fn push_start(prompt: &mut String, role: Role) {
    prompt.push_str("<|im_start|>");
    prompt.push_str(match role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
    });
    prompt.push('\n');
}

/// Mail is written by strangers, and a tokenizer finds control tokens wherever
/// they stand. A space after the bracket makes them ordinary text.
fn push_plain(prompt: &mut String, text: &str) {
    for (at, c) in text.char_indices() {
        prompt.push(c);
        if c == '<' && completes_a_token(&text[at + 1..]) {
            prompt.push(' ');
        }
    }
}

/// Whether the text after a bracket makes a control token of it. They look
/// like `<|name|>`, `<name>`, `</name>` or `<name=`.
fn completes_a_token(text: &str) -> bool {
    if text.starts_with(['|', '\u{ff5c}']) {
        return true;
    }
    let name = text.strip_prefix('/').unwrap_or(text);
    let rest = name.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '-');
    rest.len() < name.len() && rest.starts_with(['>', '='])
}
