use crate::chat_completions::{Message, UserMessage };
use crate::Event;
use crate::EventContainer;

pub fn event_containers_to_messages(containers: &[EventContainer]) -> Vec<Message> {
    containers
        .iter()
        .filter_map(|container| event_to_message(&container.event))
        .collect()
}

pub fn event_to_message(event: &Event) -> Option<Message> {
    match event {
        Event::UserTextSubmission { text } => {
            Some(Message::User(UserMessage {
                role: "user".to_string(),
                content: text.clone(),
            }))
        },
        Event::NonstreamingChatCompletion { chat_completion } => {
            // Extract the assistant message from the chat completion
            chat_completion.choices
                .as_ref()?
                .first()
                .map(|choice| choice.message.clone())
        },
        _ => None,
    }
}
