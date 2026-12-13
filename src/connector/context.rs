use serde::{Deserialize, Serialize};

use super::chat::{chat_system_message, summary_system_message, Role};

type HistoryTurn = (Role, String, Option<String>);

const MESSAGE_OVERHEAD: usize = 12;
const REQUEST_OVERHEAD: usize = 320;
const SUMMARY_TOKENS: usize = 768;
const MIN_OUTPUT_TOKENS: usize = 128;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextSummary {
    /// The number of transcript messages covered, including both roles.
    pub through: usize,
    pub text: String,
}

pub struct ContextPlan {
    pub turns: Vec<(Role, String)>,
    pub summary: Option<ContextSummary>,
    pub output_tokens: usize,
    pub input_tokens: usize,
    summary_budget: usize,
    input_without_summary: usize,
}

impl ContextPlan {
    pub fn active_summary(&self) -> Option<&str> {
        let summary = &self.summary.as_ref()?.text;
        (!summary.is_empty() && summary_tokens(summary) <= self.summary_budget).then_some(summary)
    }

    pub fn apply_summary(&mut self, text: String) -> bool {
        if !self.summary_fits(&text) {
            return false;
        }
        let Some(summary) = &mut self.summary else {
            return false;
        };
        self.input_tokens = self.input_without_summary + summary_tokens(&text);
        summary.text = text;
        true
    }

    pub fn summary_fits(&self, text: &str) -> bool {
        !text.trim().is_empty() && summary_tokens(text) <= self.summary_budget
    }
}

pub struct SummaryRequest {
    pub prior_summary: Option<String>,
    /// An empty batch can shrink an existing checkpoint without advancing it.
    pub batches: Vec<Vec<(Role, String)>>,
    pub output_tokens: usize,
}

// shortcut: Token counts vary by tokenizer. Reserve chat/tool overhead and
// estimate ASCII letters/spaces at two bytes per token, other bytes at one.
// Upgrade to provider tokenizers or a token-count API where available.
fn estimate(text: &str) -> usize {
    let cheap = text
        .bytes()
        .filter(|byte| byte.is_ascii_alphabetic() || *byte == b' ')
        .count();
    cheap.div_ceil(2) + text.len() - cheap
}

fn message_tokens(text: &str) -> usize {
    estimate(text) + MESSAGE_OVERHEAD
}

fn summary_tokens(text: &str) -> usize {
    estimate(&chat_system_message(Some(text))) - estimate(&chat_system_message(None))
}

fn previous_summary<'a>(
    history: &[HistoryTurn],
    previous: Option<&'a ContextSummary>,
    latest_user: usize,
) -> Option<&'a ContextSummary> {
    previous.filter(|summary| {
        summary.through > 0
            && summary.through <= latest_user
            && history[summary.through].0 == Role::User
            && !summary.text.trim().is_empty()
    })
}

/// The reply size a normal turn asks for. A retry after an output-limit stop
/// asks for more (see [`retry_output`]).
pub fn preferred_output(window: usize) -> usize {
    (window / 8).clamp(MIN_OUTPUT_TOKENS, 2048)
}

/// A larger allowance for the retry of an output-limited turn.
pub fn retry_output(window: usize) -> usize {
    (window / 4).clamp(256, 4096)
}

pub fn plan(
    history: &[HistoryTurn],
    previous: Option<&ContextSummary>,
    window: usize,
    system_prompt: &str,
    image_tokens: usize,
) -> Result<ContextPlan, String> {
    plan_with_output(
        history,
        previous,
        window,
        system_prompt,
        image_tokens,
        preferred_output(window),
    )
}

pub fn plan_with_output(
    history: &[HistoryTurn],
    previous: Option<&ContextSummary>,
    window: usize,
    system_prompt: &str,
    image_tokens: usize,
    preferred_output: usize,
) -> Result<ContextPlan, String> {
    let overhead = REQUEST_OVERHEAD + message_tokens(system_prompt) + image_tokens;
    let Some(latest_user) = history.iter().rposition(|turn| turn.0 == Role::User) else {
        return Err("Enter a prompt before sending.".into());
    };
    let latest_tokens: usize = history[latest_user..]
        .iter()
        .map(|turn| message_tokens(&turn.1))
        .sum();
    // Keep the preferred reply when it fits; otherwise shrink the reply to
    // the room left after the required input, and only reject when even the
    // minimum reply no longer fits.
    let available = window.saturating_sub(overhead + latest_tokens);
    let output_tokens = preferred_output.max(MIN_OUTPUT_TOKENS).min(available);
    if output_tokens < MIN_OUTPUT_TOKENS {
        return Err(format!(
            "This prompt exceeds the model's {window}-token context. Shorten it or remove the screenshot."
        ));
    }
    let budget = window - output_tokens;

    let previous = previous_summary(history, previous, latest_user);
    let start = previous.map_or(0, |summary| summary.through);
    let previous_tokens = previous.map_or(0, |summary| summary_tokens(&summary.text));
    // Once over budget, only the recent groups below influence the cut.
    let mut all_tokens = overhead + latest_tokens + previous_tokens;
    for (_, text, _) in &history[start..latest_user] {
        if all_tokens > budget {
            break;
        }
        all_tokens += message_tokens(text);
    }
    let mut retained_tokens = overhead + latest_tokens;
    let mut through = latest_user;
    if all_tokens <= budget {
        through = start;
        retained_tokens = all_tokens - previous_tokens;
    } else {
        // Leave room for a summary and future turns. Cut only before a user message.
        let summary_budget = (budget / 4).min(SUMMARY_TOKENS + 44);
        let target = (budget * 4 / 5).saturating_sub(summary_budget);
        for (index, turn) in history[start..latest_user].iter().enumerate().rev() {
            if turn.0 == Role::User {
                let index = start + index;
                let group_tokens: usize = history[index..through]
                    .iter()
                    .map(|turn| message_tokens(&turn.1))
                    .sum();
                if retained_tokens + group_tokens > target {
                    break;
                }
                through = index;
                retained_tokens += group_tokens;
            }
        }
    }
    let summary_budget = (budget - retained_tokens)
        .min(window / 4)
        .min(SUMMARY_TOKENS + 44);
    let (summary, summary_cost) = if through > start || previous_tokens > summary_budget {
        if summary_budget < summary_tokens("Facts") + 32 {
            return Err("This prompt leaves too little room for earlier chat context. Shorten it or start a new chat.".into());
        }
        (
            Some(ContextSummary {
                through,
                text: String::new(),
            }),
            0,
        )
    } else {
        (previous.cloned(), previous_tokens)
    };
    Ok(ContextPlan {
        turns: history[through..]
            .iter()
            .map(|(role, text, _)| (*role, text.clone()))
            .collect(),
        summary,
        output_tokens,
        input_tokens: retained_tokens + summary_cost,
        summary_budget,
        input_without_summary: retained_tokens,
    })
}

pub fn summary_request(
    history: &[HistoryTurn],
    previous: Option<&ContextSummary>,
    plan: &ContextPlan,
    window: usize,
) -> Result<Option<SummaryRequest>, String> {
    let Some(through) = plan
        .summary
        .as_ref()
        .filter(|summary| summary.text.is_empty())
        .map(|summary| summary.through)
    else {
        return Ok(None);
    };
    let output_tokens = (window / 4)
        .min((plan.summary_budget - summary_tokens("Facts")) / 2)
        .min(SUMMARY_TOKENS);
    let request_overhead =
        128 + message_tokens(&summary_system_message(output_tokens)) + output_tokens;
    // A carried summary has the same JSON escaping here as in the chat system
    // message. Reserve its entire allowed size for subsequent batches.
    let continuation_budget = window.saturating_sub(request_overhead + plan.summary_budget);
    let previous = previous_summary(history, previous, through).filter(|summary| {
        window.saturating_sub(request_overhead + json_string_tokens(&summary.text)) >= 64
    });
    // If a smaller context cannot accommodate the earlier checkpoint, rebuild
    // from the stored transcript, including everything the checkpoint covered.
    let start = previous.map_or(0, |summary| summary.through);
    let mut batches = Vec::new();
    let mut batch = Vec::new();
    let summary_tokens_needed = previous.map_or(0, |summary| json_string_tokens(&summary.text));
    let mut available = window.saturating_sub(request_overhead + summary_tokens_needed);
    for (role, text, _) in &history[start..through] {
        let mut remaining = text.as_str();
        loop {
            let (end, required) = fitting_prefix(remaining, available);
            if end == remaining.len() && required <= available {
                available -= required;
                batch.push((*role, remaining.to_owned()));
                break;
            }
            if batch.is_empty() {
                if end == 0 {
                    return Err("This model's context is too small to summarize earlier messages. Choose a larger context or start a new chat.".into());
                }
                let (prefix, rest) = remaining.split_at(end);
                batch.push((*role, prefix.to_owned()));
                remaining = rest;
            }
            batches.push(std::mem::take(&mut batch));
            available = continuation_budget;
        }
    }
    batches.push(batch);
    Ok(Some(SummaryRequest {
        prior_summary: previous.map(|summary| summary.text.clone()),
        batches,
        output_tokens,
    }))
}

const TRANSCRIPT_ENTRY_OVERHEAD: usize = 36;

fn fitting_prefix(text: &str, available: usize) -> (usize, usize) {
    let mut tokens = TRANSCRIPT_ENTRY_OVERHEAD + 2;
    let mut cheap = false;
    let mut end = 0;
    for (index, c) in text.char_indices() {
        let cost = match c {
            'a'..='z' | 'A'..='Z' | ' ' => {
                cheap = !cheap;
                usize::from(cheap)
            }
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
            '\u{0}'..='\u{1f}' => 6,
            _ => c.len_utf8(),
        };
        if tokens + cost > available {
            break;
        }
        tokens += cost;
        end = index + c.len_utf8();
    }
    (end, tokens)
}

fn json_string_tokens(text: &str) -> usize {
    estimate(&serde_json::to_string(text).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(role: Role, text: impl Into<String>) -> HistoryTurn {
        (role, text.into(), None)
    }

    #[test]
    fn keeps_full_context_when_it_fits() {
        let history = (0..20)
            .map(|index| turn(Role::User, format!("Message {index}")))
            .collect::<Vec<_>>();
        let plan = plan(&history, None, 4096, "Instructions", 0).unwrap();
        assert_eq!(plan.turns.len(), history.len());
        assert!(plan.summary.is_none());
        assert!(plan.input_tokens + plan.output_tokens <= 4096);
    }

    #[test]
    fn shrinks_reply_allowance_before_rejecting_the_prompt() {
        let window = 4096;
        let prompt = "x".repeat(7000);
        let fitted = plan(
            &[turn(Role::User, &prompt)],
            None,
            window,
            "Instructions",
            0,
        )
        .unwrap();
        assert!(fitted.output_tokens < preferred_output(window));
        assert_eq!(fitted.input_tokens + fitted.output_tokens, window);

        let too_big = "x".repeat(7600);
        assert!(plan(
            &[turn(Role::User, &too_big)],
            None,
            window,
            "Instructions",
            0
        )
        .is_err());
    }

    #[test]
    fn batches_preserve_large_multibyte_messages_and_reserve_completion() {
        let older = "🧡見\n\u{1f}\\ and \"quotes\" ".repeat(500);
        let history = [
            turn(Role::User, &older),
            turn(Role::Assistant, "Earlier reply"),
            turn(Role::User, "Latest question"),
        ];
        let window = 2048;
        let mut plan = plan(&history, None, window, "Instructions", 0).unwrap();
        let request = summary_request(&history, None, &plan, window)
            .unwrap()
            .unwrap();
        assert!(request.batches.len() > 1);
        let mut prior = None;
        let mut recovered = String::new();
        for batch in request.batches {
            let transcript: Vec<_> = batch.iter().map(|(role, content)| {
                serde_json::json!({"role": role.as_str(), "content": content})
            }).collect();
            let payload = serde_json::json!({
                "previous_summary": prior,
                "transcript": transcript,
            })
            .to_string();
            assert!(
                message_tokens(&summary_system_message(request.output_tokens))
                    + message_tokens(&payload)
                    + request.output_tokens
                    <= window
            );
            for (_, text) in batch {
                recovered.push_str(&text);
            }
            prior = Some("Remember the user's example.");
        }
        assert_eq!(recovered, format!("{older}Earlier reply"));
        assert!(plan.apply_summary(prior.unwrap().to_owned()));
        assert_eq!(plan.summary.unwrap().through, 2);
        assert!(plan.turns == vec![(Role::User, "Latest question".to_owned())]);
        assert!(plan.input_tokens + plan.output_tokens <= window);
    }

    #[test]
    fn smaller_window_recompacts_previous_checkpoint_without_losing_coverage() {
        let history = [
            turn(Role::User, "Original detail"),
            turn(Role::Assistant, "I will remember it."),
            turn(Role::User, "Next question"),
        ];
        let previous = ContextSummary {
            through: 2,
            text: "記".repeat(160),
        };
        let plan = plan(&history, Some(&previous), 1024, "Instructions", 0).unwrap();
        assert_eq!(plan.summary.as_ref().unwrap().through, 2);
        assert!(plan.active_summary().is_none());
        let request = summary_request(&history, Some(&previous), &plan, 1024)
            .unwrap()
            .unwrap();
        assert!(request.prior_summary.is_none());
        assert_eq!(request.batches.len(), 1);
        assert_eq!(request.batches[0][0].1, "Original detail");
        assert_eq!(request.batches[0][1].1, "I will remember it.");
    }
}
