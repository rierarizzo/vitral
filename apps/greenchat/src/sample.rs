//! In-memory sample data mirroring the original GreenChat demo.

use crate::model::*;
use crate::time;

pub fn current_user() -> UserProfile {
    UserProfile {
        name: "Valeria Cruz".to_string(),
        initials: "VC".to_string(),
        avatar_color: "#B5654A".to_string(),
        about: "Diseñadora de producto · Madrid".to_string(),
        phone: "+34 612 345 678".to_string(),
    }
}

pub fn contacts() -> Vec<Contact> {
    vec![
        Contact {
            name: "Marina Soler".to_string(),
            initials: "MS".to_string(),
            avatar_color: "#2D8A8A".to_string(),
            subtitle: "Diseñadora editorial".to_string(),
            phone: "+34 644 120 331".to_string(),
            about: "Diseñadora editorial. libros, revistas y papel.".to_string(),
        },
        Contact {
            name: "Javier Ortiz".to_string(),
            initials: "JO".to_string(),
            avatar_color: "#B07A1E".to_string(),
            subtitle: "Fotógrafo".to_string(),
            phone: "+34 677 901 224".to_string(),
            about: "Fotógrafo de arquitectura y viajes.".to_string(),
        },
        Contact {
            name: "Paula Gil".to_string(),
            initials: "PG".to_string(),
            avatar_color: "#7A5BA6".to_string(),
            subtitle: "Copywriter".to_string(),
            phone: "+34 633 556 710".to_string(),
            about: "Copywriter. Palabras cortas, ideas largas.".to_string(),
        },
        Contact {
            name: "Tomás Vega".to_string(),
            initials: "TV".to_string(),
            avatar_color: "#3C6E9F".to_string(),
            subtitle: "Desarrollador".to_string(),
            phone: "+34 688 445 902".to_string(),
            about: "Desarrollador front-end y cafetero de fin de semana.".to_string(),
        },
    ]
}

pub fn chats(now: i64) -> Vec<Chat> {
    let today = time::today_start_minutes(now);
    let ago = |minutes: i64| now - minutes;
    let yesterday = |hour: i64, minute: i64| today - 1440 + hour * 60 + minute;
    let days_ago = |days: i64, hour: i64, minute: i64| today - days * 1440 + hour * 60 + minute;

    vec![
        Chat {
            id: "diseno-lanzamiento".to_string(),
            name: "Diseño · Lanzamiento".to_string(),
            initials: "DL".to_string(),
            avatar_color: "#0E7A64".to_string(),
            is_group: true,
            is_online: false,
            subtitle: "4 participantes".to_string(),
            phone: "Grupo · 4 participantes".to_string(),
            about: "Equipo de lanzamiento de GreenChat. Aquí compartimos avances, fechas y detalles del lanzamiento.".to_string(),
            is_pinned: true,
            is_muted: false,
            is_archived: false,
            unread_count: 0,
            pinned_message_preview: Some("Lanzamiento: jueves 18 a las 10:00 h · revisad el checklist antes del miércoles.".to_string()),
            messages: vec![
                incoming_at("Equipo, ya subí la última ronda de pantallas a Figma. ¿Le damos una vuelta juntos?", yesterday(17, 42), "Mateo"),
                outgoing_at("Justo iba a escribirte. Voy a mirar el flujo de conversación ahora mismo.", yesterday(17, 45), MessageStatus::Read),
                incoming("Yo reviso la parte de accesibilidad y os dejo notas antes de comer.", yesterday(17, 47), "Lucía")
                    .with_reply("Valeria", "Justo iba a escribirte…"),
                image(true, "Samples/moodboard.png", "Moodboard final · jade, arena y coral", ago(31), MessageStatus::Read),
                incoming("Me encanta la dirección. El jade le da una calma que no tenía la versión anterior ✨", ago(24), "Mateo")
                    .with_reaction("❤️", 3),
                incoming("Te dejé los últimos ajustes en Figma, sobre todo el espaciado de las burbujas.", ago(10), "Mateo")
                    .with_reply("Valeria", "Moodboard final · jade, arena y coral"),
                voice(true, "0:14", ago(6), MessageStatus::Read),
                incoming_at("¿Lo vemos en una llamada rápida a las 12?", ago(2), "Mateo"),
            ],
            is_typing: false,
        },
        Chat {
            id: "sofia-herrera".to_string(),
            name: "Sofía Herrera".to_string(),
            initials: "SH".to_string(),
            avatar_color: "#C25E40".to_string(),
            is_group: false,
            is_online: true,
            subtitle: "en línea".to_string(),
            phone: "+34 655 210 488".to_string(),
            about: "Ilustradora y amante del café de especialidad. Siempre con un cuaderno encima.".to_string(),
            is_pinned: true,
            is_muted: false,
            is_archived: false,
            unread_count: 2,
            pinned_message_preview: None,
            messages: vec![
                incoming("¡Buenos días! ¿Cómo va el lanzamiento? 🌿", ago(95), ""),
                outgoing("Va tomando forma. Ayer cerramos el moodboard y hoy toca pulir detalles.", ago(91), MessageStatus::Read),
                incoming("Qué bien. Vi un adelanto y me gustó muchísimo el verde.", ago(89), ""),
                outgoing("¡Gracias! Justo pensé en ti para los iconos del mapa.", ago(86), MessageStatus::Read),
                outgoing("Por cierto, probé la cafetería nueva de Malasaña y me acordé de ti.", ago(72), MessageStatus::Delivered),
                image(false, "Samples/cafe.png", "Café de especialidad · Malasaña", ago(70), MessageStatus::Read),
                outgoing("¿Nos vemos mañana para café? ☕", ago(15), MessageStatus::Delivered),
                incoming("¡Me encanta la idea! A las 10:30 me va perfecto ✨", ago(12), ""),
                incoming("Te paso la ubicación en un momento.", ago(11), ""),
            ],
            is_typing: false,
        },
        Chat {
            id: "familia".to_string(),
            name: "Familia ❤️".to_string(),
            initials: "F".to_string(),
            avatar_color: "#B07A1E".to_string(),
            is_group: true,
            is_online: false,
            subtitle: "5 participantes".to_string(),
            phone: "Grupo · 5 participantes".to_string(),
            about: "La familia. Comidas, planes y recordatorios importantes.".to_string(),
            is_pinned: false,
            is_muted: false,
            is_archived: false,
            unread_count: 3,
            pinned_message_preview: None,
            messages: vec![
                incoming_at("¿Alguien sabe a qué hora llega el domingo?", yesterday(20, 15), "Mamá"),
                outgoing("Yo llego sobre las 13:00, llevo el postre.", yesterday(20, 22), MessageStatus::Read),
                incoming_at("Perfecto, yo me encargo de la comida.", ago(48), "Papá"),
                incoming_at("No olvides llamar a la abuela, que la semana pasada no pudo venir.", ago(46), "Mamá"),
                incoming_at("Y decidme si lleváis a alguien más para poner la mesa 🍽️", ago(44), "Mamá"),
            ],
            is_typing: false,
        },
        Chat {
            id: "mateo-rivas".to_string(),
            name: "Mateo Rivas".to_string(),
            initials: "MR".to_string(),
            avatar_color: "#3C6E9F".to_string(),
            is_group: false,
            is_online: false,
            subtitle: "última vez ayer a las 21:14".to_string(),
            phone: "+34 622 184 903".to_string(),
            about: "Diseñador de interacción. Café, tipografía y buenos microdetalles.".to_string(),
            is_pinned: false,
            is_muted: false,
            is_archived: false,
            unread_count: 0,
            pinned_message_preview: None,
            messages: vec![
                incoming_at("¿Viste el último ajuste del onboarding?", yesterday(21, 2), ""),
                outgoing("Sí, queda mucho más limpio. Solo cambiaría el texto del botón.", yesterday(21, 8), MessageStatus::Read),
                voice(false, "0:22", yesterday(21, 10), MessageStatus::Read),
                incoming_at("Jajaja, totalmente. Lo cambio ahora.", yesterday(21, 14), ""),
            ],
            is_typing: false,
        },
        Chat {
            id: "lucia-fernandez".to_string(),
            name: "Lucía Fernández".to_string(),
            initials: "LF".to_string(),
            avatar_color: "#7A5BA6".to_string(),
            is_group: false,
            is_online: false,
            subtitle: "última vez ayer a las 19:02".to_string(),
            phone: "+34 699 340 112".to_string(),
            about: "Ilustradora editorial. Le encantan los murales llenos de color.".to_string(),
            is_pinned: false,
            is_muted: false,
            is_archived: false,
            unread_count: 1,
            pinned_message_preview: None,
            messages: vec![
                image(false, "Samples/mural.png", "Mural · versión final", yesterday(18, 20), MessageStatus::Read),
                outgoing("¡Mil gracias! Me encanta cómo quedó 🙌", yesterday(18, 32), MessageStatus::Read),
                incoming_at("¿Le damos el visto bueno?", yesterday(18, 40), ""),
            ],
            is_typing: false,
        },
        Chat {
            id: "trabajo-producto".to_string(),
            name: "Trabajo · Producto".to_string(),
            initials: "TP".to_string(),
            avatar_color: "#2D8A8A".to_string(),
            is_group: true,
            is_online: false,
            subtitle: "8 participantes".to_string(),
            phone: "Grupo · 8 participantes".to_string(),
            about: "Equipo de producto. Deploys, incidencias y coordinación diaria.".to_string(),
            is_pinned: false,
            is_muted: true,
            is_archived: false,
            unread_count: 0,
            pinned_message_preview: None,
            messages: vec![
                incoming_at("El deploy sale a las 17:00, avisad si veis algo raro.", days_ago(3, 16, 5), "Andrés"),
                outgoing("Revisado el checklist, todo en orden por mi parte.", days_ago(3, 16, 12), MessageStatus::Read),
                incoming_at("Genial, os aviso en cuanto termine.", days_ago(3, 16, 20), "Andrés"),
            ],
            is_typing: false,
        },
        Chat {
            id: "diego-morales".to_string(),
            name: "Diego Morales".to_string(),
            initials: "DM".to_string(),
            avatar_color: "#8C5E3C".to_string(),
            is_group: false,
            is_online: false,
            subtitle: "última vez el viernes a las 12:10".to_string(),
            phone: "+34 611 905 277".to_string(),
            about: "Desarrollador front-end. Siempre dispuesto a ayudar.".to_string(),
            is_pinned: false,
            is_muted: false,
            is_archived: false,
            unread_count: 0,
            pinned_message_preview: None,
            messages: vec![
                outgoing("¿Me pasas el enlace del repositorio cuando puedas?", days_ago(3, 11, 50), MessageStatus::Read),
                incoming_at("Te mando el enlace en un momento.", days_ago(3, 12, 5), ""),
                incoming_at("Ya lo tienes en el correo 👌", days_ago(3, 12, 10), ""),
            ],
            is_typing: false,
        },
        Chat {
            id: "elena-torres".to_string(),
            name: "Elena Torres".to_string(),
            initials: "ET".to_string(),
            avatar_color: "#A84C6E".to_string(),
            is_group: false,
            is_online: false,
            subtitle: "última vez el jueves a las 17:35".to_string(),
            phone: "+34 678 220 145".to_string(),
            about: "Fotógrafa documental. Cuenta historias con luz natural.".to_string(),
            is_pinned: false,
            is_muted: false,
            is_archived: false,
            unread_count: 0,
            pinned_message_preview: None,
            messages: vec![
                incoming_at("¿Viste el mural que pintaron en la plaza?", days_ago(4, 17, 20), ""),
                outgoing("Todavía no, ¡mándame una foto!", days_ago(4, 17, 30), MessageStatus::Read),
                incoming_at("En cuanto pase por allí te la mando 📸", days_ago(4, 17, 35), ""),
            ],
            is_typing: false,
        },
        Chat {
            id: "carlos-nunez".to_string(),
            name: "Carlos Núñez".to_string(),
            initials: "CN".to_string(),
            avatar_color: "#5A7D3A".to_string(),
            is_group: false,
            is_online: false,
            subtitle: "última vez el miércoles a las 19:10".to_string(),
            phone: "+34 600 112 233".to_string(),
            about: "Amigo de la universidad. Ahora vive en Valencia.".to_string(),
            is_pinned: false,
            is_muted: false,
            is_archived: true,
            unread_count: 0,
            pinned_message_preview: None,
            messages: vec![
                incoming_at("¿Al final vienes el finde a Valencia?", days_ago(5, 18, 55), ""),
                outgoing("¡Me encantaría! Te confirmo esta noche.", days_ago(5, 19, 5), MessageStatus::Read),
                incoming_at("Perfecto, hablamos luego.", days_ago(5, 19, 10), ""),
            ],
            is_typing: false,
        },
        Chat {
            id: "club-lectura".to_string(),
            name: "Club de lectura".to_string(),
            initials: "CL".to_string(),
            avatar_color: "#8C6A2F".to_string(),
            is_group: true,
            is_online: false,
            subtitle: "6 participantes".to_string(),
            phone: "Grupo · 6 participantes".to_string(),
            about: "Un libro al mes y muchas ganas de discutirlo.".to_string(),
            is_pinned: false,
            is_muted: false,
            is_archived: true,
            unread_count: 0,
            pinned_message_preview: None,
            messages: vec![
                incoming_at("Propongo «La vegetariana» para el próximo mes.", days_ago(7, 20, 10), "Inés"),
                outgoing("Me apunto, hacía tiempo que quería leerlo.", days_ago(7, 20, 18), MessageStatus::Read),
                incoming_at("¡Genial! Os paso el calendario mañana.", days_ago(7, 20, 25), "Inés"),
            ],
            is_typing: false,
        },
    ]
}

pub fn calls(now: i64) -> Vec<CallRecord> {
    let today = time::today_start_minutes(now);
    let record = |id: &str,
                  name: &str,
                  initials: &str,
                  color: &str,
                  direction,
                  is_video,
                  timestamp,
                  duration: &str| CallRecord {
        id: id.to_string(),
        name: name.to_string(),
        initials: initials.to_string(),
        avatar_color: color.to_string(),
        direction,
        is_video,
        timestamp,
        duration: duration.to_string(),
    };
    vec![
        record(
            "call-1",
            "Sofía Herrera",
            "SH",
            "#C25E40",
            CallDirection::Incoming,
            true,
            now - 38,
            "18 min",
        ),
        record(
            "call-2",
            "Diseño · Lanzamiento",
            "DL",
            "#0E7A64",
            CallDirection::Outgoing,
            false,
            now - 112,
            "24 min",
        ),
        record(
            "call-3",
            "Mateo Rivas",
            "MR",
            "#3C6E9F",
            CallDirection::Missed,
            false,
            today - 1440 + 21 * 60 + 20,
            "",
        ),
        record(
            "call-4",
            "Familia ❤️",
            "F",
            "#B07A1E",
            CallDirection::Incoming,
            false,
            today - 1440 + 13 * 60 + 5,
            "6 min",
        ),
        record(
            "call-5",
            "Lucía Fernández",
            "LF",
            "#7A5BA6",
            CallDirection::Incoming,
            false,
            today - 1440 + 12 * 60 + 40,
            "9 min",
        ),
        record(
            "call-6",
            "Diego Morales",
            "DM",
            "#8C5E3C",
            CallDirection::Missed,
            false,
            today - 2 * 1440 + 18 * 60 + 10,
            "",
        ),
        record(
            "call-7",
            "Elena Torres",
            "ET",
            "#A84C6E",
            CallDirection::Outgoing,
            true,
            today - 4 * 1440 + 17 * 60 + 45,
            "31 min",
        ),
    ]
}

pub fn status_updates() -> Vec<StatusUpdate> {
    vec![
        StatusUpdate {
            id: "status-sofia".to_string(),
            author_name: "Sofía Herrera".to_string(),
            initials: "SH".to_string(),
            avatar_color: "#C25E40".to_string(),
            kind: StatusKind::Photo,
            time_label: "Hace 2 h".to_string(),
            text: "Mañana de domingo 🌊".to_string(),
            image_path: Some("Samples/coast.png".to_string()),
            is_seen: false,
        },
        StatusUpdate {
            id: "status-mateo".to_string(),
            author_name: "Mateo Rivas".to_string(),
            initials: "MR".to_string(),
            avatar_color: "#3C6E9F".to_string(),
            kind: StatusKind::Text,
            time_label: "Hace 4 h".to_string(),
            text: "Diseñar también es quitar lo que sobra.".to_string(),
            image_path: None,
            is_seen: false,
        },
        StatusUpdate {
            id: "status-lucia".to_string(),
            author_name: "Lucía Fernández".to_string(),
            initials: "LF".to_string(),
            avatar_color: "#7A5BA6".to_string(),
            kind: StatusKind::Photo,
            time_label: "Hace 6 h".to_string(),
            text: "Mural terminado en la plaza 🎨".to_string(),
            image_path: Some("Samples/mural.png".to_string()),
            is_seen: false,
        },
        StatusUpdate {
            id: "status-diego".to_string(),
            author_name: "Diego Morales".to_string(),
            initials: "DM".to_string(),
            avatar_color: "#8C5E3C".to_string(),
            kind: StatusKind::Photo,
            time_label: "Ayer".to_string(),
            text: "Café de barrio · domingo tranquilo".to_string(),
            image_path: Some("Samples/cafe.png".to_string()),
            is_seen: true,
        },
    ]
}

fn base_message(
    direction: Direction,
    kind: MessageKind,
    text: &str,
    timestamp: i64,
    sender: &str,
) -> Message {
    Message {
        id: 0,
        direction,
        kind,
        text: text.to_string(),
        timestamp,
        sender_name: sender.to_string(),
        status: MessageStatus::Read,
        image_path: None,
        voice_duration: None,
        reply_author: None,
        reply_preview: None,
        reaction_emoji: None,
        reaction_count: 0,
    }
}

fn incoming(text: &str, timestamp: i64, sender: &str) -> Message {
    base_message(
        Direction::Incoming,
        MessageKind::Text,
        text,
        timestamp,
        sender,
    )
}

fn incoming_at(text: &str, timestamp: i64, sender: &str) -> Message {
    incoming(text, timestamp, sender)
}

fn outgoing(text: &str, timestamp: i64, status: MessageStatus) -> Message {
    let mut message = base_message(Direction::Outgoing, MessageKind::Text, text, timestamp, "");
    message.status = status;
    message
}

fn outgoing_at(text: &str, timestamp: i64, status: MessageStatus) -> Message {
    outgoing(text, timestamp, status)
}

fn image(
    outgoing: bool,
    path: &str,
    caption: &str,
    timestamp: i64,
    status: MessageStatus,
) -> Message {
    let mut message = base_message(
        if outgoing {
            Direction::Outgoing
        } else {
            Direction::Incoming
        },
        MessageKind::Image,
        caption,
        timestamp,
        "",
    );
    message.status = status;
    message.image_path = Some(path.to_string());
    message
}

fn voice(outgoing: bool, duration: &str, timestamp: i64, status: MessageStatus) -> Message {
    let mut message = base_message(
        if outgoing {
            Direction::Outgoing
        } else {
            Direction::Incoming
        },
        MessageKind::VoiceNote,
        "",
        timestamp,
        "",
    );
    message.status = status;
    message.voice_duration = Some(duration.to_string());
    message
}

trait MessageExt {
    fn with_reply(self, author: &str, preview: &str) -> Self;
    fn with_reaction(self, emoji: &str, count: u32) -> Self;
}

impl MessageExt for Message {
    fn with_reply(mut self, author: &str, preview: &str) -> Self {
        self.reply_author = Some(author.to_string());
        self.reply_preview = Some(preview.to_string());
        self
    }

    fn with_reaction(mut self, emoji: &str, count: u32) -> Self {
        self.reaction_emoji = Some(emoji.to_string());
        self.reaction_count = count;
        self
    }
}
