// =============================================================================
// EH3D-BUNGARD-GUI - src/jog_text.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The words of the question the jog panel asks before the real machine goes to its origin: the first move of the panel (the machine homes before it follows
//! the arrows) and the end of the session (the head is lifted and goes home again); and the warning that the map of the table is a simulated one, so it is not
//! used on the real machine. They live here, beside the program, and are written in its eight languages.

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

/// Asked before the first move: the machine homes before the arrows work.
pub fn ask_begin(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The machine will go to its origin (home) before it follows the arrows. Make sure nothing is in its way. Go to the origin?",
            "La máquina irá a su origen (home) antes de seguir las flechas. Compruebe que no hay nada en su camino. ¿Ir al origen?",
            "Die Maschine fährt zuerst zu ihrem Ursprung (Home), bevor sie den Pfeilen folgt. Prüfen Sie, dass nichts im Weg ist. Zum Ursprung fahren?",
            "La machine ira à son origine (home) avant de suivre les flèches. Vérifiez que rien ne gêne son passage. Aller à l'origine ?",
            "La macchina andrà alla sua origine (home) prima di seguire le frecce. Verifichi che nulla sia sul suo percorso. Andare all'origine?",
            "矢印に従う前に、機械は原点（ホーム）へ移動します。経路に何もないことを確認してください。原点へ移動しますか？",
            "在响应方向键之前，机器将先回到原点（归位）。请确认路径上没有障碍物。回到原点吗？",
            "A máquina irá à sua origem (home) antes de seguir as setas. Confirme que não há nada no seu caminho. Ir à origem?",
        ],
    )
}

/// Asked before the end of the session: the head is lifted and goes back to the origin.
pub fn ask_end(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The machine will lift the head and go back to its origin. Make sure nothing is in its way. Go to the origin?",
            "La máquina levantará el cabezal y volverá a su origen. Compruebe que no hay nada en su camino. ¿Ir al origen?",
            "Die Maschine hebt den Kopf an und fährt zum Ursprung zurück. Prüfen Sie, dass nichts im Weg ist. Zum Ursprung fahren?",
            "La machine relèvera la tête et retournera à son origine. Vérifiez que rien ne gêne son passage. Aller à l'origine ?",
            "La macchina solleverà la testa e tornerà alla sua origine. Verifichi che nulla sia sul suo percorso. Andare all'origine?",
            "機械はヘッドを持ち上げて原点へ戻ります。経路に何もないことを確認してください。原点へ移動しますか？",
            "机器将抬起机头并回到原点。请确认路径上没有障碍物。回到原点吗？",
            "A máquina levantará a cabeça e voltará à sua origem. Confirme que não há nada no seu caminho. Ir à origem?",
        ],
    )
}

/// The button that agrees.
pub fn yes(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Yes, go to the origin",
            "Sí, ir al origen",
            "Ja, zum Ursprung",
            "Oui, aller à l'origine",
            "Sì, vai all'origine",
            "はい、原点へ",
            "是，回到原点",
            "Sim, ir à origem",
        ],
    )
}

/// The button that stays where the machine is.
pub fn no(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "No, stay here",
            "No, quedarse aquí",
            "Nein, hier bleiben",
            "Non, rester ici",
            "No, resta qui",
            "いいえ、このまま",
            "否，留在此处",
            "Não, ficar aqui",
        ],
    )
}

/// Shown on a real link in the window of the table: the map of the simulated probe is not measured or applied there.
pub fn level_simulated(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Simulated data: on the real machine the table is not measured or corrected.",
            "Datos simulados: en la máquina real la mesa no se mide ni se corrige.",
            "Simulierte Daten: an der echten Maschine wird der Tisch nicht gemessen oder korrigiert.",
            "Données simulées : sur la machine réelle, la table n'est ni mesurée ni corrigée.",
            "Dati simulati: sulla macchina reale il tavolo non viene misurato né corretto.",
            "シミュレートされたデータです。実機ではテーブルを測定も補正もしません。",
            "模拟数据：在实体机器上不测量也不修正工作台。",
            "Dados simulados: na máquina real a mesa não é medida nem corrigida.",
        ],
    )
}

/// The notice while a job waits for the head, which is on its way back to the origin after the panel.
pub fn waiting_origin(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Waiting for the head to reach the origin. The job starts then.",
            "Esperando a que el cabezal llegue al origen. Entonces empieza el trabajo.",
            "Warten, bis der Kopf am Ursprung ist. Dann startet der Auftrag.",
            "En attente de la tête à l'origine. Le travail démarre ensuite.",
            "In attesa che la testa arrivi all'origine. Poi il lavoro parte.",
            "ヘッドが原点に着くのを待っています。到着後にジョブを開始します。",
            "正在等待机头回到原点，到达后开始作业。",
            "À espera que a cabeça chegue à origem. O trabalho começa depois.",
        ],
    )
}

/// A file asked to be opened while a job is in hand.
pub fn open_refused(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "A job is in progress: no file can be opened until it ends or is stopped.",
            "Hay un trabajo en curso: no se puede abrir ningún archivo hasta que termine o se detenga.",
            "Ein Auftrag läuft: Es kann keine Datei geöffnet werden, bis er beendet oder gestoppt ist.",
            "Un travail est en cours : aucun fichier ne peut être ouvert avant sa fin ou son arrêt.",
            "Un lavoro è in corso: non si può aprire nessun file finché non termina o viene fermato.",
            "ジョブの実行中は、終了するか停止するまでファイルを開けません。",
            "作业进行中：在作业结束或停止之前无法打开文件。",
            "Há um trabalho em curso: não é possível abrir nenhum ficheiro até este terminar ou ser parado.",
        ],
    )
}

/// Said when the window of the tool rack is closed without loading it.
pub fn rack_left(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The tool rack window was closed: the job was abandoned and will not go on.",
            "Se ha cerrado la ventana del portaherramientas: el trabajo se ha abandonado y no continuará.",
            "Das Fenster des Werkzeugmagazins wurde geschlossen: Der Auftrag wurde abgebrochen und wird nicht fortgesetzt.",
            "La fenêtre du magasin d'outils a été fermée : le travail est abandonné et ne continuera pas.",
            "La finestra del magazzino utensili è stata chiusa: il lavoro è stato abbandonato e non proseguirà.",
            "工具ラックのウィンドウが閉じられました。ジョブは中止され、続行されません。",
            "刀具架窗口已关闭：作业已放弃，不会继续。",
            "A janela do porta-ferramentas foi fechada: o trabalho foi abandonado e não vai continuar.",
        ],
    )
}

/// Said when something is asked that would change the work while the quality check is still running.
pub fn check_running(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The quality check is still looking at the board: wait for its result.",
            "La comprobación de calidad sigue mirando la placa: espere a su resultado.",
            "Die Qualitätsprüfung betrachtet noch die Platine: Warten Sie auf ihr Ergebnis.",
            "Le contrôle qualité examine encore la carte : attendez son résultat.",
            "Il controllo di qualità sta ancora guardando la scheda: attenda il risultato.",
            "品質チェックが基板を確認中です。結果が出るまでお待ちください。",
            "质量检查仍在查看电路板：请等待结果。",
            "A verificação de qualidade ainda está a observar a placa: aguarde o resultado.",
        ],
    )
}

/// Said when the quality check is asked for while the head is moving.
pub fn machine_moving(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The machine is moving: run the quality check when it has stopped.",
            "La máquina se está moviendo: haga la comprobación de calidad cuando esté parada.",
            "Die Maschine bewegt sich: Starten Sie die Qualitätsprüfung, wenn sie steht.",
            "La machine est en mouvement : lancez le contrôle qualité quand elle est arrêtée.",
            "La macchina si sta muovendo: avvii il controllo di qualità quando è ferma.",
            "機械が動いています。停止してから品質チェックを実行してください。",
            "机器正在运动：请在停止后再运行质量检查。",
            "A máquina está em movimento: faça a verificação de qualidade quando estiver parada.",
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_says_the_question_and_both_answers() {
        for lang in Lang::ALL {
            let rows = [
                ask_begin(lang),
                ask_end(lang),
                yes(lang),
                no(lang),
                level_simulated(lang),
                waiting_origin(lang),
                open_refused(lang),
                rack_left(lang),
                check_running(lang),
                machine_moving(lang),
            ];
            for (i, r) in rows.iter().enumerate() {
                assert!(!r.trim().is_empty(), "{} row {i}", lang.code());
            }
            assert_ne!(ask_begin(lang), ask_end(lang), "{}", lang.code());
            assert_ne!(yes(lang), no(lang), "{}", lang.code());
        }
        // the two questions are told differently in every language, and the English one is not copied
        assert_ne!(ask_begin(Lang::Es), ask_begin(Lang::En));
    }
}
