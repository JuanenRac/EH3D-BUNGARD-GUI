<!-- =============================================================================
EH3D-BUNGARD-GUI
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-BUNGARD-GUI banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-BUNGARD-GUI
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### La finestra moderna per le macchine Bungard CCD: un avviatore, una vista 2D e una 3D del lavoro, foratura e fresatura insieme, in otto lingue

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-851-0f6cbd.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.5.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** un programma Rust con una finestra e 851 test che girano su un computer. L'avviatore offre l'interfaccia moderna o i programmi classici di foratura e fresatura per una macchina con cambio utensile manuale (MTC) o automatico (ATC). Il visualizzatore apre file di foratura, file di tracciato HP-GL e archivi ZIP di lavori (da un browser di cartelle, con trascinamento o dalla riga di comando), disegna la vista in pianta con ogni foro per diametro di punta e i percorsi di fresatura sopra, mostra la macchina in 3D con il piano della misura scelta nella configurazione, pannellizza la scheda e segue il lavoro mentre procede. Il lavoro gira nel **simulatore** dei motori di EH3D-DRILLPRO e EH3D-ROUTEPRO; lo stesso file di macchina che essi leggono decide come si raggiunge una macchina reale (l'RS-232 del computer, un adattatore USB-RS232, o l'EH3D-NODE-BUNGARD direttamente o tramite EH3D-SERVER), e **nessuna di queste vie è stata provata da questa finestra**. Le finestre di connessione, impostazioni e utensili cambiano i valori che offrono, i file interi di macchina e utensili non sono ancora modificabili.

---

> **Stato di sicurezza funzionale e informatica:** questo programma non è un sistema di sicurezza. Non gestisce i finecorsa; il suo pulsante di emergenza è un arresto via programma e non sostituisce l'arresto di emergenza della macchina. Il programma non ha mai mosso una macchina reale. Con una connessione reale nel file della macchina il lavoro muoverebbe la macchina tramite i motori di EH3D-DRILLPRO e EH3D-ROUTEPRO: leggi prima le loro note, togli l'utensile, tieni una mano sull'interruttore della macchina e sii pronto a fermare il lavoro. Quei motori armano il loro blocco di sicurezza appena si connettono: la connessione reale è la dichiarazione dell'operatore che la macchina è pronta. Il progetto è indipendente: non è realizzato, approvato né supportato da Bungard Elektronik, e i nomi dei prodotti compaiono solo per dire con quali formati di file e macchine è pensato per funzionare.

## 📋 In breve

| | |
|---|---|
| Versione | `0.5.0` |
| Maturità | Funzionante |
| Test | 851 |
| Stack tecnologico | Rust |
| Su hardware reale | No. Ha girato solo sul simulatore e su un computer; nessuna macchina è stata pilotata da questa finestra |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Finestra e avviatore | 🟡 | Una finestra Rust con un avviatore (l'interfaccia moderna o i programmi classici), cinque temi e otto lingue; gira su un computer ed è stata guardata con immagini del lavoro simulato. |
| Viste | 🟡 | La vista in pianta (fori per diametro, percorsi di fresatura) e la vista 3D della macchina con guide, piano forato, portale mobile e magazzino utensili, adattata alla misura del piano; entrambe si trascinano e si ingrandiscono. Un percorso di fresatura è disegnato alla profondità a cui taglia il suo utensile e segue il piano misurato; ogni punto del percorso ha la sua altezza, calcolata dall'utensile e dal piano misurato. |
| File e pannellizzazione | 🟡 | I file di foratura, HP-GL e gli archivi ZIP si aprono da un browser, con trascinamento o dalla riga di comando; la scheda si ripete in tre modi. Provato con i piccoli file di esempio di questo repository. |
| Impostazioni | 🟠 | Larghezza e profondità utili del piano si cambiano e si salvano nei file della macchina; il resto dei file di macchina e utensili si modifica ancora con i programmi classici. |
| Controllo della macchina | 🔴 | Il lavoro passa per i motori di EH3D-DRILLPRO e EH3D-ROUTEPRO, quindi in linea di principio ci sono tutte le loro connessioni; ha girato solo sul simulatore. La finestra di Connessione sceglie il collegamento (l'RS-232 del computer, un adattatore USB-RS232, il nodo EH3D o il server EH3D), lo prova e lo salva nel file della macchina, e Pausa ferma la macchina alla fine del foro o del tratto in corso, con la testa libera dalla scheda (un lavoro del server non si può mettere in pausa da qui). |
| Test | 🟡 | 851 test passano su un computer (`cargo test --all-targets --features gui`): l'avviatore, le impostazioni, la lettura dei file nella scena, i profili di macchina, il pannello e la riga di comando. Nessuno tocca una macchina. Includono una simulazione a seme fisso di un lavoro interrotto e ripreso, con guasti iniettati e ripristino. |
| Pacchetti già pronti | 🟠 | Un workflow compila il programma per Windows (64 e 32 bit), e Linux con i file di esempio; le versioni pubblicate di questo repository li contengono. |

## 🎯 Panoramica

* L'**avviatore**: l'interfaccia moderna, o i programmi classici di foratura e fresatura per una macchina con cambio utensile manuale o automatico; si avviano come i programmi che sono quando si trovano accanto a questo. La scelta si può ricordare.
* La **vista in pianta**: il piano con ogni foro per diametro di punta e i percorsi di fresatura sopra, trascinato con il mouse e ingrandito con la rotella; un pulsante (o un doppio clic) rimette la vista a posto.
* La **vista 3D della macchina**: guide, piano forato, portale mobile e magazzino utensili, con il piano della misura impostata nella configurazione. Si ruota trascinando, si ingrandisce con la rotella e si sposta con Maiusc o il pulsante destro. I profili di macchina (CCD/2, CCD, CCD Premium e CCD XL) vengono dalle misure pubblicate; la macchina si riconosce dal piano della configurazione.
* **Aprire file**: un file di foratura, un file HP-GL o un archivio ZIP con un lavoro dentro, da una finestra Apri con browser di cartelle e unità, lasciando i file sulla finestra, con `Ctrl+O`, o dati sulla riga di comando. Un nome in un archivio che uscirebbe dalla cartella di lavoro non viene elencato, e nessun file viene letto oltre un limite di dimensione.
* **Pannellizzazione**: copie della scheda in colonne e righe, posizionate per spazio tra le schede, per distanza dall'una all'altra o quante ne stanno sul piano; le copie vengono disegnate e il lavoro le esegue.
* Il **lavoro**: gira con i motori dei programmi classici e il loro file di macchina (`demo` simulatore, `rs232`, `usb`, `node` o `server`), mostra l'avanzamento e pone all'operatore le domande della macchina (il mandrino, il cambio utensile).
* La **piastra e gli utensili**: una libreria di materiali di base di molti produttori (Bungard, Fortex, CIF, FR-4 generico, CEM e FR-2, Isola, Panasonic, Shengyi, ITEQ, Ventec, Nelco, Arlon, Rogers, Taconic, Bergquist, DuPont, MG Chemicals, MSC, Yuxinda, ThinFlex), con i valori delle loro schede tecniche dove i produttori li pubblicano (altrimenti il campo resta vuoto), scelta per materiale, spessore, rame, facce di rame e misura, e ricordata; gli utensili del lavoro sono elencati come foratura o fresatura con avanzamento e velocità, quello che lavora si illumina, e ogni valore ha valori predefiniti (dal diametro della punta e dal materiale della piastra) oppure si può cliccare e digitare. L'elenco unisce i materiali scritti a mano e la base di dati dei materiali della suite (i laminati, le schede in PTFE e RF, a carica ceramica e con anima metallica che una macchina per schede può forare e fresare: oltre 650 in tutto), si restringe per produttore, per tipo o per le parole digitate in una casella di ricerca ed è in ordine alfabetico; un materiale di cui il produttore non indica spessore o rame compare comunque, contrassegnato come senza dati del produttore, e la finestra chiede quei due valori (una casella per scriverli, con valori usuali da cui partire che non sono mai presentati come dati del produttore).
* **Lastre senza rame da fresare e forare:** oltre alle schede ramate, la libreria contiene lastre nude negli spessori abituali (lega di alluminio da 0,2 a 5 mm, rame da 0,1 a 5 mm, PTFE da 0,2 a 5 mm, compensato di betulla, MDF, balsa e tiglio da 0,5 a 5 mm, acrilico, policarbonato, ABS, POM, nylon, PVC, HDPE, PETG, G10 e carta fenolica). Non hanno rame (la finestra della scheda lo dice e nasconde le facce di rame) né valori elettrici che nessuno pubblica per esse, e ogni tipo di materiale ha i suoi valori di partenza di velocità, avanzamento e profondità per passata per forare e fresare, sempre entro i limiti del mandrino.
* Le **impostazioni**: il tema, la lingua, la misura utile del piano, la velocità della simulazione (un lavoro dura quanto durerebbe sulla macchina, da x0,5 a x50), se il lavoro chiede ai cambi utensile e all'avvio del mandrino, e se questa finestra si apre direttamente la prossima volta. I pulsanti si illuminano sotto il puntatore e si abbassano quando si premono.
* **Ponticelli per l'esterno del pannello:** nella finestra Pannellizzazione l'esterno si può fresare con ponticelli che tengono le schede finché non si staccano: quanti per lato, di che larghezza e dove (distribuiti, vicino alle estremità o insieme al centro); la vista del piano mostra i percorsi tagliati. Anche il produttore, lo spessore e la dimensione della scheda si scelgono da menu a tendina.
* **Secondo lato di una scheda (specchio):** nella finestra Pannellizzazione il lavoro viene specchiato da sinistra a destra o dall'alto in basso sui fori di fissaggio del lavoro, o sul proprio centro se non ne ha, foratura e fresatura insieme; si può annullare e i file originali non vengono toccati. Provato solo nei test, non su una macchina.
* **Un foro, una linea o un testo a mano:** la finestra Aggiungi li mette secondo la posizione scritta, con un proprio font a tratti per il testo; i file del lavoro vengono riscritti in una cartella propria, gli originali non vengono toccati e Annulla lo toglie. Provato solo nei test, non su una macchina.
* **Mandrino e cambio utensile a mano:** una finestra accende il mandrino e prova il cambio; ogni avvio viene prima chiesto, Pausa, Stop, Esc e il pulsante di emergenza lo fermano, ed è disattivata senza un collegamento reale (e attraverso il server). Provato solo con il simulatore, mai su una macchina.
* **Riempire le figure chiuse (spento finché non si chiede):** nella finestra di pannellizzazione le figure chiuse del file di fresatura si possono riempire con tagli diritti (e il riempimento togliere di nuovo); la larghezza dell'utensile si imposta accanto e due linee distano la metà. Una figura dentro un'altra resta in piedi e il centro dell'utensile non si avvicina mai a un contorno più del suo raggio. Il file riempito è una copia; l'originale non si tocca. Il pannello inoltre si riduce, con un avviso, a 10 000 copie e 1 000 000 di fori e punti. Provato solo nei test; nulla è stato tagliato su una macchina.
* **Calibrazione del tavolo:** una scheda della finestra Impostazioni misura l'altezza del tavolo in una griglia di punti (7 per 5 di default), disegna la mappa (blu in basso, rosso in alto) con la differenza e l'inclinazione in mm al metro, e la conserva con la macchina. Finché il nodo sonda non è collegato la sonda è simulata e la correzione dei lavori non è ancora applicata.
* **Il lavoro continua dopo un guasto:** mentre un lavoro è in corso, ciò che serve per continuare (il file, il pannello, i fori fatti) viene salvato in tempo reale; se cadono la finestra, il computer o il collegamento, al riavvio chiede se continuare da dove era o annullarlo. La finestra si apre massimizzata e i pulsanti del lavoro sono luminosi (verde per avviare, blu per la pausa, rosso per fermare).
* **Avvisi parlati:** oltre ai toni, la fine del lavoro e la richiesta di utensile possono essere dette da una voce, nella lingua e nel genere scelti dalla stessa lista di suoni (`sound_finish = voice:es:f`). Le voci della cartella `voices/` sono sintetiche (Piper) e libere da distribuire, con una frase lenta e formale; ci sono voci per inglese, spagnolo, italiano, tedesco e francese (femminile e maschile) e per portoghese e cinese (maschile), il giapponese non ne ha nessuna libera da distribuire e suona il tono, e non c'è la registrazione reale di una persona: metti i tuoi file WAV nelle stesse cartelle e li sostituiscono. Vedi `voices/README.txt`.
* **Un catalogo di utensili:** una finestra (da quella degli utensili) elenca più di 450 utensili con il gambo da 1/8 di pollice (3,175 mm) del mandrino di una Bungard, in dodici tipi: le punte dalla serie micro di 0,05 mm a 7 mm (piccole, di gamma media e grandi con rompitruciolo), punte per asole, frese a diamante, a taglio discendente, ascendente, rompitruciolo e con rivestimento diamantato, frese cilindriche, frese a V, a punta sferica, punte da centro e svasatori. Ognuno ha la sua serie, la lunghezza del tagliente e i giri, gli avanzamenti e la profondità di passata della tabella del costruttore per l'FR-4; un clic disegna l'utensile (con le sue misure) e dice a cosa serve, e un mandrino che gira meno della tabella (24 000 giri di default, si cambia nella finestra) riceve lo stesso utensile con gli avanzamenti ridotti in proporzione. Una fresa a V indica quanto è largo il suo solco a una data profondità. La scheda di esempio ha l'isolamento di quattro piste, tagliato con una fresa a V (utensile 3 della tabella di fresatura).
* **I lavori seguono il tavolo, e il nodo della testa di foratura:** una casella della scheda di calibrazione fa sì che foratura e fresatura correggano la Z con la mappa del tavolo (solo una mappa completa, solo quando richiesto); una finestra (da quella di Connessione) imposta come si raggiunge EH3D-NODE-BUNGARD-AUX (non usato, diretto o tramite il server), il suo indirizzo e token e se mostrare la sua telecamera, e mostra l'immagine della telecamera, la velocità e la temperatura del mandrino, l'uscita di protezione e una misura del tavolo sotto la testa. Tramite il server interroga il nodo attraverso il server, con l'indirizzo, il token e l'id macchina della finestra di connessione (il server conserva il token del nodo); la sonda della calibrazione è ancora simulata. Per un nodo scritto `https://` la finestra conserva anche l'impronta del suo certificato e avvisa se manca o è cambiata (non provato sulla scheda).
* **Più facile da leggere e da spostare:** l'elenco degli utensili della scheda del lavoro scorre invece di spingere i livelli fuori dalla finestra, ogni elenco a discesa aperto ha una barra che funziona (trascinamento, clic, rotella), un pulsante della vista 2D sposta solo il disegno sulla scheda e sul tavolo, ogni utensile di fresatura ha il proprio colore nelle viste 2D e 3D (un file con tre frese mostra tre colori), e le linguette sono tagliate nel contorno di una scheda anche con una sola copia, e solo nel contorno, mai nelle tasche e nelle piste interne.
* **Animazioni discrete:** schermate e finestre appaiono con una dissolvenza e, mentre un lavoro è in corso, l'anello della testa respira ed emette un'onda, i tratteggi dei percorsi ancora da tagliare scorrono lungo di essi, una luce attraversa la barra di avanzamento e l'utensile al lavoro respira nell'elenco. A riposo nulla si muove.
* **Un riepilogo prima dell'avvio:** sopra la vista del lavoro, una finestra elenca cosa fa, quanto dura, fin dove arriva ogni asse (una prova a secco del piano esatto) e cosa sembra sbagliato nel file (un lavoro minuscolo o lontano dall'angolo, più grande del piano o deformato da una scala diversa da 1); OK avvia il lavoro e Annulla lo lascia. Un piano che porterebbe un asse fuori dalla sua corsa viene rifiutato (`dry_run = reject`, predefinito) o solo segnalato (`warn`); `confirm_start` nel file della macchina toglie la finestra. La misura e il riepilogo vengono da `eh3d-summary` in EH3D-COMMON, così ogni programma dice la stessa cosa.

## 🧩 Ruolo in EH3D

EH3D-BUNGARD-GUI è l'interfaccia moderna delle macchine Bungard nella famiglia EH3D. Dipende per percorso dalle cartelle sorelle EH3D-COMMON (la scena, i temi e i testi in otto lingue di `eh3d-view`, e il lettore ZIP di `eh3d-archive`), EH3D-DRILLPRO e EH3D-ROUTEPRO (i loro motori e i loro programmi classici): devono stare accanto a questa.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-BUNGARD-GUI: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>

Come si incastrano le parti di questo repository: chi lo usa, che cosa contiene e da che cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata rispetto al codice.

## 🖼️ Schermate


<p align="center">
  <img src="images/screenshots/main.png" alt="schermata principale" width="100%">
</p>

<p align="center"><em>La schermata principale: il lavoro con i suoi utensili a sinistra, la vista in pianta della scheda al centro e la macchina in 3D a destra, con l'avanzamento del lavoro sotto.</em></p>

<p align="center">
  <img src="images/screenshots/viewer-3d.png" alt="macchina in 3D" width="100%">
</p>

<p align="center"><em>La macchina in 3D, ruotata di lato: il telaio, il piano e la testa sopra la scheda, con il pulsante di emergenza e il pulsante che apre il pannello che muove la macchina.</em></p>

<p align="center">
  <img src="images/screenshots/atc-slots.png" alt="posizioni degli utensili nella barra" width="100%">
</p>

<p align="center"><em>Le posizioni degli utensili nella barra del cambio utensile: ogni utensile del lavoro ha il suo posto e il lavoro non parte finché ne manca uno.</em></p>

<p align="center">
  <img src="images/screenshots/settings.png" alt="impostazioni generali" width="100%">
</p>

<p align="center"><em>La finestra delle impostazioni, scheda Generale: tema, lingua, unità, velocità della simulazione e schermo intero.</em></p>

<p align="center">
  <img src="images/screenshots/board.png" alt="finestra della scheda" width="100%">
</p>

<p align="center"><em>La finestra della scheda: produttore, materiale, spessore, rame e dimensioni, con una libreria di oltre 650 materiali di base.</em></p>

## ✨ Funzionalità

* Temi: Forge (predefinito), Neon Arcade, Glass Pro, il grigio classico di Windows e uno che segue i colori di Windows.
* Otto lingue in tutta la finestra: inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.
* Le caselle di testo hanno il menu del tasto destro (Taglia, Copia, Incolla, Seleziona tutto, Annulla) e accettano le scorciatoie abituali; la larghezza dell'elenco del lavoro, della vista in pianta e della vista della macchina si regola trascinando le barre sottili tra di loro (un doppio clic ripristina il valore predefinito); la finestra può occupare tutto lo schermo (F11 o Impostazioni); si avvisa quando una piastra non entra nel piano della macchina attiva, nemmeno ruotata di 90 gradi; e l'elenco delle piastre è in ordine alfabetico e mostra anche le piastre di tutti i produttori insieme.
* Profili di macchina con le misure pubblicate e un piano regolabile: la macchina in 3D cresce con l'area utile della configurazione.
* Una finestra delle macchine e stazioni: con la connessione al server mostra tutte le macchine del server raggruppate per stazione, cosa fa ciascuna, il suo lavoro con l'avanzamento, i lavori pronti, e sceglie la macchina a cui vanno i lavori della finestra; `--fleet FILE.json` mostra una risposta salvata senza server.
* Scegliere un modello di macchina nelle impostazioni adatta le due viste al suo piano: la pianta 2D, la macchina 3D (telaio, guide, ponte e magazzino utensili di quel modello) e lo zoom ricominciano con le nuove misure.
* Lavori in archivi ZIP: si mostrano il primo file di foratura e il primo di fresatura, gli altri sono elencati per caricarli con un clic.
* Pannellizzazione in tre modi (spazio, passo, quante ne stanno) con le copie disegnate sul piano.
* Avanzamento del lavoro in diretta e domande della macchina all'operatore.
* Una riga sotto la barra di avanzamento dice cosa sta facendo il lavoro: l'utensile in uso (numero, diametro, tipo, nome nel catalogo e posto nel magazzino), i suoi passi fatti sul totale, l'utensile successivo, gli utensili finiti, il tempo rimasto e lo stato; è uguale nella simulazione. Il disegno è bloccato mentre la macchina lavora.
* Una finestra Informazioni con la versione, la licenza e la connessione in uso.
* Impostazioni a schede con tutti i modelli Bungard MTC e ATC (tavola, cambio utensile, limiti) e le unità di passi e coordinate (mm o mil), tutto con effetto reale sul lavoro.
* Un pulsante di emergenza che si può mostrare e nascondere, e che si sposta, a macchina ferma, trascinando con il dito o con il mouse la maniglia accanto (o il pulsante stesso con il tasto destro del mouse); toccare il pulsante arresta sempre. Un arresto attivo si toglie solo tenendo premuto il pulsante per un secondo (`estop_release_hold_s` nel file delle impostazioni). Il pulsante e quelli di arresto agiscono appena il tasto del mouse viene premuto, resta raggiungibile sopra ogni finestra o elenco aperto, ed Esc ferma un lavoro in corso prima di chiudere qualsiasi cosa (provato solo nei test, non su una macchina); Start si spegne mentre il lavoro gira e torna con Pausa o Stop; la simulazione prosegue in secondo piano.
* Un pannello per muovere la macchina a mano (il pulsante con quattro frecce nella barra della vista dall'alto): una croce per X e Y e una colonna per Z, passi da 0,01 a 50 mm o una freccia tenuta premuta, tre velocità, la posizione della macchina e del lavoro, gli zeri, la posizione iniziale e quattro posizioni da salvare. La testa si muove nella vista dall'alto e in quella 3D e, con un collegamento, tramite il jog della finestra Offset di DRILLPRO e ROUTEPRO; non si muove mentre un lavoro gira o con l'arresto di emergenza attivo. I passi e le velocità sono in un file (`bungard-gui.jog.cfg`). Con un collegamento reale chiede prima, con un sì e un no, che la macchina vada alla sua origine (al primo movimento e alla chiusura del pannello). Non provato su una macchina reale. Con un collegamento reale le tre velocità non sono offerte: la velocità è quella della macchina.
* Aprire un altro file o chiudere la finestra con modifiche non salvate chiede prima conferma; chiudere con un lavoro in corso chiede se fermarlo e uscire o continuare a lavorare. Un lavoro interrotto riprende con la sua rotazione, la sua scheda e gli utensili dei carichi precedenti, e una scheda spostata nella finestra non viene inviata al server EH3D, che non accetta ancora quello spostamento (provato solo nei test, non su una macchina).
* Una vista 2D che segue ogni utensile, ruota insieme i file di foratura e fresatura e sposta la scheda; una libreria di oltre 650 materiali di base; suoni a fine lavoro e al cambio utensile.
* File di altri programmi: il contorno di una scheda Gerber (`.GKO`, `.GM1`, `.GML` o un `.GBR` che si dichiara profilo) e un disegno DXF si aprono come lavori di fresatura; i cerchi e gli archi dei file di tracciato (`CI`, `AA`, `AR`) sono tagliati in corde secondo l'angolo di corda della configurazione.
* Un lavoro che non sta sul piano viene rifiutato prima di partire; la finestra Apri elenca gli ultimi file aperti; la finestra degli utensili conta i fori di ogni punta sulla scheda e in tutti i lavori, con un pulsante che azzera i contatori.
* La larghezza e la profondità della scheda si scambiano con un tocco (un pulsante nella finestra delle schede e un'icona nella vista 2D che ruota la scheda da sola, con il disegno dove si trova), perché una scheda che non entra nella macchina spesso entra ruotata; gli utensili della barra dei modelli ATC sono disegnati tondi in 3D; un errore dentro un lavoro ferma la macchina e viene mostrato, e ogni chiusura imprevista è registrata anche in `eh3d-crash.log` nella cartella di configurazione.
* La finestra degli utensili si apre su un file che apri (dalla finestra Apri, dai recenti o trascinandolo), come i programmi classici mostrano gli utensili di un file dopo averlo caricato; una casella nelle impostazioni la disattiva.
* Menu a tendina dove una scelta ha molti valori: il tema, la lingua, il modello della macchina e il suono di ogni evento si scelgono da un elenco che scorre, invece di file di pulsanti. La fine del lavoro e la richiesta di un utensile hanno ciascuno il proprio elenco di 60 suoni, dai più acuti ai più gravi (scampanii, note che salgono e scendono, fanfare, bip, allarmi, colpi, sirene), il tono standard, nessuno o un file proprio; scegliendone uno lo si ascolta.
* **Luce e controllo qualità con la telecamera della testa:** la finestra del nodo accende e spegne l'anello di LED, e la finestra Controllo qualità guarda la scheda dopo il lavoro: giudica i fori del lavoro (presenti, rotondi, della misura giusta, al loro posto), i canali fresati (larghi quanto l'utensile, regolari, senza restringimenti) e la foto stessa, segna ogni foro sull'immagine, mostra un verdetto grande come un cartello (CONFORME, NON CONFORME o non valutabile) e fa dire lo stesso all'anello a colori. I profili (standard, passo fine, prototipo), le tolleranze, la scala e la sua calibrazione con un foro noto sono conservati in un file e consegnati al server. Il risultato può anche essere detto a voce: due suoni in più nelle impostazioni, per un controllo corretto e uno che non lo è, ciascuno spento, un segnale acustico, un suono del catalogo, un tuo file o una voce che dice che il controllo visivo della scheda è corretto o non è corretto, come gli altri suoni.
* **Una macchina in 3D che si comporta come quella vera:** a riposo la testa aspetta in home, e spostare la scheda nella vista in pianta non la muove mai. All'avvio di un lavoro la macchina si accende, va in home, viaggia al primo punto del lavoro e solo allora inizia il lavoro, con la testa che lo segue, in foratura e in fresatura; alla fine torna in home. Le barre delle liste hanno le loro frecce su e giù.
* **Due mandrini e un catalogo che li conosce:** la macchina porta il mandrino originale (63000 giri/min) oppure quello con inverter (24000 giri/min), scelto nelle impostazioni, ciascuno con i propri limiti (giri, avanzamenti XY e Z, utensile più grosso) salvati nel file delle impostazioni. Nella finestra degli utensili ogni utensile ha un pulsante Catalogo: si sceglie una punta o fresa e le sue velocità, avanzamenti e passate passano all'utensile. Se il mandrino non può darli, la finestra lo dice: suggerisce i valori utilizzabili (lo stesso passo per giro, XY o Z più lenti) oppure segna l'utensile come non compatibile e non lo lascia prendere. Le liste delle schede mostrano 16 materiali alla volta.
* **Foratura, fresatura o entrambe, utensile per utensile:** la foratura e la fresatura del lavoro si attivano o disattivano nel pannello sinistro e nella finestra degli utensili (con entrambe: prima la foratura e poi la fresatura, una dopo l'altra, senza che la macchina torni in home nel mezzo), e il punto di ogni utensile lo disattiva perché il lavoro lo lasci fuori.
* **Più file insieme ed esempi professionali:** la finestra Apri sceglie due o più file con Ctrl+clic o Maiusc+clic (foratura e fresatura insieme; più file dello stesso tipo formano un solo lavoro, con gli utensili numerati per diametro). La cartella `examples` del pacchetto contiene quattro progetti di vera complessità, ciascuno con il file di foratura e di fresatura: una scheda con microcontrollore a 32 bit (strip, intaglio USB, anello di via dell'LQFP), un front-end analogico a quattro canali (amplificatori DIP, BNC e morsetti, anelli di guardia, una fessura di isolamento), un amplificatore e filtro a 2,4 GHz (SMA a bordo, recinti di via, cucitura dello schermo, fresatura di isolamento lungo la linea da 50 ohm) e un alimentatore 5 V 3 A (TO-220, elettrolitici, via termiche).
* **Otto lingue:** tutta la finestra parla inglese, spagnolo, italiano, tedesco, francese, portoghese (del Portogallo), cinese e giapponese, le otto della suite. Una lingua che la finestra aveva prima e non ha più, chiesta con `--lang`, dà l'inglese e lo avvisa.
* **Windows senza la finestra nera:** i programmi con finestra (questo, DRILLPRO, ROUTEPRO e PHOENIX-CNC) non aprono più una console su Windows; se avviati da un terminale continuano a stampare lì la guida e gli errori. **Finestre che si spostano:** ogni finestra sopra la principale si trascina dalla parte alta e ha una X nell'angolo in alto a destra.
* **Anteprima nella finestra di apertura:** a destra dell'elenco si disegna la pianta del file di foratura o di fresatura scelto, prima di aprirlo (fori con il loro diametro, percorsi, dimensioni della scheda). Un interruttore sotto la attiva o la toglie e l'elenco occupa lo spazio che la pianta lascia; la scelta viene conservata. Un file che non viene letto per intero (un'asola, un numero illeggibile) non ha la pianta.
* **Modifica del lavoro nella vista 2D:** un utensile dell'elenco a sinistra si può togliere dal lavoro (i suoi fori o percorsi spariscono dal file e da tutte le viste); nella vista 2D lo strumento di selezione prende fori e percorsi con un clic o con un riquadro (da sinistra a destra: ciò che è interamente dentro; da destra a sinistra: ciò che il riquadro tocca; Ctrl o Maiusc aggiunge), e si possono copiare, incollare qualche millimetro più in là, tagliare ed eliminare, con i pulsanti o con Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+A e Canc. I file scritti da una modifica sono nuovi; l'originale non viene mai cambiato.
* **Rilievo e icone ovunque:** pulsanti, caselle, caselle di testo, barre degli elenchi (con le loro freccette) e le caselle degli elenchi hanno sfumatura, bordo di luce e ombra, e rispondono al puntatore con un bagliore e affondando quando sono premuti, in ogni tema; la X dell'angolo di una finestra è rossa, ruota e brilla sotto il puntatore; i piccoli pulsanti della vista 2D e della finestra di apertura sono icone con una nota che ne dice il nome.
* **Più modifica nella vista 2D, partire da un utensile e porte seriali:** ciò che è scelto si può trascinare (o muovere con le frecce: 1 mm, 0,1 mm con Maiusc, 10 mm con Ctrl), tagliare, e ogni modifica si può annullare e ripetere; in un pannello, un foro di qualsiasi copia è lo stesso foro della scheda. Ogni utensile dell'elenco ha un pulsante per iniziare il lavoro da esso (i precedenti vengono esclusi) e mostra quanti fori o percorsi sono fatti sul totale. Dopo la panelizzazione, le due viste tornano al centro del lavoro. La finestra di connessione elenca le porte seriali del sistema per RS-232 e USB-RS232 e prende la prima da sola.
* **Launcher, pannelli e livelli in rilievo:** le schede del launcher e i pannelli hanno sfumatura, ombra e bagliore sotto il puntatore, anche l'elenco degli utensili del lavoro e le caselle dei livelli rispondono al puntatore, e il "<" che torna al launcher è ora un pulsante con la sua nota.
* **Il cambio utensili dei modelli ATC:** prima di avviare un lavoro, una finestra mostra le posizioni del rack (la posizione 0 è l'utensile di prova, nel mandrino, e resta libera) e cosa va in ciascuna, nelle posizioni scelte per loro; un lavoro con più utensili di quanti ne contiene il rack si fa a carichi: quelli che ci stanno, una sosta per ricaricare il rack e il resto. Gli utensili di foratura e fresatura condividono un carico finché ci stanno.
* **La barra utensili dei modelli ATC:** la barra all'estremità della macchina, dove attendono gli utensili, è disegnata nella vista in pianta e in quella 3D: i suoi posti in fila con il loro numero, gli utensili che contengono (il colore della loro misura e il numero), l'utensile nella testa, quello da prendere dopo e il posto libero dove si lascia quello usato. Un pulsante della finestra delle Impostazioni apre una finestra dove si fissa la posizione esatta (X, Y, Z) del primo e dell'ultimo utensile e il numero di posti; i posti intermedi sono distribuiti in modo uniforme e vengono salvati nel file della macchina insieme agli altri posti del cambio, accanto alle lunghezze degli utensili (38 mm, 21 mm dall'anello alla punta), all'altezza a cui il mandrino viaggia sopra gli utensili e al lato da cui entra. **Niente di tutto questo è stato provato su una macchina reale.**
* **Dove si trova ogni utensile nella barra (modelli ATC):** gli utensili non devono stare nella barra nell'ordine in cui li usa il lavoro. La finestra «Posizioni nella barra» (un pulsante sotto l'elenco degli utensili) elenca ogni punta e ogni fresa del lavoro con un elenco a discesa di posizioni per ciascuna; il lavoro non parte finché un utensile non ha posizione, due ne condividono una o una posizione non è definita nel file della macchina, e l'avviso dice quali. Le posizioni sono salvate per ogni macchina, per tipo e diametro dell'utensile e per il suo numero, e «Assegna in ordine» e «Cancella assegnazione» le riempiono e le svuotano. Ogni cambio utensile, nei motori di questo computer e nella richiesta al server, va alla posizione data all'utensile.
* **Aggiornamenti da GitHub:** il pulsante Aggiorna della finestra Informazioni cerca l'ultima versione di questo repository, mostra la versione installata e quella nuova con le note della versione come testo semplice, scarica il pacchetto del sistema (Windows a 64 o 32 bit, o Linux), verifica il suo SHA-256 con il file `.sha256` della versione e solo allora lo mette al posto del programma in esecuzione, conservando il vecchio per poter annullare l'aggiornamento. Un pacchetto che non ha il programma nella cartella della versione annunciata dalla pubblicazione non viene installato. Una release successiva alla 0.3.0 viene installata solo con la sua scheda firmata con la chiave delle release, `eh3d-release.json`, che deve nominare questo programma, quella versione e il pacchetto scaricato; una release che pubblica una scheda o una firma deve inoltre concordare con essa. Chiede ogni volta (non installa mai da solo), non invia nulla della persona né della macchina e si può spegnere; il controllo all'avvio, le ore tra due controlli e l'indirizzo dell'API sono nel file delle impostazioni (`updates`, `updates_at_start`, `updates_interval_hours`, `updates_api_url`). È provato contro un server locale che fa da GitHub, non contro le versioni reali. Quando un controllo trova una versione successiva, una riga nella finestra principale lo dice e nomina la finestra degli aggiornamenti.
* **Il mandrino disegnato:** la vista 3D disegna il mandrino originale con le misure della sua scheda tecnica; le otto misure sono nel file delle impostazioni (`spindle_drawing`, in mm).
* **Gli utensili li cambia la macchina, e la simulazione lo mostra:** sui modelli ATC all'operatore non viene mai chiesto un utensile, né in foratura né in fresatura: la testa va al posto dell'utensile nella barra, lo prende (lasciando quello che teneva nel suo posto), torna alla scheda e lavora. La vista 3D segue i passi del piano, quindi si vedono i viaggi verso la barra, i cambi e le penetrazioni, e il suo mandrino è quello originale a grandezza reale (174 mm di lunghezza, corpo tondo da 33 mm, naso da 20 mm con un collare da 27 mm) con l'utensile del lavoro nella pinza. Nella simulazione un file macchina senza posizioni della barra viene pianificato con le posizioni con cui la barra è disegnata; con una connessione reale gli utensili vengono chiesti finché le posizioni non sono impostate.
* **La barra superiore** raggruppa i suoi pulsanti medi, ciascuno con un'immagine e una parola: il file; la scheda, gli utensili e le copie; le impostazioni, la connessione e i nodi; e il programma.
* **Catalogo Bungard nella libreria delle schede:** i quattro materiali Bungard riportano i dati del catalogo 2024/25 (spessori da 0,5 a 2,5 mm, rame da 18, 35 e 70 um e 105 um a 1,5 mm, i tagli standard e i pannelli da 510 x 570 e 510 x 1150 mm; pannelli FR2, FR3 e CEM-1). Anche le frecce del catalogo del mandrino, del controllo di qualità e dei materiali, e le caselle dei numeri, hanno icone e rilievo.
* **Il server dalla riga di comando:** `bungard-gui --server-status` chiede al server EH3D come sta e stampa le metriche del collegamento, e `bungard-gui --machines` elenca le macchine e le stazioni del server, entrambi senza finestra. Leggono `server_address`, `server_token`, `server_machine` e i limiti del collegamento dal file di macchina (`server_timeout_s`, da 1 a 120, 15 predefinito; `server_retries`, da 0 a 5, 2 predefinito; `server_mdns`, `off` predefinito; `server_max_answer_mib`, da 1 a 256, 8 predefinito) e interrogano tramite il client della suite (`eh3d-serverclient` di EH3D-COMMON): un limite di tempo e nuovi tentativi con pause crescenti per ogni richiesta, e i rifiuti del server vengono spiegati dal loro codice nella lingua del sistema.

## 🔌 Interfacce

* **Finestra:** l'avviatore e il visualizzatore, con mouse e tastiera (`Invio` accetta la scelta dell'avviatore, `Esc` torna indietro, `Ctrl+O` apre file).
* **Riga di comando:** `bungard-gui [FILE...] [--drill FILE.NCD] [--route FILE.PLT] [--zip LAVORO.ZIP] [--lang CODICE] [--theme NOME] [--data CARTELLA] [--connection FILE] [--screen launcher|viewer] [--machine MODEL]`; i file senza opzione si aprono come dice la loro estensione. `--modal`, `--panel`, `--yaw`, `--shot` e `--start` impostano una finestra, il pannello, la rotazione della vista 3D, un'immagine della finestra e l'avvio del lavoro, per le immagini. `--help` (o `-h`) e `--version` (o `-V`) stampano le opzioni e la versione ed escono; un'opzione scritta male, data due volte o con un valore privo di senso (un pannello di zero, uno zoom di 0, un nome di finestra che non esiste) è un errore che lo dice, e una lingua o un tema sconosciuto indica le scelte possibili.
* **Un file non letto per intero non viene accettato:** un tracciato con una coordinata che non è un numero viene rifiutato, e un file di foratura con asole o un tale tracciato non viene unito, ruotato né modificato in una copia che le perderebbe senza dirlo.
* **Registro:** il programma scrive `bungard-gui.log` nella cartella delle impostazioni (`%APPDATA%\EH3D` su Windows, `~/.config/eh3d` altrove; i più vecchi sono `bungard-gui.log.1`, `.2`...). Ogni riga ha l'ora locale, i secondi dal 1970, la versione, il processo, il livello e la parte del programma. Registra l'avvio (versione, sistema, opzioni, cartelle, le impostazioni lette), i cambi della finestra (fuoco preso o perso, ridotta a icona, ingrandita, schermo intero, dimensione, schermo), la schermata e la finestra in primo piano, ogni azione dei pulsanti, i file aperti o trascinati e ciò che la lettura ha trovato, la connessione (provata, salvata, fallita), il lavoro (avvio, pausa, arresto, fine di ogni parte, domande della macchina, arresto di emergenza), gli avvisi in rosso, l'aggiornamento, il file di ripristino, i thread in background, un battito con la memoria del processo e del sistema e i tempi dei fotogrammi, un panic con il suo backtrace e, su Windows, un'eccezione non gestita del sistema. Una riga è sul disco appena scritta; la stessa riga ripetuta viene solo contata e un diluvio di righe viene tagliato. Password, chiavi e token non vengono mai scritti. Un'esecuzione che termina da sola scrive `=== clean exit`; al successivo avvio, se non la trova, dice `previous run ended without a clean exit` e copia le ultime righe del registro precedente. Il file delle impostazioni accetta `log = yes|no` (yes), `log_level = error|warn|info|debug` (info), `log_max_kb` (1024: dimensione a cui inizia un nuovo file, da 64 a 65536), `log_files` (3: quanti file si conservano, da 1 a 20) e `log_heartbeat_s` (30: secondi tra due battiti, da 5 a 3600). La finestra Impostazioni ha, nella scheda Generale, una sezione Registro con l'interruttore, il livello di dettaglio (error, warn, info, debug), la dimensione massima di un file (256 KB, 1, 4 o 16 MB) e due pulsanti, uno per aprire la cartella del registro e uno per copiare il percorso del suo file; le modifiche si applicano al prossimo avvio del programma. Un'esecuzione per le immagini (`--shot`) non scrive il registro.
* **Rapporto:** il pulsante Rapporto della finestra degli utensili apre una finestra con i pezzi (le copie del pannello), i fori e i percorsi per utensile, il tempo previsto del lavoro (una stima) e ciò che sembra sbagliato (un lavoro vuoto, un lavoro fuori dal tavolo, una scheda che non ci sta, un lavoro più lungo del limite), e un pulsante copia tutto come testo. `bungard-gui --report --drill FILE.NCD --route FILE.PLT [--panel COLONNE,RIGHE] [--lang CODICE]` scrive lo stesso rapporto nel terminale, senza finestra. Le cifre della stima (secondi di un foro, velocità della testa e del taglio, secondi di un cambio utensile, il limite di un lavoro lungo) sono in `bungard-gui.report.cfg`, accanto al file delle impostazioni, sopra quelle di `src/report_defaults.cfg`. Le parole sono in `locales/report/`, un file per ciascuna delle otto lingue.
* **Macchina:** tramite i motori di EH3D-DRILLPRO e EH3D-ROUTEPRO e il file di macchina che condividono: l'RS-232 del computer, un adattatore USB-RS232, l'EH3D-NODE-BUNGARD o EH3D-SERVER. Senza file di macchina il lavoro gira sul simulatore.

## ⚙️ Configurazione

La connessione è il **file di macchina** di EH3D-DRILLPRO e EH3D-ROUTEPRO (`machine.cfg`, con `connection = demo|rs232|usb|node|server` e ogni valore tarato su una macchina reale): `--connection FILE` vi punta, e senza di esso il lavoro gira sul simulatore. `--data CARTELLA` è la cartella con i file di macchina e utensili dei programmi classici (`DRILLPRO.DCF`, `DRILLPRO.DTD`, `ROUTEPRO.RCF`, `ROUTEPRO.RTD`; la cartella `testdata/` ha esempi). La finestra delle impostazioni cambia larghezza e profondità utili del piano e le salva in quei file. Ciò che la finestra ricorda (la scelta dell'avviatore, la lingua e il tema) è conservato in un piccolo file nella cartella delle impostazioni dell'utente, con gli altri programmi EH3D. `--theme forge|neon|glass|windows-classic|system` e `--lang en|es|it|de|fr|pt|zh|ja` scelgono l'aspetto e la lingua. Un file di foratura che non dichiara il formato dei numeri è rifiutato finché non si sceglie con `--drill-format NOME` (`mils`, `inch-2.4-tz`, `inch-2.4-lz`, `metric-3.3-tz`, `metric-3.3-lz`; conservato in `DRILLPRO.FMT` della cartella dei dati). Nella finestra, un file di foratura rifiutato apre una domanda con i formati e la loro spiegazione: sceglie solo un clic, un formato che non legge il file non è conservato, e la scheda del lavoro nelle impostazioni lo cambia in seguito.

**Tutte le impostazioni in un solo file.** La finestra di connessione salva il file di macchina, i file di macchina e degli utensili dei due programmi e i file di impostazioni di questo programma in un solo file ("Salva tutte le impostazioni") e li ripristina ("Ripristina tutte le impostazioni"): prima si legge e si controlla l'intera copia, ogni file sostituito resta come `.bak` e non si salva né si avvia nulla finché il programma non è riavviato. Il lavoro da riprendere, la mappa della tavola e i registri non ne fanno parte.

**Le profondità le scrive l'operatore.** La tabella utensili di esempio di `testdata/`, i valori predefiniti della finestra utensili e una punta presa dal catalogo non danno mai da soli a una fresa più di 0,1 mm: scrivere la profondità di ogni utensile (per esempio 1,9 per scontornare una scheda da 1,6 mm). Le tabelle già esistenti non vengono cambiate.

**Cambio utensili (modelli ATC).** Il cambio utensili legge cinque righe in più del file di macchina, dopo le posizioni del supporto, ciascuna con una chiave e un valore in mm: `RACK_TOOL_LENGTH` (38), `RACK_RING_TO_TIP` (21), `RACK_CLEARANCE` (8: di quanto sopra le punte degli utensili viaggia il mandrino da una posizione all'altra), `RACK_APPROACH` (-8: il lato della barra da cui entra il mandrino in X, negativo dal lato del tavolo, 0 dritto verso il basso sulla posizione) e `RACK_REACH_X` (150: di quanto oltre il bordo del tavolo può stare la barra). Un file senza queste righe usa questi valori. L'altezza a cui si afferra un utensile è la Z della sua posizione (si imposta nella finestra della barra utensili). **Niente di questo è stato verificato su una vera macchina ATC e restano quattro dubbi:** il lato da cui deve entrare il mandrino, la Z a cui si afferra un utensile, quante posizioni ha la barra di ogni modello (15 qui: l'utensile di prova, 14 utensili e il rilevatore di rottura) e se il lettore DOS originale del file di macchina accetta le righe `RACK_`. Finché una macchina non risponde, si regolano nel file.

## 🚀 Avvio rapido

```bash
cargo build --release --features gui
cargo test --all-targets --features gui
cargo clippy --all-targets --features gui -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Avvialo con `run.bat` (Windows) o `./run.sh` (Linux e macOS); entrambi compilano prima la finestra se serve e, senza argomenti, aprono l'avviatore con la scheda di prova di `testdata/` sul simulatore. Servono Rust e le cartelle sorelle `EH3D-COMMON`, `EH3D-DRILLPRO` e `EH3D-ROUTEPRO`. `cargo run --release --features gui -- --zip LAVORO.ZIP` apre un lavoro impacchettato in un archivio ZIP. Su Linux la finestra richiede X11 o Wayland.

## 🧪 Test

La suite ha 851 test (`cargo test --all-targets --features gui`). Verificano l'avviatore e ciò che ricorda, le impostazioni, come un file di foratura o HP-GL diventa la scena, i profili di macchina, il pannello e la riga di comando. I motori che usa (protocollo, movimento, porta di sicurezza) sono testati in EH3D-DRILLPRO e EH3D-ROUTEPRO. La CI esegue anche `cargo fmt --check` e `cargo clippy` con gli avvisi come errori, e `python -I tools/ci_validate.py` controlla il manifesto, le versioni, il changelog e gli otto README.

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`, e ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilano la finestra (`cargo build --release --features gui`) e `test.bat` / `test.sh` eseguono i test; nessuno cambia la versione.

**Pacchetti già pronti:** il workflow `Release binaries` di questo repository compila il programma per Windows (64 e 32 bit), e Linux, ogni pacchetto con la licenza, questo README e i file di prova come esempi, e il suo SHA-256. Le versioni pubblicate di questo repository li contengono.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-BUNGARD-GUI" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-BUNGARD-GUI/
├── src/
│   ├── gui.rs                                   la finestra: avviatore, vista in pianta, vista 3D, avanzamento del lavoro
│   ├── gui/extra.rs                             aprire file, pannellizzazione, impostazioni del piano, Informazioni, muovere le viste
│   ├── gui/fleet.rs                             finestra delle macchine e stazioni del server
│   ├── inspection.rs gui/inspect.rs             il controllo qualità del lavoro con la telecamera
│   ├── gui/machine3d.rs                         la macchina della vista 3D: avvio, home, primo punto, lavoro
│   ├── gui/opener.rs  gui/board.rs              finestre Apri, piastra, utensili e impostazioni
│   ├── jobs.rs                                  un file di foratura o HP-GL trasformato nella scena disegnata dalle viste
│   ├── boards.rs                                la libreria dei materiali, unita alla base di dati della suite
│   ├── machines.rs                              i profili delle macchine Bungard e l'area di lavoro dal piano
│   ├── launcher.rs                              le scelte dell'avviatore, i programmi classici e ciò che viene ricordato
│   ├── link.rs                                  il collegamento del file della macchina: quali chiavi scrive
│   ├── configbundle.rs                          tutte le impostazioni e tabelle in un file, e il ripristino
│   ├── machinefile.rs                           il file della macchina intero: verificare, salvare una copia, riportare una copia
│   ├── machinefile_text.rs                      le parole dei pulsanti del file della macchina intero
│   ├── applog.rs gui/diag.rs                    il file di registro del programma e ciò che la finestra gli comunica
│   ├── report.rs  gui/reportpane.rs             il rapporto di un lavoro da copiare (finestra e --report)
│   ├── cli.rs                                   la riga di comando
│   ├── lib.rs bin/                              la radice della libreria e l'eseguibile bungard-gui
│   ├── spindle.rs                               i due mandrini, i loro limiti e se un utensile va bene
│   ├── updates.rs gui/update.rs                 l'aggiornamento da GitHub: versione, pacchetto, checksum, installazione e annullamento
│   ├── jog.rs jog_text.rs                       il pannello manuale: logica e testi
│   ├── jog_defaults.cfg                         i valori iniziali del pannello manuale
│   ├── catalogue.rs defaults.rs                 il catalogo delle punte e i valori degli utensili
│   ├── profile.rs                               il profilo in alluminio degli assi
│   ├── jobflow.rs jobinfo.rs                    l'ordine di un lavoro e la barra di stato
│   ├── slots.rs panes.rs                        i posti degli utensili e le tre viste
│   ├── recovery.rs                              il lavoro salvato per riprendere dopo un guasto
│   ├── report_defaults.cfg                      le cifre del rapporto di un lavoro
│   ├── reportcmd.rs                             il comando --report, senza finestra
│   ├── server_wire.rs servercmd.rs              le richieste al server e --server-status
│   ├── sshsig.rs updates_text.rs                la firma di un pacchetto e i suoi testi
│   ├── gui/care.rs care_text.rs                 le domande prima di perdere le modifiche
│   ├── gui/addobject.rs strokefont.rs           foro, linea o testo aggiunti a mano
│   ├── gui/handpanel.rs handtool.rs             mandrino e cambio utensile a mano
│   └── fixing.rs tool_text.rs                   fori di fissaggio e i testi
├── tests/                                       i test che guardano i file del repository
├── testdata/                                    una piccola scheda: file di foratura e contorno, e file di esempio di macchina e utensili
├── docs/                                        le fonti delle due immagini
├── tools/                                       controllo CI, controllo del README e strumenti delle immagini
├── images/                                      banner, le due immagini e le schermate
├── locales/                                     le parole del rapporto, otto lingue
├── voices/                                      avvisi parlati
├── .github/                                     workflow di CI e di rilascio, modelli per issue e pull request
├── build.sh build.bat                           compilano la finestra
├── run.sh run.bat                               avviano la finestra, con i file di prova se non ci sono argomenti
├── eh3d.project.json bump_manifest_version.py   manifesto e utilità di versione
├── Cargo.toml Cargo.lock                        il pacchetto Rust e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, il codice di condotta e la licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* Nessun lavoro è stato pilotato da questa finestra su una macchina reale: ha girato solo sul simulatore dei motori di EH3D-DRILLPRO e EH3D-ROUTEPRO.
* La finestra di Connessione scrive nel file della macchina solo le chiavi del collegamento; quella delle impostazioni scrive le chiavi che offre (la tavola, il modello, le unità, i suoni e la velocità della simulazione) e quella degli utensili gli avanzamenti, le velocità e le profondità; il resto dei file di macchina e utensili non si modifica qui.
* La pausa ferma alla fine di un foro o tratto, non a metà.
* Si pilotano solo le macchine CCD e CCD/2; i profili della CCD Premium e della CCD XL sono disegnati, ma la loro unità di controllo non è supportata.
* La finestra richiede le cartelle sorelle EH3D-COMMON, EH3D-DRILLPRO e EH3D-ROUTEPRO accanto a sé, perché dipende da esse per percorso.

**Prossimi passi**

* Una pausa a metà di un foro o tratto, non solo alla sua fine.
* Un pacchetto con i programmi classici, così un solo download ha tutto.
* Una prova su una macchina reale.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): il programma di foratura; questa finestra usa il suo motore e il suo programma classico
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): il programma di fresatura; questa finestra usa il suo motore e il suo programma classico
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): la vista (scena, temi, testi in otto lingue) e il lettore ZIP che questa finestra usa
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): un nodo ESP32-S3 che sta nella scatola della macchina e invia i passi dalla propria porta seriale
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): il centro della famiglia EH3D: può eseguire il lavoro sulla macchina tramite il suo nodo

## 📚 Documentazione

* [Connessione e taratura](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/CONNECTION.md): il file della macchina, le connessioni e ogni valore (EH3D-DRILLPRO)
* [Note sul protocollo](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/PROTOCOL.md): ciò che si sa su come si pilota l'unità di controllo (EH3D-DRILLPRO)
* [Changelog](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Avvisi di terze parti](docs/THIRD_PARTY_NOTICES): i crate con cui è costruito il programma, le loro licenze e le note di copyright.
* [Ciò che la finestra richiede dal server EH3D](docs/SERVER_CONTRACT_NEEDS.md): le modifiche dell'interfaccia dei lavori che i programmi già inviano e che il server deve accettare.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.

## 🤝 Contribuire e comunità

* Prima di una pull request esegui `cargo fmt --all --check`, `cargo clippy --all-targets --features gui -- -D warnings`, `cargo test --all-targets --features gui` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti gli otto file, e le due immagini si disegnano da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Non descrivere come funzionante su una macchina ciò che è stato provato solo sul simulatore.
* Segnala una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
