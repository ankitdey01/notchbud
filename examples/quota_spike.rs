// quota_spike — probe what the saved Groq API key allows: print the
// model catalog and one streamed answer through Groq's OpenAI-compatible
// chat-completions API.
//
//     $env:GROQ_API_KEY = "gsk_..."
//     cargo run --example quota_spike
//
// The key may also come from the island's saved DPAPI blob.

use notchbud::connector::{auth, chat, chat::Msg, chat::Role};

fn api_key() -> String {
    if let Ok(k) = std::env::var("GROQ_API_KEY") {
        if !k.trim().is_empty() {
            return k;
        }
    }
    if let Some(saved) = auth::load_api_key().filter(|saved| !saved.is_custom()) {
        return saved.key;
    }
    eprintln!("set GROQ_API_KEY or save a key in the island first");
    std::process::exit(2);
}

fn main() {
    let key = api_key();
    let Some(connection) = auth::ApiKey::new(&key) else {
        eprintln!("key doesn't look like a Groq API key (it starts with gsk_)");
        std::process::exit(2);
    };

    let models = match auth::list_models(&key) {
        Ok(models) => models,
        Err(error) => {
            println!("request: FAILED — {error}");
            return;
        }
    };
    let names: Vec<_> = models.iter().map(|m| m.slug.as_str()).collect();
    println!("models: {}", names.join(", "));
    let Some(model) = auth::pick_model_from(names) else {
        println!("request: FAILED — No models are available for this Groq API key right now.");
        return;
    };
    println!("trying model {model} …");
    let history = [Msg {
        role: Role::User,
        text: "Reply with the single word: OK".into(),
    }];
    let res = chat::stream_chat(
        &connection,
        &model,
        "quota-spike",
        &history,
        None,
        None,
        1024,
        |ev| match ev {
            chat::StreamEvent::Delta(d) => {
                print!("{d}");
                true
            }
            _ => true,
        },
    );
    println!();
    match res {
        Ok(()) => println!("request: OK (streamed above)"),
        Err(m) => println!("request: FAILED — {m}"),
    }
}
