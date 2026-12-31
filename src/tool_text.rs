// =============================================================================
// EH3D-BUNGARD-GUI - src/tool_text.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The words of the window that adds a hole, a line or a text by hand, of the window that works the spindle and tries the tool changer by hand,
//! and of the line a mirror was made about. In the eight languages of the program, in the order en, es, de, fr, it, ja, zh, pt.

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

macro_rules! words {
    ($($(#[$doc:meta])* $name:ident: $row:expr;)*) => {
        $($(#[$doc])* pub fn $name(lang: Lang) -> &'static str {
            pick(lang, $row)
        })*
    };
}

words! {
    move_stop_hint: [
        "To move the emergency button, drag the handle beside it while the machine is at rest.",
        "Para mover el botón de emergencia, arrastre el tirador de al lado con la máquina parada.",
        "Zum Verschieben des Not-Aus-Knopfs bei stehender Maschine den Griff daneben ziehen.",
        "Pour déplacer le bouton d'urgence, faites glisser la poignée à côté, machine à l'arrêt.",
        "Per spostare il pulsante di emergenza, trascini la maniglia accanto a macchina ferma.",
        "非常停止ボタンの移動は、機械の停止中に横のハンドルをドラッグします。",
        "移动急停按钮：在机器停止时拖动旁边的手柄。",
        "Para mover o botão de emergência, arraste a pega ao lado com a máquina parada.",
    ];
    add_title: ["Add by hand", "Añadir a mano", "Von Hand hinzufügen", "Ajouter à la main", "Aggiungi a mano", "手動で追加", "手动添加", "Adicionar à mão"];
    hole: ["Hole", "Taladro", "Bohrung", "Perçage", "Foro", "穴", "钻孔", "Furo"];
    line: ["Line", "Línea", "Linie", "Ligne", "Linea", "線", "线段", "Linha"];
    text: ["Text", "Texto", "Text", "Texte", "Testo", "文字", "文字", "Texto"];
    start_x: ["Start X", "X inicial", "Anfang X", "X de départ", "X iniziale", "始点 X", "起点 X", "X inicial"];
    start_y: ["Start Y", "Y inicial", "Anfang Y", "Y de départ", "Y iniziale", "始点 Y", "起点 Y", "Y inicial"];
    end_x: ["End X", "X final", "Ende X", "X d'arrivée", "X finale", "終点 X", "终点 X", "X final"];
    end_y: ["End Y", "Y final", "Ende Y", "Y d'arrivée", "Y finale", "終点 Y", "终点 Y", "Y final"];
    diameter: ["Diameter", "Diámetro", "Durchmesser", "Diamètre", "Diametro", "直径", "直径", "Diâmetro"];
    height: ["Letter height", "Altura de letra", "Schrifthöhe", "Hauteur des lettres", "Altezza lettere", "文字の高さ", "字高", "Altura da letra"];
    pen: ["Tool of the routing", "Herramienta de fresado", "Fräswerkzeug", "Outil de fraisage", "Utensile di fresatura", "切削工具", "铣削刀具", "Ferramenta de fresagem"];
    add: ["Add", "Añadir", "Hinzufügen", "Ajouter", "Aggiungi", "追加", "添加", "Adicionar"];
    close: ["Close", "Cerrar", "Schließen", "Fermer", "Chiudi", "閉じる", "关闭", "Fechar"];
    add_hint: [
        "Places are those of the table. The files you opened are not changed, and Undo takes it away.",
        "Las posiciones son las de la mesa. Los archivos abiertos no se modifican y Deshacer lo quita.",
        "Die Positionen sind die des Tisches. Die geöffneten Dateien bleiben unverändert, Rückgängig entfernt es.",
        "Les positions sont celles de la table. Les fichiers ouverts ne changent pas et Annuler le retire.",
        "Le posizioni sono quelle del tavolo. I file aperti non cambiano e Annulla lo toglie.",
        "位置はテーブル上の座標です。開いたファイルは変更されず、「元に戻す」で取り消せます。",
        "位置为工作台坐标。打开的文件不会被修改，撤销即可去掉。",
        "As posições são as da mesa. Os ficheiros abertos não são alterados e Anular retira-o.",
    ];
    added: ["Added.", "Añadido.", "Hinzugefügt.", "Ajouté.", "Aggiunto.", "追加しました。", "已添加。", "Adicionado."];
    not_added: [
        "It could not be added: the file of the job cannot be written again.",
        "No se ha podido añadir: el archivo del trabajo no se puede volver a escribir.",
        "Nicht hinzugefügt: Die Auftragsdatei kann nicht neu geschrieben werden.",
        "Ajout impossible : le fichier du travail ne peut pas être réécrit.",
        "Non è stato possibile aggiungerlo: il file del lavoro non si può riscrivere.",
        "追加できませんでした。ジョブのファイルを書き直せません。",
        "无法添加：作业文件无法重新写入。",
        "Não foi possível adicionar: o ficheiro do trabalho não pode ser reescrito.",
    ];
    bad_number: [
        "Check the numbers.", "Revise los números.", "Bitte die Zahlen prüfen.", "Vérifiez les nombres.",
        "Controlli i numeri.", "数値を確認してください。", "请检查数值。", "Verifique os números.",
    ];
    outside: [
        "It would fall outside the table.", "Quedaría fuera de la mesa.", "Es läge außerhalb des Tisches.",
        "Cela sortirait de la table.", "Finirebbe fuori dal tavolo.", "テーブルの外になります。", "将超出工作台。", "Ficaria fora da mesa.",
    ];
    empty_text: ["Type the text.", "Escriba el texto.", "Bitte den Text eingeben.", "Saisissez le texte.", "Scriva il testo.", "文字を入力してください。", "请输入文字。", "Escreva o texto."];
    long_text: [
        "The text is too long (64 characters at most).", "El texto es demasiado largo (64 caracteres como máximo).",
        "Der Text ist zu lang (höchstens 64 Zeichen).", "Le texte est trop long (64 caractères au plus).",
        "Il testo è troppo lungo (64 caratteri al massimo).", "文字が長すぎます（最大64文字）。", "文字过长（最多 64 个字符）。",
        "O texto é demasiado longo (64 caracteres no máximo).",
    ];
    missing_char: [
        "The milling font does not have this character:", "La fuente de fresado no tiene este carácter:",
        "Die Frässchrift hat dieses Zeichen nicht:", "La police de fraisage n'a pas ce caractère :",
        "Il carattere di fresatura non ha questo segno:", "彫刻用フォントにない文字です：", "铣削字体中没有该字符：",
        "A letra de fresagem não tem este carácter:",
    ];
    mirrored_on_pins: [
        "Mirrored about the fixing holes.", "Espejado sobre los agujeros de fijación.", "An den Passbohrungen gespiegelt.",
        "Retourné autour des trous de fixation.", "Specchiato sui fori di fissaggio.", "固定穴を軸に反転しました。",
        "已按定位孔镜像。", "Espelhado sobre os furos de fixação.",
    ];
    mirrored_on_middle: [
        "No fixing holes found: mirrored about the middle of the job.",
        "No hay agujeros de fijación: espejado sobre el centro del trabajo.",
        "Keine Passbohrungen: an der Mitte der Arbeit gespiegelt.",
        "Aucun trou de fixation : retourné autour du centre du travail.",
        "Nessun foro di fissaggio: specchiato sul centro del lavoro.",
        "固定穴がないため、ジョブの中心で反転しました。",
        "未找到定位孔：已按作业中心镜像。",
        "Sem furos de fixação: espelhado sobre o centro do trabalho.",
    ];
    hand_title: ["Spindle and tool changer", "Husillo y cambiador", "Spindel und Werkzeugwechsler", "Broche et changeur d'outils", "Mandrino e cambio utensile", "スピンドルと工具交換装置", "主轴与换刀装置", "Fuso e trocador de ferramentas"];
    speed: ["Speed (rpm)", "Velocidad (rpm)", "Drehzahl (U/min)", "Vitesse (tr/min)", "Velocità (giri/min)", "回転数 (rpm)", "转速 (rpm)", "Velocidade (rpm)"];
    spindle_on: ["Spindle on", "Encender husillo", "Spindel ein", "Démarrer la broche", "Accendi mandrino", "スピンドル ON", "启动主轴", "Ligar o fuso"];
    spindle_off: ["Spindle off", "Apagar husillo", "Spindel aus", "Arrêter la broche", "Spegni mandrino", "スピンドル OFF", "关闭主轴", "Desligar o fuso"];
    try_changer: ["Test the changer", "Probar el cambiador", "Wechsler testen", "Tester le changeur", "Prova il cambio", "交換装置をテスト", "测试换刀装置", "Testar o trocador"];
    pause: ["Pause", "Pausa", "Pause", "Pause", "Pausa", "一時停止", "暂停", "Pausa"];
    go_on: ["Continue", "Continuar", "Fortsetzen", "Continuer", "Continua", "再開", "继续", "Continuar"];
    stop: ["Stop", "Parar", "Stopp", "Arrêt", "Ferma", "停止", "停止", "Parar"];
    ask_spindle: [
        "The spindle of the machine will start. Make sure nothing and nobody touches it. Start it?",
        "El husillo de la máquina se va a encender. Compruebe que nada ni nadie lo toca. ¿Encenderlo?",
        "Die Spindel der Maschine läuft an. Nichts und niemand darf sie berühren. Starten?",
        "La broche de la machine va démarrer. Rien ni personne ne doit la toucher. La démarrer ?",
        "Il mandrino della macchina si accenderà. Nulla e nessuno deve toccarlo. Accenderlo?",
        "機械のスピンドルが回転します。何も誰も触れていないことを確認してください。開始しますか？",
        "机器主轴即将启动。请确认没有任何人或物接触主轴。启动吗？",
        "O fuso da máquina vai arrancar. Confirme que nada nem ninguém lhe toca. Ligar?",
    ];
    ask_changer: [
        "The head will move to the tool rack and take each tool. Make sure the way is clear and the tools are in place. Start?",
        "El cabezal irá al portaherramientas y cogerá cada herramienta. Compruebe que el camino está libre y las herramientas en su sitio. ¿Empezar?",
        "Der Kopf fährt zum Werkzeugmagazin und nimmt jedes Werkzeug. Weg frei und Werkzeuge an ihrem Platz? Starten?",
        "La tête ira au magasin d'outils et prendra chaque outil. Vérifiez que la voie est libre et les outils en place. Démarrer ?",
        "La testa andrà al magazzino utensili e prenderà ogni utensile. Verifichi che la via sia libera e gli utensili al loro posto. Iniziare?",
        "ヘッドが工具ラックへ移動し、各工具を取ります。経路に何もないこと、工具が所定の位置にあることを確認してください。開始しますか？",
        "机头将移动到刀库并依次取刀。请确认路径畅通且刀具就位。开始吗？",
        "A cabeça irá ao magazine de ferramentas e pegará em cada uma. Confirme que o caminho está livre e as ferramentas no lugar. Começar?",
    ];
    ask_go_on: [
        "The head will move again. Make sure the way is clear. Continue?",
        "El cabezal volverá a moverse. Compruebe que el camino está libre. ¿Continuar?",
        "Der Kopf bewegt sich wieder. Ist der Weg frei? Fortsetzen?",
        "La tête va bouger de nouveau. Vérifiez que la voie est libre. Continuer ?",
        "La testa si muoverà di nuovo. Verifichi che la via sia libera. Continuare?",
        "ヘッドが再び動きます。経路に何もないことを確認してください。再開しますか？",
        "机头将再次移动。请确认路径畅通。继续吗？",
        "A cabeça vai mover-se de novo. Confirme que o caminho está livre. Continuar?",
    ];
    no_link: [
        "No machine is connected (the connection is the simulator).", "No hay máquina conectada (la conexión es el simulador).",
        "Keine Maschine verbunden (Verbindung ist der Simulator).", "Aucune machine connectée (la connexion est le simulateur).",
        "Nessuna macchina collegata (la connessione è il simulatore).", "機械が接続されていません（接続はシミュレーターです）。",
        "未连接机器（当前连接为模拟器）。", "Nenhuma máquina ligada (a ligação é o simulador).",
    ];
    no_server: [
        "Not available through the server: connect to the machine or to its node.",
        "No disponible a través del servidor: conéctese a la máquina o a su nodo.",
        "Über den Server nicht verfügbar: Verbinden Sie die Maschine oder ihren Knoten.",
        "Indisponible via le serveur : connectez la machine ou son nœud.",
        "Non disponibile tramite il server: colleghi la macchina o il suo nodo.",
        "サーバー経由では使えません。機械またはノードに直接接続してください。",
        "无法通过服务器使用：请直接连接机器或其节点。",
        "Indisponível através do servidor: ligue à máquina ou ao seu nó.",
    ];
    busy: [
        "Not now: the machine is in use by a job, a check or the jog panel.",
        "Ahora no: la máquina la está usando un trabajo, una comprobación o el panel de movimiento.",
        "Jetzt nicht: Ein Auftrag, eine Prüfung oder das Verfahrfeld nutzt die Maschine.",
        "Pas maintenant : un travail, un contrôle ou le panneau de déplacement utilise la machine.",
        "Non ora: la macchina è usata da un lavoro, un controllo o il pannello di movimento.",
        "今は使えません。ジョブ、検査、または手動移動パネルが機械を使用中です。",
        "现在不可用：作业、检查或点动面板正在使用机器。",
        "Agora não: a máquina está a ser usada por um trabalho, uma verificação ou o painel de movimento.",
    ];
    no_changer: [
        "The machine file does not describe an automatic tool changer.",
        "El archivo de la máquina no describe un cambiador automático de herramientas.",
        "Die Maschinendatei beschreibt keinen automatischen Werkzeugwechsler.",
        "Le fichier de la machine ne décrit pas de changeur d'outils automatique.",
        "Il file della macchina non descrive un cambio utensile automatico.",
        "機械ファイルに自動工具交換装置の設定がありません。",
        "机器文件中未定义自动换刀装置。",
        "O ficheiro da máquina não descreve um trocador automático de ferramentas.",
    ];
    st_starting: ["Connecting…", "Conectando…", "Verbindung wird aufgebaut…", "Connexion…", "Connessione…", "接続中…", "正在连接…", "A ligar…"];
    st_spindle: ["The spindle is running.", "El husillo está en marcha.", "Die Spindel läuft.", "La broche tourne.", "Il mandrino è in moto.", "スピンドル回転中。", "主轴运转中。", "O fuso está a trabalhar."];
    st_changer: ["Testing the changer. Place:", "Probando el cambiador. Puesto:", "Wechsler wird getestet. Platz:", "Test du changeur. Emplacement :", "Prova del cambio. Posto:", "交換装置テスト中。ポット：", "正在测试换刀装置。刀位：", "A testar o trocador. Lugar:"];
    st_paused: ["Paused.", "En pausa.", "Angehalten.", "En pause.", "In pausa.", "一時停止中。", "已暂停。", "Em pausa."];
    st_done: ["Done.", "Terminado.", "Fertig.", "Terminé.", "Finito.", "完了しました。", "已完成。", "Concluído."];
    st_stopped: [
        "Stopped. Check the machine before going on.", "Parado. Revise la máquina antes de seguir.",
        "Gestoppt. Prüfen Sie die Maschine, bevor Sie fortfahren.", "Arrêté. Vérifiez la machine avant de continuer.",
        "Fermato. Controlli la macchina prima di proseguire.", "停止しました。続ける前に機械を確認してください。",
        "已停止。继续前请检查机器。", "Parado. Verifique a máquina antes de continuar.",
    ];
    st_failed: ["It failed:", "Ha fallado:", "Fehlgeschlagen:", "Échec :", "Non riuscito:", "失敗しました：", "失败：", "Falhou:"];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_change_with_the_language() {
        for f in [
            add_title,
            hole,
            mirrored_on_pins,
            ask_spindle,
            ask_changer,
            no_link,
            st_done,
        ] {
            let all: std::collections::BTreeSet<&str> = Lang::ALL.into_iter().map(f).collect();
            assert_eq!(all.len(), 8);
        }
    }
}
