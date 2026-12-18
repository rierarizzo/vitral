//! Pure app state and behavior, independent of GPUI.

use crate::domain::sample;
use crate::domain::time;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Incoming,
    Outgoing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageKind {
    Text,
    Image,
    VoiceNote,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MessageStatus {
    Sent,
    Delivered,
    Read,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallDirection {
    Incoming,
    Outgoing,
    Missed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Photo,
    Text,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub id: u64,
    pub direction: Direction,
    pub kind: MessageKind,
    pub text: String,
    pub timestamp: i64,
    pub sender_name: String,
    pub status: MessageStatus,
    pub image_path: Option<String>,
    pub voice_duration: Option<String>,
    pub reply_author: Option<String>,
    pub reply_preview: Option<String>,
    pub reaction_emoji: Option<String>,
    pub reaction_count: u32,
}

impl Message {
    pub fn is_outgoing(&self) -> bool {
        self.direction == Direction::Outgoing
    }

    pub fn is_image(&self) -> bool {
        self.kind == MessageKind::Image
    }

    pub fn is_voice(&self) -> bool {
        self.kind == MessageKind::VoiceNote
    }

    pub fn is_text_message(&self) -> bool {
        self.kind == MessageKind::Text && !self.text.trim().is_empty()
    }

    pub fn has_caption(&self) -> bool {
        self.is_image() && !self.text.trim().is_empty()
    }

    pub fn has_reply(&self) -> bool {
        self.reply_author
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty())
            && self
                .reply_preview
                .as_deref()
                .is_some_and(|v| !v.trim().is_empty())
    }

    pub fn has_reaction(&self) -> bool {
        self.reaction_count > 0
            && self
                .reaction_emoji
                .as_deref()
                .is_some_and(|v| !v.trim().is_empty())
    }

    pub fn show_sender_name(&self, is_group: bool) -> bool {
        is_group && self.direction == Direction::Incoming && !self.sender_name.trim().is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct Chat {
    pub id: String,
    pub name: String,
    pub initials: String,
    pub avatar_color: String,
    pub is_group: bool,
    pub is_online: bool,
    pub subtitle: String,
    pub phone: String,
    pub about: String,
    pub is_pinned: bool,
    pub is_muted: bool,
    pub is_archived: bool,
    pub unread_count: i32,
    pub pinned_message_preview: Option<String>,
    pub messages: Vec<Message>,
    pub is_typing: bool,
}

impl Chat {
    pub fn pinned_message(&self) -> bool {
        self.pinned_message_preview
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty())
    }

    pub fn is_unread(&self) -> bool {
        self.unread_count > 0
    }

    pub fn badge_text(&self) -> String {
        if self.unread_count > 99 {
            "99+".to_string()
        } else {
            self.unread_count.to_string()
        }
    }

    pub fn mark_as_read(&mut self) {
        self.unread_count = 0;
    }

    pub fn header_subtitle(&self) -> String {
        if self.is_typing {
            if self.is_group {
                "alguien está escribiendo…".to_string()
            } else {
                "escribiendo…".to_string()
            }
        } else if self.is_online {
            "en línea".to_string()
        } else {
            self.subtitle.clone()
        }
    }

    pub fn last_activity(&self) -> i64 {
        self.messages
            .iter()
            .map(|m| m.timestamp)
            .max()
            .unwrap_or(i64::MIN)
    }

    pub fn last_message(&self) -> Option<&Message> {
        self.messages.iter().max_by_key(|m| m.timestamp)
    }

    pub fn last_message_preview(&self) -> String {
        let Some(message) = self.last_message() else {
            return String::new();
        };
        let body = match message.kind {
            MessageKind::Image => {
                if message.text.trim().is_empty() {
                    "Foto".to_string()
                } else {
                    format!("Foto · {}", message.text)
                }
            }
            MessageKind::VoiceNote => format!(
                "Nota de voz · {}",
                message.voice_duration.as_deref().unwrap_or("0:00")
            ),
            MessageKind::Text => message.text.clone(),
        };
        if message.is_outgoing() {
            format!("Tú: {body}")
        } else if self.is_group && !message.sender_name.trim().is_empty() {
            format!("{}: {body}", message.sender_name)
        } else {
            body
        }
    }
}

#[derive(Clone, Debug)]
pub struct Contact {
    pub name: String,
    pub initials: String,
    pub avatar_color: String,
    pub subtitle: String,
    pub phone: String,
    pub about: String,
}

#[derive(Clone, Debug)]
pub struct UserProfile {
    pub name: String,
    pub initials: String,
    pub avatar_color: String,
    pub about: String,
    pub phone: String,
}

#[derive(Clone, Debug)]
pub struct CallRecord {
    pub id: String,
    pub name: String,
    pub initials: String,
    pub avatar_color: String,
    pub direction: CallDirection,
    pub is_video: bool,
    pub timestamp: i64,
    pub duration: String,
}

impl CallRecord {
    pub fn detail_text(&self) -> String {
        let kind = if self.is_video {
            "Videollamada"
        } else {
            "Llamada de voz"
        };
        let direction = match self.direction {
            CallDirection::Incoming => "Entrante",
            CallDirection::Outgoing => "Saliente",
            CallDirection::Missed => "Perdida",
        };
        format!("{kind} · {direction}")
    }

    pub fn duration_text(&self) -> String {
        if self.duration.trim().is_empty() {
            String::new()
        } else {
            format!(" · {}", self.duration)
        }
    }
}

#[derive(Clone, Debug)]
pub struct StatusUpdate {
    pub id: String,
    pub author_name: String,
    pub initials: String,
    pub avatar_color: String,
    pub kind: StatusKind,
    pub time_label: String,
    pub text: String,
    pub image_path: Option<String>,
    pub is_seen: bool,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub selected_theme_index: usize,
    pub selected_backdrop_index: usize,
    pub read_receipts_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            selected_theme_index: 0,
            selected_backdrop_index: 1,
            read_receipts_enabled: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatFilter {
    All,
    Unread,
    Pinned,
    Groups,
}

impl ChatFilter {
    pub fn index(self) -> usize {
        match self {
            Self::All => 0,
            Self::Unread => 1,
            Self::Pinned => 2,
            Self::Groups => 3,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Unread,
            2 => Self::Pinned,
            3 => Self::Groups,
            _ => Self::All,
        }
    }
}

pub struct AppModel {
    pub chats: Vec<Chat>,
    pub contacts: Vec<Contact>,
    pub user: UserProfile,
    pub calls: Vec<CallRecord>,
    pub updates: Vec<StatusUpdate>,
    pub settings: Settings,
    pub search_query: String,
    pub active_filter: ChatFilter,
    pub selected_chat: Option<String>,
    pub calls_missed_only: bool,
    next_message_id: u64,
    next_chat_id: u64,
}

impl AppModel {
    pub fn new(now: i64) -> Self {
        let mut model = Self {
            chats: Vec::new(),
            contacts: sample::contacts(),
            user: sample::current_user(),
            calls: sample::calls(now),
            updates: sample::status_updates(),
            settings: Settings::default(),
            search_query: String::new(),
            active_filter: ChatFilter::All,
            selected_chat: None,
            calls_missed_only: false,
            next_message_id: 1,
            next_chat_id: 1,
        };
        model.load_chats(sample::chats(now));
        if let Some(first) = model.visible_chat_ids().into_iter().next() {
            model.selected_chat = Some(first);
        }
        model
    }

    fn load_chats(&mut self, mut chats: Vec<Chat>) {
        for chat in &mut chats {
            chat.messages.sort_by_key(|m| m.timestamp);
            for message in &mut chat.messages {
                message.id = self.next_message_id;
                self.next_message_id += 1;
            }
        }
        self.chats = chats;
    }

    pub fn chat(&self, id: &str) -> Option<&Chat> {
        self.chats.iter().find(|c| c.id == id)
    }

    pub fn selected(&self) -> Option<&Chat> {
        self.selected_chat.as_deref().and_then(|id| self.chat(id))
    }

    pub fn selected_is(&self, id: &str) -> bool {
        self.selected_chat.as_deref() == Some(id)
    }

    pub fn has_active_filter(&self) -> bool {
        self.active_filter != ChatFilter::All || !self.search_query.trim().is_empty()
    }

    pub fn unread_total(&self) -> i32 {
        self.chats
            .iter()
            .filter(|c| !c.is_archived)
            .map(|c| c.unread_count)
            .sum()
    }

    pub fn archived_count(&self) -> usize {
        self.chats.iter().filter(|c| c.is_archived).count()
    }

    pub fn visible_chat_ids(&self) -> Vec<String> {
        let term = time::normalize_for_search(&self.search_query);
        let mut chats: Vec<&Chat> = self
            .chats
            .iter()
            .filter(|c| !c.is_archived)
            .filter(|c| match self.active_filter {
                ChatFilter::All => true,
                ChatFilter::Unread => c.unread_count > 0,
                ChatFilter::Pinned => c.is_pinned,
                ChatFilter::Groups => c.is_group,
            })
            .filter(|c| term.is_empty() || matches_search(c, &term))
            .collect();
        chats.sort_by(|a, b| {
            b.is_pinned
                .cmp(&a.is_pinned)
                .then_with(|| b.last_activity().cmp(&a.last_activity()))
        });
        chats.into_iter().map(|c| c.id.clone()).collect()
    }

    pub fn archived_chat_ids(&self) -> Vec<String> {
        let mut chats: Vec<&Chat> = self.chats.iter().filter(|c| c.is_archived).collect();
        chats.sort_by_key(|c| std::cmp::Reverse(c.last_activity()));
        chats.into_iter().map(|c| c.id.clone()).collect()
    }

    pub fn select_chat(&mut self, id: &str) -> bool {
        let Some(chat) = self.chats.iter_mut().find(|c| c.id == id) else {
            return false;
        };
        if chat.is_archived {
            return false;
        }
        chat.mark_as_read();
        if self.selected_chat.as_deref() == Some(id) {
            return false;
        }
        self.selected_chat = Some(id.to_string());
        true
    }

    pub fn reset_filters(&mut self) {
        self.active_filter = ChatFilter::All;
        self.search_query.clear();
    }

    pub fn toggle_pin(&mut self, id: &str) {
        if let Some(chat) = self.chats.iter_mut().find(|c| c.id == id) {
            chat.is_pinned = !chat.is_pinned;
        }
    }

    pub fn toggle_mute(&mut self, id: &str) {
        if let Some(chat) = self.chats.iter_mut().find(|c| c.id == id) {
            chat.is_muted = !chat.is_muted;
        }
    }

    pub fn toggle_read(&mut self, id: &str) {
        if let Some(chat) = self.chats.iter_mut().find(|c| c.id == id) {
            chat.unread_count = if chat.unread_count > 0 { 0 } else { 1 };
        }
    }

    pub fn archive_chat(&mut self, id: &str) {
        let Some(chat) = self.chats.iter_mut().find(|c| c.id == id) else {
            return;
        };
        if chat.is_archived {
            return;
        }
        chat.is_archived = true;
        if self.selected_chat.as_deref() == Some(id) {
            match self.visible_chat_ids().into_iter().next() {
                Some(next) => {
                    self.select_chat(&next);
                }
                None => self.selected_chat = None,
            }
        }
    }

    pub fn unarchive_chat(&mut self, id: &str) {
        if let Some(chat) = self.chats.iter_mut().find(|c| c.id == id) {
            chat.is_archived = false;
        }
    }

    pub fn start_chat_with(&mut self, contact: &Contact, now: i64) -> String {
        self.reset_filters();
        let existing = self
            .chats
            .iter()
            .position(|c| !c.is_group && c.name.eq_ignore_ascii_case(&contact.name));
        if let Some(index) = existing {
            self.chats[index].is_archived = false;
            let id = self.chats[index].id.clone();
            self.select_chat(&id);
            return id;
        }
        let id = format!("contact-{}", self.next_chat_id);
        self.next_chat_id += 1;
        let message_id = self.next_message_id;
        self.next_message_id += 1;
        let message = Message {
            id: message_id,
            direction: Direction::Outgoing,
            kind: MessageKind::Text,
            text: format!("Hola, {} 👋", time::first_name(&contact.name)),
            timestamp: now,
            sender_name: String::new(),
            status: MessageStatus::Delivered,
            image_path: None,
            voice_duration: None,
            reply_author: None,
            reply_preview: None,
            reaction_emoji: None,
            reaction_count: 0,
        };
        let chat = Chat {
            id: id.clone(),
            name: contact.name.clone(),
            initials: contact.initials.clone(),
            avatar_color: contact.avatar_color.clone(),
            is_group: false,
            is_online: false,
            subtitle: "última vez hoy".to_string(),
            phone: contact.phone.clone(),
            about: contact.about.clone(),
            is_pinned: false,
            is_muted: false,
            is_archived: false,
            unread_count: 0,
            pinned_message_preview: None,
            messages: vec![message],
            is_typing: false,
        };
        self.chats.push(chat);
        self.select_chat(&id);
        id
    }

    pub fn send_message(&mut self, text: &str, now: i64) -> Option<(String, u64)> {
        let id = self.selected_chat.clone()?;
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return None;
        }
        let chat = self.chats.iter_mut().find(|c| c.id == id)?;
        if chat.is_archived {
            return None;
        }
        let message_id = self.next_message_id;
        self.next_message_id += 1;
        chat.messages.push(Message {
            id: message_id,
            direction: Direction::Outgoing,
            kind: MessageKind::Text,
            text: trimmed.to_string(),
            timestamp: now,
            sender_name: String::new(),
            status: MessageStatus::Sent,
            image_path: None,
            voice_duration: None,
            reply_author: None,
            reply_preview: None,
            reaction_emoji: None,
            reaction_count: 0,
        });
        chat.mark_as_read();
        Some((id, message_id))
    }

    pub fn send_photo(&mut self, now: i64) -> Option<(String, u64, bool)> {
        let id = self.selected_chat.clone()?;
        let chat = self.chats.iter_mut().find(|c| c.id == id)?;
        if chat.is_archived {
            return None;
        }
        let (path, caption) = if chat.is_group {
            (
                "Samples/moodboard.png",
                "Moodboard final · jade, arena y coral",
            )
        } else {
            ("Samples/cafe.png", "Café de especialidad · Malasaña")
        };
        let message_id = self.next_message_id;
        self.next_message_id += 1;
        chat.messages.push(Message {
            id: message_id,
            direction: Direction::Outgoing,
            kind: MessageKind::Image,
            text: caption.to_string(),
            timestamp: now,
            sender_name: String::new(),
            status: MessageStatus::Sent,
            image_path: Some(path.to_string()),
            voice_duration: None,
            reply_author: None,
            reply_preview: None,
            reaction_emoji: None,
            reaction_count: 0,
        });
        chat.mark_as_read();
        Some((id, message_id, true))
    }

    pub fn set_outgoing_status(&mut self, chat_id: &str, status: MessageStatus) {
        if let Some(chat) = self.chats.iter_mut().find(|c| c.id == chat_id) {
            for message in &mut chat.messages {
                if message.is_outgoing() && message.status < status {
                    message.status = status;
                }
            }
        }
    }

    pub fn set_typing(&mut self, chat_id: &str, typing: bool) {
        if let Some(chat) = self.chats.iter_mut().find(|c| c.id == chat_id) {
            chat.is_typing = typing;
        }
    }

    pub fn complete_follow_up(
        &mut self,
        chat_id: &str,
        _message_id: u64,
        is_photo: bool,
        now: i64,
        chat_visible: bool,
    ) {
        let Some(chat) = self.chats.iter_mut().find(|c| c.id == chat_id) else {
            return;
        };
        chat.is_typing = false;
        for message in &mut chat.messages {
            if message.is_outgoing() {
                message.status = MessageStatus::Read;
            }
        }
        if chat.is_archived {
            return;
        }
        let sender = if chat.is_group {
            group_reply_sender(&chat.name).to_string()
        } else {
            chat.name.clone()
        };
        let reply = create_reply(chat, is_photo);
        let reply_id = self.next_message_id;
        self.next_message_id += 1;
        chat.messages.push(Message {
            id: reply_id,
            direction: Direction::Incoming,
            kind: MessageKind::Text,
            text: reply,
            timestamp: now,
            sender_name: sender,
            status: MessageStatus::Read,
            image_path: None,
            voice_duration: None,
            reply_author: None,
            reply_preview: None,
            reaction_emoji: None,
            reaction_count: 0,
        });
        if !chat_visible {
            chat.unread_count += 1;
        }
    }

    pub fn reset_demo_data(&mut self, now: i64) {
        self.active_filter = ChatFilter::All;
        self.search_query.clear();
        self.selected_chat = None;
        self.load_chats(sample::chats(now));
        if let Some(first) = self.visible_chat_ids().into_iter().next() {
            self.selected_chat = Some(first);
        }
    }

    pub fn visible_calls(&self) -> Vec<&CallRecord> {
        let mut calls: Vec<&CallRecord> = self
            .calls
            .iter()
            .filter(|c| !self.calls_missed_only || c.direction == CallDirection::Missed)
            .collect();
        calls.sort_by_key(|c| std::cmp::Reverse(c.timestamp));
        calls
    }

    pub fn missed_count(&self) -> usize {
        self.calls
            .iter()
            .filter(|c| c.direction == CallDirection::Missed)
            .count()
    }

    pub fn missed_summary(&self) -> String {
        let count = self.missed_count();
        if count == 1 {
            "1 perdida".to_string()
        } else {
            format!("{count} perdidas")
        }
    }

    pub fn mark_status_seen(&mut self, id: &str) {
        if let Some(update) = self.updates.iter_mut().find(|u| u.id == id) {
            update.is_seen = true;
        }
    }

    pub fn status(&self, id: &str) -> Option<&StatusUpdate> {
        self.updates.iter().find(|u| u.id == id)
    }
}

fn matches_search(chat: &Chat, term: &str) -> bool {
    if time::normalize_for_search(&chat.name).contains(term) {
        return true;
    }
    if time::normalize_for_search(&chat.last_message_preview()).contains(term) {
        return true;
    }
    chat.messages.iter().any(|message| {
        time::normalize_for_search(&message.text).contains(term)
            || time::normalize_for_search(&message.sender_name).contains(term)
    })
}

fn group_reply_sender(chat_name: &str) -> &'static str {
    match chat_name {
        "Diseño · Lanzamiento" => "Mateo",
        "Familia ❤️" => "Mamá",
        "Trabajo · Producto" => "Andrés",
        "Club de lectura" => "Inés",
        _ => "Alex",
    }
}

fn create_reply(chat: &Chat, is_photo: bool) -> String {
    if is_photo {
        return if chat.is_group {
            "¡Quedó precioso! Justo así lo imaginaba 🙌".to_string()
        } else {
            "¡Qué buena foto! Me encanta la luz ✨".to_string()
        };
    }
    if chat.is_group {
        return "¡Buenísimo! Lo hablamos por aquí en un rato 🙌".to_string();
    }
    match chat.name.as_str() {
        "Sofía Herrera" => "¡Me encanta! Mañana te cuento más ☕".to_string(),
        "Mateo Rivas" => "¡Perfecto! Me parece genial ✨".to_string(),
        "Lucía Fernández" => "¡Perfecto! Mil gracias ✨".to_string(),
        "Diego Morales" => "¡Genial! Quedamos así entonces 👍".to_string(),
        "Elena Torres" => "¡Vale! Te mando una foto en cuanto pase.".to_string(),
        "Carlos Núñez" => "Perfecto, hablamos luego.".to_string(),
        _ => "¡Recibido! Te respondo con calma en un momento.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> i64 {
        crate::infrastructure::clock::now_minutes()
    }

    fn chat_id<'a>(model: &'a AppModel, name: &str) -> &'a str {
        &model
            .chats
            .iter()
            .find(|c| c.name == name)
            .expect("chat")
            .id
    }

    #[test]
    fn initial_state_has_expected_unread_archived_and_ordering() {
        let model = AppModel::new(now());
        assert_eq!(model.unread_total(), 6);
        assert_eq!(model.archived_count(), 2);
        let visible = model.visible_chat_ids();
        assert_eq!(
            model.chat(&visible[0]).unwrap().name,
            "Diseño · Lanzamiento"
        );
        assert_eq!(model.chat(&visible[1]).unwrap().name, "Sofía Herrera");
        assert_eq!(model.selected().unwrap().name, "Diseño · Lanzamiento");
    }

    #[test]
    fn search_filters_ignore_accents_and_match_message_text() {
        let mut model = AppModel::new(now());
        model.search_query = "SOFIA".to_string();
        let ids = model.visible_chat_ids();
        assert!(
            ids.iter()
                .any(|id| model.chat(id).unwrap().name == "Sofía Herrera")
        );
        model.search_query = "burbujas".to_string();
        let ids = model.visible_chat_ids();
        assert_eq!(ids.len(), 1);
        assert_eq!(model.chat(&ids[0]).unwrap().name, "Diseño · Lanzamiento");
        model.search_query = "zzzz".to_string();
        assert!(model.visible_chat_ids().is_empty());
        assert!(model.has_active_filter());
    }

    #[test]
    fn filters_split_unread_pinned_and_groups() {
        let mut model = AppModel::new(now());
        model.active_filter = ChatFilter::Unread;
        assert_eq!(model.visible_chat_ids().len(), 3);
        model.active_filter = ChatFilter::Pinned;
        assert_eq!(model.visible_chat_ids().len(), 2);
        model.active_filter = ChatFilter::Groups;
        assert_eq!(model.visible_chat_ids().len(), 3);
        model.reset_filters();
        assert!(!model.has_active_filter());
    }

    #[test]
    fn selecting_marks_read_and_unread_filter_drops_it() {
        let mut model = AppModel::new(now());
        let sofia = chat_id(&model, "Sofía Herrera").to_string();
        model.active_filter = ChatFilter::Unread;
        assert!(model.select_chat(&sofia));
        assert_eq!(model.chat(&sofia).unwrap().unread_count, 0);
        assert!(!model.visible_chat_ids().iter().any(|id| id == &sofia));
        assert_eq!(model.selected_chat.as_deref(), Some(sofia.as_str()));
    }

    #[test]
    fn sending_moves_chat_up_and_sets_status_sent() {
        let mut model = AppModel::new(now());
        let target = chat_id(&model, "Elena Torres").to_string();
        model.select_chat(&target);
        let (id, message_id) = model.send_message("  Hola  ", now()).unwrap();
        assert_eq!(id, target);
        let chat = model.chat(&target).unwrap();
        assert_eq!(chat.last_message().unwrap().text, "Hola");
        assert_eq!(chat.last_message().unwrap().status, MessageStatus::Sent);
        assert_eq!(chat.last_message().unwrap().id, message_id);
        let visible = model.visible_chat_ids();
        let first_unpinned = visible
            .iter()
            .find(|id| !model.chat(id).unwrap().is_pinned)
            .unwrap();
        assert_eq!(first_unpinned, &target);
        model.set_outgoing_status(&target, MessageStatus::Delivered);
        assert_eq!(
            model.chat(&target).unwrap().last_message().unwrap().status,
            MessageStatus::Delivered
        );
        model.set_typing(&target, true);
        assert_eq!(
            model.chat(&target).unwrap().header_subtitle(),
            "escribiendo…"
        );
        model.complete_follow_up(&target, message_id, false, now(), true);
        assert!(!model.chat(&target).unwrap().is_typing);
        assert_eq!(
            model.chat(&target).unwrap().last_message().unwrap().status,
            MessageStatus::Read
        );
        assert_eq!(
            model.chat(&target).unwrap().last_message().unwrap().text,
            "¡Vale! Te mando una foto en cuanto pase."
        );
    }

    #[test]
    fn photo_uses_group_or_contact_sample_and_unread_counts_for_other_chat() {
        let mut model = AppModel::new(now());
        let lanzamiento = chat_id(&model, "Diseño · Lanzamiento").to_string();
        model.select_chat(&lanzamiento);
        let (_, _, is_photo) = model.send_photo(now()).unwrap();
        assert!(is_photo);
        let last = model.chat(&lanzamiento).unwrap().last_message().unwrap();
        assert_eq!(last.image_path.as_deref(), Some("Samples/moodboard.png"));
        let mateo = chat_id(&model, "Mateo Rivas").to_string();
        model.complete_follow_up(&lanzamiento, last.id, true, now(), true);
        // The selected chat does not gain unread; another one would.
        assert_eq!(model.chat(&lanzamiento).unwrap().unread_count, 0);
        model.select_chat(&mateo);
        let (_, msg_id) = model.send_message("Hola", now()).unwrap();
        model.select_chat(&lanzamiento);
        model.complete_follow_up(&mateo, msg_id, false, now(), false);
        assert_eq!(model.chat(&mateo).unwrap().unread_count, 1);
        model.select_chat(&mateo);
        let (_, hidden_msg) = model.send_message("Hola", now()).unwrap();
        model.complete_follow_up(&mateo, hidden_msg, false, now(), false);
        assert_eq!(model.chat(&mateo).unwrap().unread_count, 1);
    }

    #[test]
    fn archiving_reselects_next_and_unread_total_excludes_archived() {
        let mut model = AppModel::new(now());
        let sofia = chat_id(&model, "Sofía Herrera").to_string();
        let before = model.unread_total();
        model.archive_chat(&sofia);
        assert!(model.chat(&sofia).unwrap().is_archived);
        assert_eq!(model.unread_total(), before - 2);
        assert_eq!(model.archived_count(), 3);
        assert!(model.selected_chat.is_some());
        model.unarchive_chat(&sofia);
        assert!(!model.chat(&sofia).unwrap().is_archived);
        assert_eq!(model.unread_total(), before);
        model.archive_chat("diseno-lanzamiento");
        assert_eq!(model.selected_chat.as_deref(), Some(sofia.as_str()));
        assert_eq!(model.chat(&sofia).unwrap().unread_count, 0);
    }

    #[test]
    fn delivered_does_not_downgrade_read_messages() {
        let mut model = AppModel::new(now());
        let target = chat_id(&model, "Elena Torres").to_string();
        model.select_chat(&target);
        let (_, first) = model.send_message("uno", now()).unwrap();
        model.complete_follow_up(&target, first, false, now(), true);
        let (_, second) = model.send_message("dos", now()).unwrap();
        model.set_outgoing_status(&target, MessageStatus::Delivered);
        let messages = &model.chat(&target).unwrap().messages;
        let first = messages.iter().find(|m| m.id == first).unwrap();
        let second = messages.iter().find(|m| m.id == second).unwrap();
        assert_eq!(first.status, MessageStatus::Read);
        assert_eq!(second.status, MessageStatus::Delivered);
    }

    #[test]
    fn completing_a_reply_marks_earlier_messages_read() {
        let mut model = AppModel::new(now());
        let target = chat_id(&model, "Elena Torres").to_string();
        model.select_chat(&target);
        let (_, first) = model.send_message("uno", now()).unwrap();
        let (_, second) = model.send_message("dos", now()).unwrap();
        model.set_outgoing_status(&target, MessageStatus::Delivered);
        for message in model.chat(&target).unwrap().messages.iter().rev().take(2) {
            assert_eq!(message.status, MessageStatus::Delivered);
        }
        model.complete_follow_up(&target, second, false, now(), true);
        for message in model.chat(&target).unwrap().messages.iter().rev().take(2) {
            assert_eq!(message.status, MessageStatus::Read);
        }
        assert!(
            model
                .chat(&target)
                .unwrap()
                .messages
                .iter()
                .any(|m| m.id == first)
        );
    }

    #[test]
    fn new_chat_uses_existing_contact_or_creates_one() {
        let mut model = AppModel::new(now());
        model.active_filter = ChatFilter::Groups;
        model.search_query = "x".to_string();
        let tomas = model.contacts[3].clone();
        let new_id = model.start_chat_with(&tomas, now());
        assert!(!model.has_active_filter());
        assert_eq!(model.selected_chat.as_deref(), Some(new_id.as_str()));
        let chat = model.chat(&new_id).unwrap();
        assert_eq!(chat.name, "Tomás Vega");
        assert_eq!(chat.last_message().unwrap().text, "Hola, Tomás 👋");
        assert_eq!(model.start_chat_with(&tomas, now()), new_id);
        assert_eq!(model.chats.len(), 11);
    }

    #[test]
    fn reset_restores_sample_chats_but_keeps_settings() {
        let mut model = AppModel::new(now());
        model.settings.selected_theme_index = 2;
        model.settings.selected_backdrop_index = 2;
        let id = chat_id(&model, "Elena Torres").to_string();
        model.select_chat(&id);
        model.send_message("x", now());
        model.archive_chat(&id);
        model.reset_demo_data(now());
        assert_eq!(model.chats.len(), 10);
        assert_eq!(model.archived_count(), 2);
        assert_eq!(model.settings.selected_theme_index, 2);
        assert_eq!(model.settings.selected_backdrop_index, 2);
        assert_eq!(model.selected().unwrap().name, "Diseño · Lanzamiento");
    }

    #[test]
    fn calls_filter_and_missed_summary() {
        let mut model = AppModel::new(now());
        assert_eq!(model.visible_calls().len(), 7);
        assert_eq!(model.missed_count(), 2);
        assert_eq!(model.missed_summary(), "2 perdidas");
        model.calls_missed_only = true;
        assert_eq!(model.visible_calls().len(), 2);
        model.mark_status_seen("status-sofia");
        assert!(model.status("status-sofia").unwrap().is_seen);
    }
}
