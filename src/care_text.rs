// =============================================================================
// EH3D-BUNGARD-GUI - src/care_text.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The words the window says when it holds something back to protect the machine or the work of the person. In the eight languages of the program, in the
//! order en, es, de, fr, it, ja, zh, pt.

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
    ($($name:ident: $row:expr;)*) => {
        $(pub fn $name(lang: Lang) -> &'static str {
            pick(lang, $row)
        })*
    };
}

words! {
    job_holds: [
        "A job is in hand: finish or stop it before changing its numbers.",
        "Hay un trabajo en curso: termínelo o párelo antes de cambiar sus valores.",
        "Ein Auftrag läuft oder wartet: erst beenden oder stoppen, dann die Werte ändern.",
        "Un travail est en cours : terminez-le ou arrêtez-le avant de changer ses valeurs.",
        "C'è un lavoro in corso: termini o fermi prima di cambiarne i valori.",
        "ジョブが進行中です。値を変える前に終了または停止してください。",
        "有任务正在进行：请先完成或停止，再修改数值。",
        "Há um trabalho em curso: termine-o ou pare-o antes de mudar os valores.",
    ];
    stopped_real: [
        "Stop sent. The tool may still be in the board. If the machine keeps moving, cut its power.",
        "Parada enviada. La herramienta puede seguir dentro de la placa. Si la máquina sigue moviéndose, corte la corriente.",
        "Stopp gesendet. Das Werkzeug kann noch in der Platine stecken. Bewegt sich die Maschine weiter, Strom abschalten.",
        "Arrêt envoyé. L'outil peut être resté dans la carte. Si la machine bouge encore, coupez le courant.",
        "Arresto inviato. L'utensile può essere ancora nella scheda. Se la macchina si muove ancora, tolga la corrente.",
        "停止を送りました。工具が基板に刺さったままの可能性があります。機械が動き続ける場合は電源を切ってください。",
        "已发送停止。刀具可能仍在电路板中。如果机器仍在运动，请切断电源。",
        "Paragem enviada. A ferramenta pode continuar dentro da placa. Se a máquina continuar a mover-se, corte a corrente.",
    ];
    hold_to_release: [
        "Hold to release",
        "Mantenga pulsado para quitarla",
        "Zum Lösen gedrückt halten",
        "Maintenez appuyé pour le lever",
        "Tenga premuto per sbloccare",
        "長押しで解除",
        "按住以解除",
        "Mantenha premido para libertar",
    ];
    previous_file_stays: [
        "The file loaded before stays.",
        "Se mantiene el archivo cargado antes.",
        "Die zuvor geladene Datei bleibt.",
        "Le fichier chargé auparavant reste.",
        "Rimane il file caricato prima.",
        "前に読み込んだファイルがそのまま残ります。",
        "保留之前载入的文件。",
        "Mantém-se o ficheiro carregado antes.",
    ];
    contour_not_scaled: [
        "The scale correction is applied to the holes only, not to the routing: they will not match.",
        "La corrección de escala se aplica solo a los taladros, no al fresado: no van a casar.",
        "Die Maßstabskorrektur gilt nur für die Bohrungen, nicht für das Fräsen: beides passt nicht zusammen.",
        "La correction d'échelle ne s'applique qu'aux perçages, pas au détourage : ils ne coïncideront pas.",
        "La correzione di scala vale solo per i fori, non per la fresatura: non coincideranno.",
        "スケール補正は穴だけに適用され、切削には適用されません。位置が一致しません。",
        "比例校正只用于钻孔，不用于铣削：两者不会对齐。",
        "A correção de escala aplica-se só aos furos, não à fresagem: não vão coincidir.",
    ];
    auto_only_simulator: [
        "--start and --auto-ok work only with the simulator: they are ignored for a real machine.",
        "--start y --auto-ok solo funcionan con el simulador: con una máquina real se ignoran.",
        "--start und --auto-ok wirken nur mit dem Simulator: bei einer echten Maschine werden sie ignoriert.",
        "--start et --auto-ok ne marchent qu'avec le simulateur : ils sont ignorés pour une vraie machine.",
        "--start e --auto-ok funzionano solo con il simulatore: con una macchina reale vengono ignorati.",
        "--start と --auto-ok はシミュレーター専用です。実機では無視します。",
        "--start 和 --auto-ok 只用于模拟器：真实机器会忽略它们。",
        "--start e --auto-ok só funcionam com o simulador: numa máquina real são ignorados.",
    ];
    bar_not_in_line: [
        "The places of the bar are not in a straight line. Press again to replace them with a straight line.",
        "Las plazas de la barra no están en línea recta. Pulse otra vez para sustituirlas por una línea recta.",
        "Die Plätze der Leiste liegen nicht auf einer Geraden. Nochmals drücken, um sie durch eine Gerade zu ersetzen.",
        "Les places de la barre ne sont pas alignées. Appuyez encore pour les remplacer par une ligne droite.",
        "Le sedi della barra non sono allineate. Prema ancora per sostituirle con una linea retta.",
        "バーの位置は一直線ではありません。直線に置き換えるにはもう一度押してください。",
        "刀架位置不在一条直线上。再按一次用直线替换。",
        "Os lugares da barra não estão em linha reta. Carregue outra vez para os substituir por uma linha reta.",
    ];
    link_in_use: [
        "The machine is in use: the link is not tried now.",
        "La máquina está en uso: ahora no se prueba la conexión.",
        "Die Maschine ist belegt: die Verbindung wird jetzt nicht geprüft.",
        "La machine est utilisée : la liaison n'est pas testée maintenant.",
        "La macchina è in uso: ora il collegamento non viene provato.",
        "機械は使用中のため、今は接続を確認しません。",
        "机器正在使用中：现在不测试连接。",
        "A máquina está em uso: a ligação não é testada agora.",
    ];
    not_saved_unreadable: [
        "The file cannot be read, so nothing was written over it:",
        "El archivo no se puede leer, así que no se ha escrito encima:",
        "Die Datei ist nicht lesbar, darum wurde sie nicht überschrieben:",
        "Le fichier est illisible, il n'a donc pas été écrasé :",
        "Il file non è leggibile, quindi non è stato sovrascritto:",
        "ファイルを読めないため、上書きしていません:",
        "无法读取该文件，因此没有覆盖它：",
        "Não é possível ler o ficheiro, por isso não foi escrito por cima:",
    ];
    spindle_still_turns: [
        "The spindle is still turning.",
        "El husillo sigue girando.",
        "Die Spindel dreht sich noch.",
        "La broche tourne toujours.",
        "Il mandrino sta ancora girando.",
        "スピンドルは回転したままです。",
        "主轴仍在旋转。",
        "O fuso continua a rodar.",
    ];
    routing_again: [
        "The routing is cut again from its start: with tabs, copies or several tools the place where it stopped is not known.",
        "El fresado se corta otra vez desde el principio: con pestañas, copias o varias herramientas no se sabe dónde se quedó.",
        "Das Fräsen beginnt von vorn: mit Stegen, Kopien oder mehreren Werkzeugen ist die Abbruchstelle nicht bekannt.",
        "Le détourage reprend au début : avec attaches, copies ou plusieurs outils, l'endroit de l'arrêt n'est pas connu.",
        "La fresatura riparte dall'inizio: con ponticelli, copie o più utensili non si sa dove si era fermata.",
        "切削は最初からやり直します。タブ、複数枚、複数工具では中断位置が分かりません。",
        "铣削从头开始：有连接点、多份拼板或多把刀具时无法知道停在哪里。",
        "A fresagem recomeça do início: com pontes, cópias ou várias ferramentas não se sabe onde ficou.",
    ];
    turn_not_written: [
        "The turned files could not be written: the work stays as it was.",
        "No se pudieron escribir los archivos girados: el trabajo queda como estaba.",
        "Die gedrehten Dateien konnten nicht geschrieben werden: alles bleibt wie zuvor.",
        "Les fichiers tournés n'ont pas pu être écrits : le travail reste tel quel.",
        "Impossibile scrivere i file ruotati: il lavoro resta com'era.",
        "回転したファイルを書き込めなかったため、元のままです。",
        "无法写入旋转后的文件：工作保持原样。",
        "Não foi possível escrever os ficheiros rodados: o trabalho fica como estava.",
    ];
    restart_later: [
        "Finish the job and save the changes before restarting.",
        "Termine el trabajo y guarde los cambios antes de reiniciar.",
        "Vor dem Neustart den Auftrag beenden und die Änderungen speichern.",
        "Terminez le travail et enregistrez les changements avant de redémarrer.",
        "Termini il lavoro e salvi le modifiche prima di riavviare.",
        "再起動の前にジョブを終了し、変更を保存してください。",
        "重启前请完成任务并保存更改。",
        "Termine o trabalho e guarde as alterações antes de reiniciar.",
    ];
    server_takes_no_offset: [
        "The board was moved, and the server does not take that move: it would work in another place. Put the board back.",
        "Se ha movido la placa y el servidor no admite ese desplazamiento: mecanizaría en otro sitio. Devuelva la placa a su sitio.",
        "Die Platine wurde verschoben, der Server übernimmt das nicht: er würde an anderer Stelle arbeiten. Platine zurücksetzen.",
        "La carte a été déplacée et le serveur ne prend pas ce déplacement : il usinerait ailleurs. Remettez la carte à sa place.",
        "La scheda è stata spostata e il server non riceve lo spostamento: lavorerebbe altrove. La rimetta al suo posto.",
        "基板を動かしましたが、サーバーには反映されず別の場所を加工します。基板を元に戻してください。",
        "电路板已移动，而服务器不接收该位移：会在别处加工。请把电路板移回原位。",
        "A placa foi movida e o servidor não aceita esse deslocamento: trabalharia noutro sítio. Reponha a placa no lugar.",
    ];
    speed_is_the_machines: [
        "On a real machine the speed of the hand moves is the one of the machine: slow, medium and fast do not reach it yet.",
        "En una máquina real la velocidad del movimiento a mano es la de la máquina: lenta, media y rápida aún no le llegan.",
        "An der echten Maschine gilt ihre eigene Geschwindigkeit: langsam, mittel und schnell erreichen sie noch nicht.",
        "Sur une vraie machine, la vitesse à la main est celle de la machine : lent, moyen et rapide ne lui parviennent pas encore.",
        "Su una macchina reale la velocità a mano è quella della macchina: lenta, media e veloce non le arrivano ancora.",
        "実機の手動移動の速度は機械側の設定です。低速・中速・高速はまだ反映されません。",
        "在真实机器上手动移动使用机器自身的速度：慢、中、快尚不起作用。",
        "Numa máquina real a velocidade do movimento manual é a da máquina: lenta, média e rápida ainda não lhe chegam.",
    ];
    discard_title: [
        "Changes not saved",
        "Cambios sin guardar",
        "Nicht gespeicherte Änderungen",
        "Modifications non enregistrées",
        "Modifiche non salvate",
        "保存していない変更",
        "有未保存的更改",
        "Alterações por guardar",
    ];
    discard_body: [
        "What you changed would be lost.",
        "Lo que ha cambiado se perdería.",
        "Ihre Änderungen gingen verloren.",
        "Ce que vous avez modifié serait perdu.",
        "Le modifiche andrebbero perse.",
        "変更した内容が失われます。",
        "您所做的更改将丢失。",
        "O que alterou perder-se-ia.",
    ];
    discard_yes: [
        "Discard the changes",
        "Descartar los cambios",
        "Änderungen verwerfen",
        "Abandonner les modifications",
        "Scarta le modifiche",
        "変更を破棄",
        "放弃更改",
        "Descartar as alterações",
    ];
    discard_no: ["Cancel", "Cancelar", "Abbrechen", "Annuler", "Annulla", "キャンセル", "取消", "Cancelar"];
    leave_job_title: [
        "A job is in hand",
        "Hay un trabajo en curso",
        "Ein Auftrag läuft",
        "Un travail est en cours",
        "C'è un lavoro in corso",
        "ジョブが進行中です",
        "有任务正在进行",
        "Há um trabalho em curso",
    ];
    leave_job_body: [
        "Leaving stops it.",
        "Si sale, se parará.",
        "Beim Beenden wird er gestoppt.",
        "Quitter l'arrête.",
        "Uscendo, verrà fermato.",
        "終了するとジョブは停止します。",
        "退出将停止该任务。",
        "Ao sair, o trabalho é parado.",
    ];
    leave_job_stop: [
        "Stop and exit",
        "Parar y salir",
        "Stoppen und beenden",
        "Arrêter et quitter",
        "Ferma ed esci",
        "停止して終了",
        "停止并退出",
        "Parar e sair",
    ];
    leave_job_keep: [
        "Keep working",
        "Seguir trabajando",
        "Weiterarbeiten",
        "Continuer le travail",
        "Continua a lavorare",
        "作業を続ける",
        "继续工作",
        "Continuar a trabalhar",
    ];
    panel_overlap: [
        "The step is smaller than the board: the copies overlap.",
        "El paso es menor que la placa: las copias se solapan.",
        "Der Schritt ist kleiner als die Platine: die Kopien überlappen sich.",
        "Le pas est plus petit que la carte : les copies se chevauchent.",
        "Il passo è più piccolo della scheda: le copie si sovrappongono.",
        "ピッチが基板より小さいため、コピーが重なります。",
        "步距小于电路板：副本会重叠。",
        "O passo é menor do que a placa: as cópias sobrepõem-se.",
    ];
    head_certificate: [
        "Certificate (SHA-256)",
        "Certificado (SHA-256)",
        "Zertifikat (SHA-256)",
        "Certificat (SHA-256)",
        "Certificato (SHA-256)",
        "証明書（SHA-256）",
        "证书（SHA-256）",
        "Certificado (SHA-256)",
    ];
    certificate_missing: [
        "No certificate saved: nothing is sent. Check the fingerprint in the panel of the node.",
        "Sin certificado guardado: no se envía nada. Compruebe la huella en el panel del nodo.",
        "Kein Zertifikat gespeichert: nichts wird gesendet. Fingerabdruck im Knoten prüfen.",
        "Aucun certificat enregistré : rien n'est envoyé. Vérifiez l'empreinte sur le nœud.",
        "Nessun certificato salvato: non si invia nulla. Controlli l'impronta nel nodo.",
        "証明書が未保存のため何も送信しません。ノードのパネルで指紋を確認してください。",
        "未保存证书：不发送任何内容。请在节点面板上核对指纹。",
        "Nenhum certificado guardado: nada é enviado. Confirme a impressão digital no nó.",
    ];
    certificate_changed: [
        "The certificate of the node is not the saved one: nothing is sent. Check why it changed.",
        "El certificado del nodo no es el guardado: no se envía nada. Averigüe por qué cambió.",
        "Das Zertifikat des Knotens ist nicht das gespeicherte: nichts wird gesendet. Bitte prüfen.",
        "Le certificat du nœud n'est pas celui enregistré : rien n'est envoyé. Vérifiez pourquoi.",
        "Il certificato del nodo non è quello salvato: non si invia nulla. Controlli perché.",
        "ノードの証明書が保存したものと違うため何も送信しません。変わった理由を確認してください。",
        "节点证书与已保存的不一致：不发送任何内容。请查明更改原因。",
        "O certificado do nó não é o guardado: nada é enviado. Verifique porque mudou.",
    ];
    certificate_invalid: [
        "The certificate is not a SHA-256 fingerprint (64 hexadecimal digits). Not saved.",
        "El certificado no es una huella SHA-256 (64 cifras hexadecimales). No se guarda.",
        "Das ist kein SHA-256-Fingerabdruck (64 Hexadezimalziffern). Nicht gespeichert.",
        "Ce n'est pas une empreinte SHA-256 (64 chiffres hexadécimaux). Non enregistré.",
        "Non è un'impronta SHA-256 (64 cifre esadecimali). Non salvato.",
        "SHA-256 の指紋（16 進数 64 桁）ではありません。保存しません。",
        "这不是 SHA-256 指纹（64 位十六进制数）。未保存。",
        "Não é uma impressão digital SHA-256 (64 algarismos hexadecimais). Não guardado.",
    ];
    certificate_shown: [
        "The node shows:",
        "El nodo muestra:",
        "Der Knoten zeigt:",
        "Le nœud présente :",
        "Il nodo mostra:",
        "ノードの指紋：",
        "节点显示：",
        "O nó apresenta:",
    ];
    certificate_accept: [
        "Accept certificate…",
        "Aceptar certificado…",
        "Zertifikat annehmen…",
        "Accepter le certificat…",
        "Accetta certificato…",
        "証明書を承認…",
        "接受证书…",
        "Aceitar certificado…",
    ];
    certificate_compare: [
        "Before accepting, compare the fingerprint with the one in the panel of the node.",
        "Antes de aceptar, compare la huella con la del panel del nodo.",
        "Vor dem Annehmen den Fingerabdruck mit dem im Panel des Knotens vergleichen.",
        "Avant d'accepter, comparez l'empreinte avec celle du panneau du nœud.",
        "Prima di accettare, confronti l'impronta con quella del pannello del nodo.",
        "承認する前に、指紋をノードのパネルの指紋と照合してください。",
        "接受之前，请将指纹与节点面板上的指纹核对。",
        "Antes de aceitar, compare a impressão digital com a do painel do nó.",
    ];
    certificate_no_compare: [
        "If you cannot compare them, cancel: another device may be answering.",
        "Si no puede compararlas, cancele: puede estar respondiendo otro equipo.",
        "Ohne Vergleich abbrechen: vielleicht antwortet ein anderes Gerät.",
        "Sans comparaison, annulez : un autre appareil répond peut-être.",
        "Se non può confrontarle, annulli: potrebbe rispondere un altro apparecchio.",
        "照合できない場合はキャンセルしてください。別の機器が応答している可能性があります。",
        "如果无法核对，请取消：应答的可能是另一台设备。",
        "Se não as puder comparar, cancele: pode estar a responder outro equipamento.",
    ];
    certificate_replace_warning: [
        "WARNING: the certificate of this node has changed.",
        "ATENCIÓN: el certificado de este nodo ha cambiado.",
        "ACHTUNG: Das Zertifikat dieses Knotens hat sich geändert.",
        "ATTENTION : le certificat de ce nœud a changé.",
        "ATTENZIONE: il certificato di questo nodo è cambiato.",
        "警告：このノードの証明書が変わりました。",
        "警告：此节点的证书已更改。",
        "ATENÇÃO: o certificado deste nó mudou.",
    ];
    certificate_replace_reason: [
        "Replace it only if you reset the node or renewed its certificate yourself.",
        "Sustitúyalo solo si usted restableció el nodo o renovó su certificado.",
        "Nur ersetzen, wenn Sie den Knoten zurückgesetzt oder das Zertifikat erneuert haben.",
        "Ne le remplacez que si vous avez réinitialisé le nœud ou renouvelé son certificat.",
        "Lo sostituisca solo se ha ripristinato il nodo o rinnovato il suo certificato.",
        "ノードを初期化したか、証明書を自分で更新した場合にのみ置き換えてください。",
        "仅当您重置过节点或亲自更新过证书时才替换。",
        "Substitua-o apenas se repôs o nó ou renovou o certificado.",
    ];
    certificate_saved_one: [
        "Saved:",
        "Guardada:",
        "Gespeichert:",
        "Enregistrée :",
        "Salvata:",
        "保存済み：",
        "已保存：",
        "Guardada:",
    ];
    certificate_compared: [
        "I have compared it with the panel of the node",
        "La he comparado con el panel del nodo",
        "Ich habe ihn mit dem Panel des Knotens verglichen",
        "Je l'ai comparée avec le panneau du nœud",
        "L'ho confrontata con il pannello del nodo",
        "ノードのパネルと照合しました",
        "我已与节点面板核对",
        "Comparei-a com o painel do nó",
    ];
    certificate_confirm: [
        "It is the same: save it",
        "Es la misma: guardarla",
        "Er stimmt überein: speichern",
        "C'est la même : enregistrer",
        "È la stessa: salva",
        "一致します：保存する",
        "一致：保存",
        "É a mesma: guardar",
    ];
    certificate_replace: [
        "Replace the saved certificate",
        "Sustituir el certificado guardado",
        "Gespeichertes Zertifikat ersetzen",
        "Remplacer le certificat enregistré",
        "Sostituisci il certificato salvato",
        "保存した証明書を置き換える",
        "替换已保存的证书",
        "Substituir o certificado guardado",
    ];
    certificate_shown_server: [
        "The server shows:",
        "El servidor muestra:",
        "Der Server zeigt:",
        "Le serveur présente :",
        "Il server mostra:",
        "サーバーの指紋：",
        "服务器显示：",
        "O servidor apresenta:",
    ];
    certificate_compare_server: [
        "Before accepting, compare the fingerprint with the one read on the server itself.",
        "Antes de aceptar, compare la huella con la leída en el propio servidor.",
        "Vor dem Annehmen den Fingerabdruck mit dem am Server selbst gelesenen vergleichen.",
        "Avant d'accepter, comparez l'empreinte avec celle lue sur le serveur lui-même.",
        "Prima di accettare, confronti l'impronta con quella letta sul server stesso.",
        "承認する前に、指紋をサーバー本体で確認した指紋と照合してください。",
        "接受之前，请将指纹与在服务器本机上读取的指纹核对。",
        "Antes de aceitar, compare a impressão digital com a lida no próprio servidor.",
    ];
    certificate_replace_warning_server: [
        "WARNING: the certificate of the server has changed.",
        "ATENCIÓN: el certificado del servidor ha cambiado.",
        "ACHTUNG: Das Zertifikat des Servers hat sich geändert.",
        "ATTENTION : le certificat du serveur a changé.",
        "ATTENZIONE: il certificato del server è cambiato.",
        "警告：サーバーの証明書が変わりました。",
        "警告：服务器的证书已更改。",
        "ATENÇÃO: o certificado do servidor mudou.",
    ];
    certificate_replace_reason_server: [
        "Replace it only if you or your administrator renewed the certificate of the server.",
        "Sustitúyalo solo si usted o su administrador renovó el certificado del servidor.",
        "Nur ersetzen, wenn Sie oder Ihr Administrator das Serverzertifikat erneuert haben.",
        "Ne le remplacez que si vous ou l'administrateur avez renouvelé ce certificat.",
        "Lo sostituisca solo se lei o l'amministratore ha rinnovato il certificato.",
        "自分か管理者がサーバーの証明書を更新した場合にのみ置き換えてください。",
        "仅当您或管理员更新过服务器证书时才替换。",
        "Substitua-o apenas se você ou o administrador renovou o certificado.",
    ];
    certificate_compared_server: [
        "I have compared it with the one read on the server",
        "La he comparado con la leída en el servidor",
        "Ich habe ihn mit dem am Server gelesenen verglichen",
        "Je l'ai comparée avec celle lue sur le serveur",
        "L'ho confrontata con quella letta sul server",
        "サーバー本体の指紋と照合しました",
        "我已与服务器上读取的指纹核对",
        "Comparei-a com a lida no servidor",
    ];
    certificate_of_server: [
        "The certificate of the server is not the one in server_tls_pin: nothing is sent.",
        "El certificado del servidor no es el de server_tls_pin: no se envía nada.",
        "Das Serverzertifikat ist nicht das aus server_tls_pin: nichts wird gesendet.",
        "Le certificat du serveur n'est pas celui de server_tls_pin : rien n'est envoyé.",
        "Il certificato del server non è quello di server_tls_pin: non si invia nulla.",
        "サーバーの証明書が server_tls_pin と異なるため何も送信しません。",
        "服务器证书与 server_tls_pin 不一致：不发送任何内容。",
        "O certificado do servidor não é o de server_tls_pin: nada é enviado.",
    ];
}
