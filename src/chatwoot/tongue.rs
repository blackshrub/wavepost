//! The language of what the gateway itself writes to the agents in Chatwoot.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// English.
    #[default]
    En,
    /// Indonesian.
    Id,
    /// Portuguese.
    Pt,
    /// Spanish.
    Es,
}

/// English, Indonesian, Portuguese, Spanish.
const LINES: &[[&str; 4]] = &[
    [
        "**Came through an ad:** {0}",
        "**Datang lewat iklan:** {0}",
        "**Veio por um anúncio:** {0}",
        "**Llegó por un anuncio:** {0}",
    ],
    ["Status", "Status", "Status", "Estado"],
    ["Location", "Lokasi", "Localização", "Ubicación"],
    ["Live location", "Lokasi terkini", "Localização em tempo real", "Ubicación en tiempo real"],
    ["Contact: {0}", "Kontak: {0}", "Contato: {0}", "Contacto: {0}"],
    ["Poll: {0}", "Polling: {0}", "Enquete: {0}", "Encuesta: {0}"],
    ["Order", "Pesanan", "Pedido", "Pedido"],
    ["{0} items", "{0} barang", "{0} itens", "{0} artículos"],
    ["Product", "Produk", "Produto", "Producto"],
    [
        "(A message that can be opened once. Only the phone shows it.)",
        "(Pesan sekali lihat. Hanya bisa dibuka di ponsel.)",
        "(Uma mensagem de visualização única. Só o celular a mostra.)",
        "(Un mensaje que se puede abrir una sola vez. Solo se ve en el teléfono.)",
    ],
    [
        "(A message came that cannot be read here. Open WhatsApp on the phone to see it.)",
        "(Ada pesan masuk yang tidak bisa dibaca di sini. Buka WhatsApp di ponsel untuk melihatnya.)",
        "(Chegou uma mensagem que não pode ser lida aqui. Abra o WhatsApp no celular para vê-la.)",
        "(Llegó un mensaje que no se puede leer aquí. Ábrelo en WhatsApp, en el teléfono.)",
    ],
    [
        "(This can only be seen on the phone: {0})",
        "(Ini hanya bisa dilihat di ponsel: {0})",
        "(Isto só pode ser visto no celular: {0})",
        "(Esto solo se puede ver en el teléfono: {0})",
    ],
    ["**Edited:** {0}", "**Diedit:** {0}", "**Editada:** {0}", "**Editado:** {0}"],
    [
        "This message was deleted on WhatsApp.",
        "Pesan ini sudah dihapus di WhatsApp.",
        "Esta mensagem foi apagada no WhatsApp.",
        "Este mensaje se eliminó en WhatsApp.",
    ],
    ["{0} reacted with {1}", "{0} memberi reaksi {1}", "{0} reagiu com {1}", "{0} reaccionó con {1}"],
    ["{0} pinned this message.", "{0} menyematkan pesan ini.", "{0} fixou esta mensagem.", "{0} fijó este mensaje."],
    [
        "{0} unpinned this message.",
        "{0} melepas sematan pesan ini.",
        "{0} desafixou esta mensagem.",
        "{0} dejó de fijar este mensaje.",
    ],
    [
        "A call came in. It was declined, because this number takes no calls.",
        "Ada telepon masuk. Panggilan ditolak karena nomor ini tidak menerima telepon.",
        "Chegou uma ligação. Ela foi recusada, porque este número não atende ligações.",
        "Entró una llamada. Se rechazó, porque este número no atiende llamadas.",
    ],
    [
        "A video call came in. It was declined, because this number takes no calls.",
        "Ada panggilan video masuk. Panggilan ditolak karena nomor ini tidak menerima telepon.",
        "Chegou uma chamada de vídeo. Ela foi recusada, porque este número não atende ligações.",
        "Entró una videollamada. Se rechazó, porque este número no atiende llamadas.",
    ],
    ["A call was missed.", "Ada telepon tak terjawab.", "Houve uma ligação perdida.", "Hubo una llamada perdida."],
    [
        "A video call was missed.",
        "Ada panggilan video tak terjawab.",
        "Houve uma chamada de vídeo perdida.",
        "Hubo una videollamada perdida.",
    ],
    [
        "This message was not sent to WhatsApp. {0}",
        "Pesan ini tidak terkirim ke WhatsApp. {0}",
        "Esta mensagem não foi enviada ao WhatsApp. {0}",
        "Este mensaje no se envió a WhatsApp. {0}",
    ],
    [
        "WhatsApp did not say why.",
        "WhatsApp tidak menyebutkan sebabnya.",
        "O WhatsApp não disse o motivo.",
        "WhatsApp no dijo por qué.",
    ],
    ["_Forwarded_", "_Diteruskan_", "_Encaminhada_", "_Reenviado_"],
    ["not brought along", "tidak ikut dibawa", "não foi trazido", "no se trajo"],
    [
        "too large for Chatwoot, {0} MB",
        "terlalu besar untuk Chatwoot, {0} MB",
        "grande demais para o Chatwoot, {0} MB",
        "demasiado grande para Chatwoot, {0} MB",
    ],
    [
        "this file could not be fetched from WhatsApp",
        "berkas ini tidak bisa diambil dari WhatsApp",
        "não foi possível buscar este arquivo no WhatsApp",
        "no se pudo traer este archivo de WhatsApp",
    ],
    ["This number", "Nomor ini", "Este número", "Este número"],
    ["{0} and {1}", "{0} dan {1}", "{0} e {1}", "{0} y {1}"],
    ["Somebody", "Seseorang", "Alguém", "Alguien"],
    ["You", "Anda", "Você", "Usted"],
    [
        "This number is in the group now.",
        "Nomor ini sekarang ada di grup.",
        "Este número agora está no grupo.",
        "Este número ya está en el grupo.",
    ],
    [
        "{0} added {1} to the group.",
        "{0} menambahkan {1} ke grup.",
        "{0} adicionou ao grupo: {1}.",
        "{0} agregó al grupo a {1}.",
    ],
    ["{0} joined the group.", "{0} bergabung ke grup.", "Entrou no grupo: {0}.", "Se unió al grupo: {0}."],
    [
        "{0} removed {1} from the group.",
        "{0} mengeluarkan {1} dari grup.",
        "{0} removeu do grupo: {1}.",
        "{0} sacó del grupo a {1}.",
    ],
    ["{0} left the group.", "{0} keluar dari grup.", "Saiu do grupo: {0}.", "Salió del grupo: {0}."],
    [
        "{0}: now an admin of the group.",
        "{0}: sekarang admin grup.",
        "{0}: agora admin do grupo.",
        "{0}: ahora admin del grupo.",
    ],
    [
        "{0}: now an admin of the group, by {1}.",
        "{0}: sekarang admin grup, oleh {1}.",
        "{0}: agora admin do grupo, por {1}.",
        "{0}: ahora admin del grupo, por {1}.",
    ],
    [
        "{0}: no admin of the group any more.",
        "{0}: bukan admin grup lagi.",
        "{0}: não é mais admin do grupo.",
        "{0}: ya no es admin del grupo.",
    ],
    [
        "{0}: no admin of the group any more, by {1}.",
        "{0}: bukan admin grup lagi, oleh {1}.",
        "{0}: não é mais admin do grupo, por {1}.",
        "{0}: ya no es admin del grupo, por {1}.",
    ],
    [
        "Asks to join the group: {0}.",
        "Minta bergabung ke grup: {0}.",
        "Pede para entrar no grupo: {0}.",
        "Pide unirse al grupo: {0}.",
    ],
    [
        "No longer asks to join the group: {0}.",
        "Tidak lagi minta bergabung ke grup: {0}.",
        "Não pede mais para entrar no grupo: {0}.",
        "Ya no pide unirse al grupo: {0}.",
    ],
    [
        "This number is no longer linked with WhatsApp.",
        "Nomor ini tidak lagi tertaut dengan WhatsApp.",
        "Este número não está mais conectado ao WhatsApp.",
        "Este número ya no está vinculado con WhatsApp.",
    ],
    [
        "This number is stopped in WavePost.",
        "Nomor ini dihentikan di WavePost.",
        "Este número está parado no WavePost.",
        "Este número está detenido en WavePost.",
    ],
    [
        "This number is not connected to WhatsApp right now.",
        "Nomor ini sedang tidak terhubung ke WhatsApp.",
        "Este número não está conectado ao WhatsApp agora.",
        "Este número no está conectado a WhatsApp ahora.",
    ],
    [
        "{0} Answers wait and go out when it is back.",
        "{0} Balasan menunggu dan terkirim begitu nomor ini kembali.",
        "{0} As respostas esperam e saem quando ele voltar.",
        "{0} Las respuestas esperan y salen cuando vuelva.",
    ],
    [
        "To link it again, open {0} next to the phone. The link works once, for a day.",
        "Untuk menautkannya lagi, buka {0} di dekat ponselnya. Tautan ini berlaku sekali, selama sehari.",
        "Para conectar de novo, abra {0} perto do celular. O link funciona uma vez, por um dia.",
        "Para vincularlo de nuevo, abre {0} junto al teléfono. El enlace sirve una vez, durante un día.",
    ],
    [
        "This number is linked with WhatsApp again. The answers that waited go out now.",
        "Nomor ini tertaut lagi dengan WhatsApp. Balasan yang menunggu dikirim sekarang.",
        "Este número está conectado ao WhatsApp de novo. As respostas que esperavam saem agora.",
        "Este número está vinculado con WhatsApp otra vez. Las respuestas que esperaban salen ahora.",
    ],
];

impl Language {
    /// An English line in this language, with these in the places of `{0}` and `{1}`.
    pub fn say(self, line: &str, with: &[&str]) -> String {
        let found = LINES.iter().find(|all| all[0] == line);
        debug_assert!(found.is_some(), "no other language knows {line:?}");
        let mut rest = found.map_or(line, |all| all[self as usize]);
        // One pass, so that a name with such a sign in it stays what it is.
        let mut out = String::with_capacity(rest.len() + 32);
        while let Some(at) = rest.find('{') {
            let place = rest.as_bytes().get(at + 1).map_or(usize::MAX, |b| usize::from(b.wrapping_sub(b'0')));
            out.push_str(&rest[..at]);
            out.push_str(with.get(place).copied().unwrap_or_default());
            rest = rest.get(at + 3..).unwrap_or_default();
        }
        out + rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_line_with_the_same_places() {
        for all in LINES {
            for one in all {
                assert!(!one.is_empty(), "{}", all[0]);
                for place in ["{0}", "{1}"] {
                    assert_eq!(one.contains(place), all[0].contains(place), "{one}");
                }
            }
        }
        // What the program says is in the list, and nothing else is.
        let texts = [include_str!("to.rs"), include_str!("from.rs"), include_str!("words.rs")].concat();
        for all in LINES {
            assert!(texts.contains(&format!("\"{}\"", all[0])), "nobody says {:?}", all[0]);
        }
    }

    #[test]
    fn a_name_is_never_taken_for_a_place() {
        assert_eq!(Language::Id.say("{0} and {1}", &["{1}", "Budi"]), "{1} dan Budi");
        assert_eq!(Language::Es.say("Order", &[]), "Pedido");
    }
}
