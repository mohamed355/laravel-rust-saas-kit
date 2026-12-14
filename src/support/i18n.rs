//! Server-side message catalog for transactional e-mails (SPEC-024) and privacy notices (SPEC-031).
//! Locales: en-US (fallback), pt-BR, es-ES.

/// Invitation subject.
pub fn invitation_subject(locale: &str, organization: &str) -> String {
    match locale {
        "pt-BR" => format!("Você foi convidado para {organization}"),
        "es-ES" => format!("Te han invitado a {organization}"),
        _ => format!("You've been invited to {organization}"),
    }
}

/// Invitation body.
pub fn invitation_body(locale: &str, organization: &str, role: &str, accept_url: &str) -> String {
    match locale {
        "pt-BR" => format!(
            "Você foi convidado para entrar em {organization} como {role}.\n\nAceite o convite em até 7 dias:\n{accept_url}\n\nSe você não esperava este convite, ignore este e-mail."
        ),
        "es-ES" => format!(
            "Te han invitado a unirte a {organization} como {role}.\n\nAcepta la invitación en un plazo de 7 días:\n{accept_url}\n\nSi no esperabas esta invitación, ignora este correo."
        ),
        _ => format!(
            "You've been invited to join {organization} as {role}.\n\nAccept your invitation within 7 days:\n{accept_url}\n\nIf you weren't expecting this, you can ignore this email."
        ),
    }
}

/// Data export ready subject (SPEC-031).
pub fn export_ready_subject(locale: &str) -> String {
    match locale {
        "pt-BR" => "Sua exportação de dados está pronta".to_string(),
        "es-ES" => "Tu exportación de datos está lista".to_string(),
        _ => "Your data export is ready".to_string(),
    }
}

/// Data export ready body.
pub fn export_ready_body(locale: &str, privacy_url: &str) -> String {
    match locale {
        "pt-BR" => format!(
            "Uma cópia dos seus dados está pronta.\n\nBaixe pela sua página de privacidade antes de expirar:\n{privacy_url}\n\nSe você não pediu uma exportação, proteja sua conta e fale com o responsável."
        ),
        "es-ES" => format!(
            "Una copia de tus datos está lista.\n\nDescárgala desde tu página de privacidad antes de que caduque:\n{privacy_url}\n\nSi no pediste una exportación, protege tu cuenta y contacta con el responsable."
        ),
        _ => format!(
            "A copy of your data is ready.\n\nDownload it from your privacy page before it expires:\n{privacy_url}\n\nIf you did not ask for an export, secure your account and contact the operator."
        ),
    }
}

/// Account deletion requested subject.
pub fn deletion_requested_subject(locale: &str) -> String {
    match locale {
        "pt-BR" => "Recebemos seu pedido de exclusão de conta".to_string(),
        "es-ES" => "Recibimos tu solicitud de eliminación de cuenta".to_string(),
        _ => "We received your account deletion request".to_string(),
    }
}

/// Account deletion requested body.
pub fn deletion_requested_body(locale: &str, grace_days: i64, privacy_url: &str) -> String {
    match locale {
        "pt-BR" => format!(
            "Você pediu para apagarmos sua conta. Ela fica restrita e será apagada em {grace_days} dias.\n\nMudou de ideia? Cancele o pedido até lá:\n{privacy_url}\n\nSe você não fez esse pedido, cancele e proteja sua conta."
        ),
        "es-ES" => format!(
            "Pediste que borráramos tu cuenta. Queda restringida y se eliminará en {grace_days} días.\n\n¿Cambiaste de opinión? Cancela la solicitud hasta entonces:\n{privacy_url}\n\nSi no hiciste esta solicitud, cancélala y protege tu cuenta."
        ),
        _ => format!(
            "You asked us to erase your account. It stays restricted and will be erased in {grace_days} days.\n\nChanged your mind? Cancel the request until then:\n{privacy_url}\n\nIf you did not ask for this, cancel the request and secure your account."
        ),
    }
}

/// Account deletion cancelled subject.
pub fn deletion_cancelled_subject(locale: &str) -> String {
    match locale {
        "pt-BR" => "Seu pedido de exclusão de conta foi cancelado".to_string(),
        "es-ES" => "Tu solicitud de eliminación de cuenta se canceló".to_string(),
        _ => "Your account deletion request was cancelled".to_string(),
    }
}

/// Account deletion cancelled body.
pub fn deletion_cancelled_body(locale: &str, privacy_url: &str) -> String {
    match locale {
        "pt-BR" => format!(
            "O pedido para apagar sua conta foi retirado e ela volta a funcionar normalmente:\n{privacy_url}\n\nSe você não cancelou, proteja sua conta e fale com o responsável."
        ),
        "es-ES" => format!(
            "La solicitud para borrar tu cuenta se retiró y tu cuenta vuelve a funcionar con normalidad:\n{privacy_url}\n\nSi no la cancelaste, protege tu cuenta y contacta con el responsable."
        ),
        _ => format!(
            "The request to erase your account was withdrawn and your account works normally again:\n{privacy_url}\n\nIf you did not cancel it, secure your account and contact the operator."
        ),
    }
}

/// Account deletion blocked subject.
pub fn deletion_blocked_subject(locale: &str) -> String {
    match locale {
        "pt-BR" => "Sua exclusão de conta precisa de atenção".to_string(),
        "es-ES" => "La eliminación de tu cuenta necesita tu atención".to_string(),
        _ => "Your account deletion needs your attention".to_string(),
    }
}

/// Account deletion blocked body. `reason` is an operator-facing English sentence.
pub fn deletion_blocked_body(locale: &str, reason: &str, privacy_url: &str) -> String {
    match locale {
        "pt-BR" => format!(
            "Não foi possível apagar sua conta: {reason}\n\nO pedido está parado e sua conta continua restrita. Cancele o pedido, resolva o problema e peça de novo:\n{privacy_url}"
        ),
        "es-ES" => format!(
            "No pudimos borrar tu cuenta: {reason}\n\nLa solicitud está en pausa y tu cuenta sigue restringida. Cancela la solicitud, resuelve el problema y vuelve a pedirla:\n{privacy_url}"
        ),
        _ => format!(
            "We could not erase your account: {reason}\n\nThe request is on hold and your account stays restricted. Cancel the request, solve the problem and ask again:\n{privacy_url}"
        ),
    }
}

/// E-mail change confirmation subject.
pub fn email_change_subject(locale: &str) -> String {
    match locale {
        "pt-BR" => "Confirme seu novo e-mail".to_string(),
        "es-ES" => "Confirma tu nueva dirección de correo".to_string(),
        _ => "Confirm your new e-mail address".to_string(),
    }
}

/// E-mail change confirmation body.
pub fn email_change_body(locale: &str, confirm_url: &str) -> String {
    match locale {
        "pt-BR" => format!(
            "Alguém pediu para trocar o e-mail da sua conta para este endereço.\n\nConfirme em até 60 minutos:\n{confirm_url}\n\nSe você não fez esse pedido, ignore este e-mail; nada muda."
        ),
        "es-ES" => format!(
            "Alguien pidió cambiar el correo de tu cuenta a esta dirección.\n\nConfirma en un plazo de 60 minutos:\n{confirm_url}\n\nSi no pediste este cambio, ignora este correo; no cambia nada."
        ),
        _ => format!(
            "Someone asked to change the e-mail address of your account to this address.\n\nConfirm within 60 minutes:\n{confirm_url}\n\nIf you did not ask for this, ignore this email; nothing changes."
        ),
    }
}

/// Notice after asking for a data export.
pub fn export_requested_notice(locale: &str) -> String {
    match locale {
        "pt-BR" => "Sua exportação está sendo preparada.".to_string(),
        "es-ES" => "Tu exportación se está preparando.".to_string(),
        _ => "Your export is being prepared.".to_string(),
    }
}

/// Notice after deleting a data export.
pub fn export_deleted_notice(locale: &str) -> String {
    match locale {
        "pt-BR" => "Sua exportação foi excluída.".to_string(),
        "es-ES" => "Tu exportación fue eliminada.".to_string(),
        _ => "Your export was deleted.".to_string(),
    }
}

/// Notice on the login page after asking for the account to be erased.
pub fn deletion_requested_notice(locale: &str) -> String {
    match locale {
        "pt-BR" => "Sua conta será eliminada. Você pode cancelar o pedido até lá.".to_string(),
        "es-ES" => "Tu cuenta se eliminará. Puedes retirar la solicitud hasta entonces.".to_string(),
        _ => "Your account will be erased. You can withdraw until then.".to_string(),
    }
}

/// Notice after withdrawing a deletion request.
pub fn deletion_withdrawn_notice(locale: &str) -> String {
    match locale {
        "pt-BR" => "Seu pedido de exclusão foi cancelado.".to_string(),
        "es-ES" => "Tu solicitud de eliminación fue retirada.".to_string(),
        _ => "Your deletion request was withdrawn.".to_string(),
    }
}
