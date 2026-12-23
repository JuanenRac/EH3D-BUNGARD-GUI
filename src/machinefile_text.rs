// =============================================================================
// EH3D-BUNGARD-GUI - src/machinefile_text.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The words of the two buttons of the Connection window that keep and bring back the whole machine file (`src/machinefile.rs`): the buttons and what they say
//! when they are done or refuse. They live here, beside the file they talk about, and are written in the eight languages of the program. The reason a copy was
//! refused (a line and what is wrong with it, the path) comes from `machinefile` and is added as it is.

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

/// The button that saves a copy of the whole machine file.
pub fn copy_button(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Save a copy of the whole file",
            "Guardar una copia del archivo entero",
            "Ganze Datei als Kopie sichern",
            "Enregistrer une copie du fichier entier",
            "Salva una copia dell'intero file",
            "ファイル全体のコピーを保存",
            "保存整个文件的副本",
            "Guardar uma cópia do ficheiro inteiro",
        ],
    )
}

/// The button that brings the copy back as the machine file.
pub fn back_button(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Bring the copy back",
            "Recuperar la copia",
            "Kopie zurückholen",
            "Restaurer la copie",
            "Ripristina la copia",
            "コピーを戻す",
            "还原副本",
            "Repor a cópia",
        ],
    )
}

/// The title of the file browser when it is asked where to save the copy of the whole machine file.
pub fn save_title(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Save a copy of the whole machine file",
            "Guardar una copia del archivo entero de la máquina",
            "Ganze Maschinendatei als Kopie sichern",
            "Enregistrer une copie du fichier entier de la machine",
            "Salva una copia dell'intero file della macchina",
            "マシンファイル全体のコピーを保存",
            "保存整个机器文件的副本",
            "Guardar uma cópia do ficheiro inteiro da máquina",
        ],
    )
}

/// The title of the file browser when it is asked which copy of the whole machine file to bring back.
pub fn back_title(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Choose the copy of the machine file to bring back",
            "Elegir la copia del archivo de la máquina que se recupera",
            "Kopie der Maschinendatei zum Zurückholen wählen",
            "Choisir la copie du fichier de la machine à restaurer",
            "Scegliere la copia del file della macchina da ripristinare",
            "戻すマシンファイルのコピーを選択",
            "选择要还原的机器文件副本",
            "Escolher a cópia do ficheiro da máquina a repor",
        ],
    )
}

/// The button of the file browser that saves the copy where it was chosen.
pub fn save_here(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Save",
            "Guardar",
            "Sichern",
            "Enregistrer",
            "Salva",
            "保存",
            "保存",
            "Guardar",
        ],
    )
}

/// The button of the file browser that brings the copy chosen back.
pub fn bring_this(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Bring back",
            "Recuperar",
            "Restaurer",
            "Restaurer",
            "Ripristina",
            "戻す",
            "还原",
            "Repor",
        ],
    )
}

/// The copy was saved: how many keys it holds and where it is.
pub fn copied(lang: Lang, keys: usize, path: &str) -> String {
    let row = [
        "Copy saved ({n} keys): {p}",
        "Copia guardada ({n} claves): {p}",
        "Kopie gesichert ({n} Schlüssel): {p}",
        "Copie enregistrée ({n} clés) : {p}",
        "Copia salvata ({n} chiavi): {p}",
        "コピーを保存しました（キー {n} 個）：{p}",
        "已保存副本（{n} 个键）：{p}",
        "Cópia guardada ({n} chaves): {p}",
    ];
    pick(lang, row)
        .replace("{n}", &keys.to_string())
        .replace("{p}", path)
}

/// The copy was brought back: how many keys it holds, that the old file is kept and that the program has to start again to use it.
pub fn brought_back(lang: Lang, keys: usize) -> String {
    let row = [
        "Copy brought back ({n} keys); the file that was there is kept as .bak. Restart the program to use it.",
        "Copia recuperada ({n} claves); el archivo anterior queda como .bak. Reinicia el programa para usarla.",
        "Kopie zurückgeholt ({n} Schlüssel); die bisherige Datei bleibt als .bak erhalten. Programm neu starten, um sie zu nutzen.",
        "Copie restaurée ({n} clés) ; l'ancien fichier est conservé en .bak. Redémarrez le programme pour l'utiliser.",
        "Copia ripristinata ({n} chiavi); il file precedente resta come .bak. Riavviare il programma per usarla.",
        "コピーを戻しました（キー {n} 個）。以前のファイルは .bak として残ります。使うにはプログラムを再起動してください。",
        "已还原副本（{n} 个键）；原文件保留为 .bak。请重启程序后使用。",
        "Cópia reposta ({n} chaves); o ficheiro anterior fica como .bak. Reinicie o programa para a usar.",
    ];
    pick(lang, row).replace("{n}", &keys.to_string())
}

/// Nothing was changed, and why (the reason as `machinefile` gives it).
pub fn refused(lang: Lang, reason: &str) -> String {
    let row = [
        "Nothing was changed: {r}",
        "No se cambió nada: {r}",
        "Nichts wurde geändert: {r}",
        "Rien n'a été modifié : {r}",
        "Non è stato modificato nulla: {r}",
        "何も変更されていません：{r}",
        "未作任何更改：{r}",
        "Nada foi alterado: {r}",
    ];
    pick(lang, row).replace("{r}", reason)
}

/// The settings are not saved after the whole file was brought back and before the program starts again: the values it holds would write over it.
pub fn restart_first(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The whole file was brought back: restart the program before saving the settings",
            "Se recuperó el archivo entero: reinicia el programa antes de guardar los ajustes",
            "Die ganze Datei wurde zurückgeholt: Programm neu starten, bevor die Einstellungen gespeichert werden",
            "Le fichier entier a été restauré : redémarrez le programme avant d'enregistrer les réglages",
            "L'intero file è stato ripristinato: riavviare il programma prima di salvare le impostazioni",
            "ファイル全体を戻しました。設定を保存する前にプログラムを再起動してください",
            "已还原整个文件：保存设置前请重启程序",
            "O ficheiro inteiro foi reposto: reinicie o programa antes de guardar as definições",
        ],
    )
}

/// The button that saves the whole configuration as one file.
pub fn all_copy_button(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Save all the settings",
            "Guardar todos los ajustes",
            "Alle Einstellungen sichern",
            "Enregistrer tous les réglages",
            "Salva tutte le impostazioni",
            "すべての設定を保存",
            "保存全部设置",
            "Guardar todas as definições",
        ],
    )
}

/// The button that brings the whole configuration back.
pub fn all_back_button(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Bring all the settings back",
            "Recuperar todos los ajustes",
            "Alle Einstellungen zurückholen",
            "Restaurer tous les réglages",
            "Ripristina tutte le impostazioni",
            "すべての設定を戻す",
            "还原全部设置",
            "Repor todas as definições",
        ],
    )
}

/// The title of the file browser when it is asked where to save the whole configuration.
pub fn all_save_title(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Save all the settings and tool tables",
            "Guardar todos los ajustes y tablas de herramientas",
            "Alle Einstellungen und Werkzeugtabellen sichern",
            "Enregistrer tous les réglages et tables d'outils",
            "Salva tutte le impostazioni e tabelle utensili",
            "すべての設定と工具表を保存",
            "保存全部设置和刀具表",
            "Guardar todas as definições e tabelas de ferramentas",
        ],
    )
}

/// The title of the file browser when it is asked which configuration file comes back.
pub fn all_back_title(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Choose the settings file to bring back",
            "Elige el archivo de ajustes que recuperar",
            "Einstellungsdatei zum Zurückholen wählen",
            "Choisissez le fichier de réglages à restaurer",
            "Scegli il file di impostazioni da ripristinare",
            "戻す設定ファイルを選択",
            "选择要还原的设置文件",
            "Escolha o ficheiro de definições a repor",
        ],
    )
}

/// The whole configuration was saved: how many files went in and where.
pub fn all_copied(lang: Lang, files: usize, path: &str) -> String {
    let row = [
        "Settings saved ({n} files): {p}",
        "Ajustes guardados ({n} archivos): {p}",
        "Einstellungen gesichert ({n} Dateien): {p}",
        "Réglages enregistrés ({n} fichiers) : {p}",
        "Impostazioni salvate ({n} file): {p}",
        "設定を保存しました（{n} ファイル）：{p}",
        "已保存设置（{n} 个文件）：{p}",
        "Definições guardadas ({n} ficheiros): {p}",
    ];
    pick(lang, row)
        .replace("{n}", &files.to_string())
        .replace("{p}", path)
}

/// The whole configuration came back.
pub fn all_brought_back(lang: Lang, files: usize) -> String {
    let row = [
        "Brought back ({n} files); old ones kept as .bak. Restart the program.",
        "Recuperados ({n} archivos); los anteriores quedan como .bak. Reinicia el programa.",
        "{n} Dateien zurückgeholt; alte bleiben als .bak. Programm neu starten.",
        "{n} fichiers restaurés ; les anciens restent en .bak. Redémarrez.",
        "Ripristinati {n} file; i precedenti restano come .bak. Riavviare.",
        "{n} ファイルを戻しました。以前のものは .bak です。再起動してください。",
        "已还原 {n} 个文件；原文件保留为 .bak。请重启程序。",
        "Repostos {n} ficheiros; os anteriores ficam como .bak. Reinicie.",
    ];
    pick(lang, row).replace("{n}", &files.to_string())
}

/// Nothing is saved and no job starts after the whole configuration came back, until the program starts again.
pub fn all_restart_first(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "The settings were brought back: restart the program first",
            "Se recuperaron los ajustes: reinicia antes el programa",
            "Einstellungen zurückgeholt: zuerst das Programm neu starten",
            "Réglages restaurés : redémarrez d'abord le programme",
            "Impostazioni ripristinate: prima riavviare il programma",
            "設定を戻しました。先にプログラムを再起動してください",
            "设置已还原：请先重启程序",
            "Definições repostas: reinicie primeiro o programa",
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn each(f: &dyn Fn(Lang) -> String) -> Vec<String> {
        Lang::ALL.iter().map(|l| f(*l)).collect()
    }

    fn eight_and_different(texts: Vec<String>) {
        assert_eq!(texts.len(), 8);
        let mut sorted = texts.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 8, "{texts:?}");
        assert!(texts.iter().all(|t| t.len() > 4), "{texts:?}");
    }

    #[test]
    fn every_word_is_in_the_eight_languages_and_they_differ() {
        eight_and_different(each(&|l| copy_button(l).to_string()));
        eight_and_different(each(&|l| back_button(l).to_string()));
        eight_and_different(each(&|l| copied(l, 3, "x")));
        eight_and_different(each(&|l| brought_back(l, 3)));
        eight_and_different(each(&|l| refused(l, "x")));
        eight_and_different(each(&|l| restart_first(l).to_string()));
        eight_and_different(each(&|l| save_title(l).to_string()));
        eight_and_different(each(&|l| back_title(l).to_string()));
        for l in Lang::ALL {
            assert!(!save_here(l).is_empty() && !bring_this(l).is_empty());
        }
        eight_and_different(each(&|l| all_copy_button(l).to_string()));
        eight_and_different(each(&|l| all_back_button(l).to_string()));
        eight_and_different(each(&|l| all_save_title(l).to_string()));
        eight_and_different(each(&|l| all_back_title(l).to_string()));
        eight_and_different(each(&|l| all_copied(l, 3, "x")));
        eight_and_different(each(&|l| all_brought_back(l, 3)));
        eight_and_different(each(&|l| all_restart_first(l).to_string()));
    }

    #[test]
    fn the_numbers_and_the_reasons_are_put_in_and_no_mark_is_left() {
        for l in Lang::ALL {
            let said = copied(l, 12, "C:/a/b.cfg");
            assert!(said.contains("12") && said.contains("C:/a/b.cfg"), "{said}");
            assert!(brought_back(l, 7).contains('7'));
            assert!(refused(l, "line 3: bad").contains("line 3: bad"));
            for t in [copied(l, 1, "p"), brought_back(l, 1), refused(l, "r")] {
                assert!(!t.contains('{') && !t.contains('}'), "{t}");
            }
        }
    }

    #[test]
    fn the_portuguese_is_the_one_of_portugal() {
        let pt = [
            copy_button(Lang::Pt),
            restart_first(Lang::Pt),
            &brought_back(Lang::Pt, 2),
        ]
        .join(" ");
        assert!(pt.contains("ficheiro") && !pt.contains("arquivo"), "{pt}");
    }
}
