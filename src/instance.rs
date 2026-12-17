// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - instância única e ativação por protocolo (reminders-check://).
//
// Uma segunda execução do app (por exemplo, ao clicar em um botão de uma
// notificação do Windows, ou ao abrir o atalho com o app já na bandeja) envia
// um comando pela rede local para a instância que já está rodando e encerra.
// Assim nunca ficam duas bandejas abertas ao mesmo tempo.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::Sender;
use std::time::Duration;

use uuid::Uuid;

use crate::notify::NotifyAction;

/// Esquema de URL registrado no sistema para ativar o aplicativo.
pub const PROTOCOL: &str = "reminders-check";
const PORT: u16 = 47823;

/// Interpreta um comando vindo da linha de comando (URL do protocolo) ou da
/// conexão local com a instância principal.
///
/// Formatos aceitos: `reminders-check://open`, `reminders-check://check/<uuid>`,
/// `open`, `check:<uuid>`.
pub fn parse_command(raw: &str) -> Option<NotifyAction> {
    let trimmed = raw.trim().trim_matches('"');
    let lower = trimmed.to_ascii_lowercase();
    let rest = if lower.starts_with("reminders-check://") {
        &trimmed[PROTOCOL.len() + 3..]
    } else if lower.starts_with("reminders-check:") {
        &trimmed[PROTOCOL.len() + 1..]
    } else {
        trimmed
    };
    let rest = rest.trim().trim_matches('/');
    let rest_lower = rest.to_ascii_lowercase();

    if rest_lower == "open" {
        return Some(NotifyAction::Open);
    }
    if let Some(id) = rest_lower
        .strip_prefix("check/")
        .or_else(|| rest_lower.strip_prefix("check:"))
    {
        let id = id.trim().trim_matches('/');
        return Uuid::parse_str(id).ok().map(NotifyAction::Check);
    }
    None
}

fn encode_command(action: &NotifyAction) -> String {
    match action {
        NotifyAction::Open => "open".to_string(),
        NotifyAction::Check(id) => format!("check:{id}"),
    }
}

/// No Windows, quem foi aberto pelo usuário (clique na notificação/atalho)
/// tem permissão para passar o foco para outro processo; avisamos o sistema
/// para que a instância principal consiga trazer a janela para frente.
#[cfg(target_os = "windows")]
fn allow_foreground() {
    use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY};
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
}

/// Tenta entregar o comando para uma instância já em execução.
/// Retorna `true` se a instância principal recebeu o comando.
pub fn forward(action: &NotifyAction) -> bool {
    #[cfg(target_os = "windows")]
    allow_foreground();

    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, PORT));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(400)) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));
    let mut line = encode_command(action);
    line.push('\n');
    stream.write_all(line.as_bytes()).is_ok() && stream.flush().is_ok()
}

/// Inicia a escuta local da instância principal. Erros (porta ocupada por
/// outro programa, por exemplo) apenas desligam a instância única.
pub fn start_listener(action_tx: Sender<NotifyAction>, ctx: egui::Context) {
    let _ = std::thread::Builder::new()
        .name("reminders-single-instance".to_string())
        .spawn(move || {
            let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, PORT)) {
                Ok(listener) => listener,
                Err(_) => return,
            };
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                if reader.read_line(&mut line).is_ok() {
                    if let Some(action) = parse_command(&line) {
                        if action_tx.send(action).is_ok() {
                            ctx.request_repaint();
                        }
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_protocol_commands() {
        let id = Uuid::new_v4();
        assert_eq!(
            parse_command("reminders-check://open"),
            Some(NotifyAction::Open)
        );
        assert_eq!(parse_command("open"), Some(NotifyAction::Open));
        assert_eq!(
            parse_command(&format!("reminders-check://check/{id}")),
            Some(NotifyAction::Check(id))
        );
        assert_eq!(
            parse_command(&format!("check:{id}\n")),
            Some(NotifyAction::Check(id))
        );
        assert_eq!(parse_command("reminders-check://check/invalido"), None);
        assert_eq!(parse_command("--minimized"), None);
    }

    #[test]
    fn encodes_commands() {
        let id = Uuid::new_v4();
        assert_eq!(encode_command(&NotifyAction::Open), "open");
        assert_eq!(
            encode_command(&NotifyAction::Check(id)),
            format!("check:{id}")
        );
    }
}
