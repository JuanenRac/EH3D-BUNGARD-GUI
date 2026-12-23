// =============================================================================
// EH3D-BUNGARD-GUI - src/serverstop_text.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The words the window says about the stop of a job that runs on the EH3D server, in the eight languages of the program. `{why}` is what the server or the
//! network said.

use eh3d_view::texts::Lang;

fn pick(lang: Lang, row: [&'static str; 8]) -> &'static str {
    match lang {
        Lang::En => row[0],
        Lang::Es => row[1],
        Lang::De => row[2],
        Lang::Fr => row[3],
        Lang::It => row[4],
        Lang::Ja => row[5],
        Lang::Zh => row[6],
        Lang::Pt => row[7],
    }
}

pub fn sending(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Stop sent to the server, waiting for its answer. The machine may still be moving.",
            "Parada enviada al servidor; se espera su respuesta. La máquina puede seguir en movimiento.",
            "Stopp an den Server gesendet, Antwort wird erwartet. Die Maschine kann sich noch bewegen.",
            "Arrêt envoyé au serveur, réponse attendue. La machine peut encore bouger.",
            "Arresto inviato al server, in attesa della risposta. La macchina può essere ancora in movimento.",
            "停止をサーバーに送信し、応答を待っています。機械はまだ動いている可能性があります。",
            "已向服务器发送停止指令，正在等待回应。机器可能仍在运动。",
            "Paragem enviada ao servidor; aguarda-se a resposta. A máquina pode ainda estar em movimento.",
        ],
    )
}

pub fn accepted(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The server took the stop. Waiting for it to confirm that the job has ended; the machine may still be moving.",
            "El servidor ha aceptado la parada. Se espera que confirme el fin del trabajo; la máquina puede seguir en movimiento.",
            "Der Server hat den Stopp angenommen. Warten auf die Bestätigung, dass der Auftrag beendet ist; die Maschine kann sich noch bewegen.",
            "Le serveur a accepté l'arrêt. En attente de la confirmation de la fin du travail ; la machine peut encore bouger.",
            "Il server ha accettato l'arresto. In attesa della conferma che il lavoro è terminato; la macchina può essere ancora in movimento.",
            "サーバーは停止を受け付けました。ジョブの終了確認を待っています。機械はまだ動いている可能性があります。",
            "服务器已接受停止指令。正在等待其确认作业已结束；机器可能仍在运动。",
            "O servidor aceitou a paragem. Aguarda-se a confirmação de que o trabalho terminou; a máquina pode ainda estar em movimento.",
        ],
    )
}

pub fn confirmed(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The server confirms that the job has ended.",
            "El servidor confirma que el trabajo ha terminado.",
            "Der Server bestätigt, dass der Auftrag beendet ist.",
            "Le serveur confirme que le travail est terminé.",
            "Il server conferma che il lavoro è terminato.",
            "サーバーはジョブが終了したことを確認しました。",
            "服务器确认作业已结束。",
            "O servidor confirma que o trabalho terminou.",
        ],
    )
}

pub fn finished(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The server reports that the job had already finished.",
            "El servidor indica que el trabajo ya había finalizado.",
            "Der Server meldet, dass der Auftrag bereits fertig war.",
            "Le serveur indique que le travail était déjà fini.",
            "Il server segnala che il lavoro era già finito.",
            "サーバーによると、ジョブはすでに完了していました。",
            "服务器报告该作业此前已经完成。",
            "O servidor indica que o trabalho já tinha acabado.",
        ],
    )
}

pub fn no_job(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The server reports no job running on this machine.",
            "El servidor indica que no hay ningún trabajo en esta máquina.",
            "Der Server meldet keinen laufenden Auftrag auf dieser Maschine.",
            "Le serveur n'indique aucun travail en cours sur cette machine.",
            "Il server non segnala alcun lavoro in corso su questa macchina.",
            "サーバーによると、この機械で実行中のジョブはありません。",
            "服务器报告这台机器上没有正在运行的作业。",
            "O servidor não indica nenhum trabalho em curso nesta máquina.",
        ],
    )
}

pub fn refused(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "THE SERVER REFUSED THE STOP ({why}). The machine may still be moving: use its emergency stop.",
            "EL SERVIDOR HA RECHAZADO LA PARADA ({why}). La máquina puede seguir en movimiento: use su parada de emergencia.",
            "DER SERVER HAT DEN STOPP ABGELEHNT ({why}). Die Maschine kann sich noch bewegen: Not-Aus an der Maschine benutzen.",
            "LE SERVEUR A REFUSÉ L'ARRÊT ({why}). La machine peut encore bouger : utilisez son arrêt d'urgence.",
            "IL SERVER HA RIFIUTATO L'ARRESTO ({why}). La macchina può essere ancora in movimento: usi il suo arresto di emergenza.",
            "サーバーが停止を拒否しました（{why}）。機械はまだ動いている可能性があります。機械の非常停止を使ってください。",
            "服务器拒绝了停止指令（{why}）。机器可能仍在运动：请使用机器上的急停。",
            "O SERVIDOR RECUSOU A PARAGEM ({why}). A máquina pode ainda estar em movimento: use a paragem de emergência da máquina.",
        ],
    )
}

pub fn no_answer(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "STOP NOT CONFIRMED: the server did not answer ({why}). The machine may still be moving: use its emergency stop.",
            "PARADA NO CONFIRMADA: el servidor no ha respondido ({why}). La máquina puede seguir en movimiento: use su parada de emergencia.",
            "STOPP NICHT BESTÄTIGT: der Server hat nicht geantwortet ({why}). Die Maschine kann sich noch bewegen: Not-Aus an der Maschine benutzen.",
            "ARRÊT NON CONFIRMÉ : le serveur n'a pas répondu ({why}). La machine peut encore bouger : utilisez son arrêt d'urgence.",
            "ARRESTO NON CONFERMATO: il server non ha risposto ({why}). La macchina può essere ancora in movimento: usi il suo arresto di emergenza.",
            "停止は確認できていません：サーバーが応答しません（{why}）。機械はまだ動いている可能性があります。機械の非常停止を使ってください。",
            "停止未获确认：服务器没有回应（{why}）。机器可能仍在运动：请使用机器上的急停。",
            "PARAGEM NÃO CONFIRMADA: o servidor não respondeu ({why}). A máquina pode ainda estar em movimento: use a paragem de emergência da máquina.",
        ],
    )
}

pub fn unconfirmed(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "STOP NOT CONFIRMED: the job has not been seen to end. The machine may still be moving: use its emergency stop.",
            "PARADA NO CONFIRMADA: no se ha visto terminar el trabajo. La máquina puede seguir en movimiento: use su parada de emergencia.",
            "STOPP NICHT BESTÄTIGT: das Ende des Auftrags wurde nicht gesehen. Die Maschine kann sich noch bewegen: Not-Aus an der Maschine benutzen.",
            "ARRÊT NON CONFIRMÉ : la fin du travail n'a pas été constatée. La machine peut encore bouger : utilisez son arrêt d'urgence.",
            "ARRESTO NON CONFERMATO: non si è vista la fine del lavoro. La macchina può essere ancora in movimento: usi il suo arresto di emergenza.",
            "停止は確認できていません：ジョブの終了が確認されていません。機械はまだ動いている可能性があります。機械の非常停止を使ってください。",
            "停止未获确认：尚未看到作业结束。机器可能仍在运动：请使用机器上的急停。",
            "PARAGEM NÃO CONFIRMADA: não se viu o trabalho terminar. A máquina pode ainda estar em movimento: use a paragem de emergência da máquina.",
        ],
    )
}

pub fn lost(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "THE SERVER CANNOT BE FOLLOWED ({why}). The job may still be running: press Stop.",
            "NO SE PUEDE SEGUIR AL SERVIDOR ({why}). El trabajo puede seguir en marcha: pulse Parar.",
            "DEM SERVER KANN NICHT GEFOLGT WERDEN ({why}). Der Auftrag läuft vielleicht noch: Stopp drücken.",
            "IMPOSSIBLE DE SUIVRE LE SERVEUR ({why}). Le travail est peut-être encore en cours : appuyez sur Arrêt.",
            "IMPOSSIBILE SEGUIRE IL SERVER ({why}). Il lavoro può essere ancora in corso: premere Arresta.",
            "サーバーを追跡できません（{why}）。ジョブはまだ実行中の可能性があります。停止を押してください。",
            "无法跟踪服务器（{why}）。作业可能仍在运行：请按停止。",
            "NÃO É POSSÍVEL SEGUIR O SERVIDOR ({why}). O trabalho pode ainda estar em curso: prima Parar.",
        ],
    )
}

/// Added while the window is kept open for a stop that is not confirmed.
pub fn again(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Stop sends it again. Back or closing the window once more leaves without a confirmation.",
            "Parar la envía de nuevo. Volver o cerrar la ventana otra vez sale sin confirmación.",
            "Stopp sendet erneut. Nochmals Zurück oder Fenster schließen verlässt ohne Bestätigung.",
            "Arrêt l'envoie de nouveau. Retour ou fermer encore la fenêtre quitte sans confirmation.",
            "Arresta lo invia di nuovo. Indietro o chiudere ancora la finestra esce senza conferma.",
            "停止でもう一度送信します。もう一度「戻る」かウィンドウを閉じると、確認なしで終了します。",
            "按停止可再次发送。再次返回或关闭窗口将在未确认的情况下退出。",
            "Parar envia de novo. Voltar ou fechar a janela outra vez sai sem confirmação.",
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    type Words = fn(Lang) -> &'static str;

    #[test]
    fn every_sentence_is_written_in_the_eight_languages() {
        let all: [Words; 10] = [
            sending,
            accepted,
            confirmed,
            finished,
            no_job,
            refused,
            no_answer,
            unconfirmed,
            lost,
            again,
        ];
        let langs = [
            Lang::En,
            Lang::Es,
            Lang::De,
            Lang::Fr,
            Lang::It,
            Lang::Ja,
            Lang::Zh,
            Lang::Pt,
        ];
        for words in all {
            let mut seen: Vec<&str> = langs.iter().map(|&l| words(l)).collect();
            let why = words(Lang::En).contains("{why}");
            assert!(seen.iter().all(|s| s.contains("{why}") == why), "{seen:?}");
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), langs.len(), "{seen:?}");
        }
    }
}
