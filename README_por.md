<!-- =============================================================================
EH3D-BUNGARD-GUI
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-BUNGARD-GUI banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-BUNGARD-GUI
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### A janela moderna para as máquinas Bungard CCD: um lançador, uma vista 2D e outra 3D do trabalho, furação e fresagem juntas, em oito línguas

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-851-0f6cbd.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.5.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** um programa em Rust com uma janela e 851 testes que correm num computador. O lançador oferece a interface moderna ou os programas clássicos de furação e fresagem para uma máquina com troca de ferramenta manual (MTC) ou automática (ATC). O visualizador abre ficheiros de furação, ficheiros de traçado HP-GL e arquivos ZIP de trabalhos (a partir de um explorador de pastas, por arrastar e largar ou pela linha de comandos), desenha a vista em planta com cada furo por diâmetro de broca e os trajetos de fresagem por cima, mostra a máquina em 3D com a mesa do tamanho escolhido na configuração, panelizza a placa e acompanha o trabalho enquanto decorre. O trabalho corre no **simulador** dos motores do EH3D-DRILLPRO e do EH3D-ROUTEPRO; o mesmo ficheiro de máquina que eles leem decide como se chega a uma máquina real (o RS-232 do computador, um adaptador USB-RS232, ou o EH3D-NODE-BUNGARD diretamente ou através do EH3D-SERVER), e **nenhuma dessas vias foi experimentada a partir desta janela**. As janelas de ligação, definições e ferramentas alteram os valores que oferecem, os ficheiros inteiros de máquina e ferramentas ainda não se editam.

---

> **Estado de segurança (safety) e de segurança informática:** este programa não é um sistema de segurança. Não trata de fins de curso; o seu botão de emergência é uma paragem por programa e não substitui a paragem de emergência da máquina. O programa nunca moveu uma máquina real. Com uma ligação real no ficheiro da máquina, o trabalho moveria a máquina através dos motores do EH3D-DRILLPRO e do EH3D-ROUTEPRO: leia primeiro as suas notas, retire a ferramenta, mantenha uma mão no interruptor da máquina e esteja pronto a parar o trabalho. Esses motores armam a sua barreira de segurança assim que se ligam: a ligação real é a declaração do operador de que a máquina está pronta. O projeto é independente: não é feito, recomendado nem apoiado pela Bungard Elektronik, e os nomes de produtos aparecem apenas para dizer com que formatos de ficheiro e máquinas se destina a funcionar.

## 📋 Num relance

| | |
|---|---|
| Versão | `0.5.0` |
| Maturidade | Funcional |
| Testes | 851 |
| Tecnologias | Rust |
| Em hardware real | Não. Só correu no simulador e num computador; nenhuma máquina foi comandada a partir desta janela |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Janela e lançador | 🟡 | Uma janela em Rust com um lançador (a interface moderna ou os programas clássicos), cinco temas e oito línguas; corre num computador e foi vista com imagens do trabalho simulado. |
| Vistas | 🟡 | A vista em planta (furos por diâmetro, trajetos de fresagem) e a vista 3D da máquina com calhas, mesa perfurada, pórtico móvel e arrumo de ferramentas, ajustada ao tamanho da mesa; ambas se arrastam e se ampliam. Um trajeto de fresagem é desenhado à profundidade a que a sua ferramenta corta e segue a mesa medida; cada ponto do trajeto tem a sua altura, calculada a partir da ferramenta e da mesa medida. |
| Ficheiros e panelização | 🟡 | Os ficheiros de furação, HP-GL e os arquivos ZIP abrem-se a partir de um explorador, por arrastar e largar ou pela linha de comandos; a placa repete-se em três modos. Experimentado com os pequenos ficheiros de exemplo deste repositório. |
| Definições | 🟠 | A largura e a profundidade úteis da mesa alteram-se e guardam-se nos ficheiros da máquina; o resto dos ficheiros de máquina e ferramentas continua a ser editado com os programas clássicos. |
| Controlo da máquina | 🔴 | O trabalho passa pelos motores do EH3D-DRILLPRO e do EH3D-ROUTEPRO, por isso em princípio estão lá todas as suas ligações; só correu no simulador. A janela de Ligação escolhe a ligação (o RS-232 do computador, um adaptador USB-RS232, o nó EH3D ou o servidor EH3D), experimenta-a e guarda-a no ficheiro da máquina, e Pausa retém a máquina no fim do furo ou percurso em curso, com a cabeça afastada da placa (um trabalho do servidor não pode ser pausado daqui). |
| Testes | 🟡 | Passam 851 testes num computador (`cargo test --all-targets --features gui`): o lançador, as definições, a leitura dos ficheiros para a cena, os perfis de máquina, o painel e a linha de comandos. Nenhum toca numa máquina. Incluem uma simulação com semente fixa de um trabalho que é cortado e retomado, com falhas injetadas e recuperação. |
| Pacotes já compilados | 🟠 | Um fluxo de trabalho compila o programa para Windows (64 e 32 bits), e Linux com os ficheiros de exemplo; as versões publicadas deste repositório incluem-nos. |

## 🎯 Visão geral

* O **lançador**: a interface moderna, ou os programas clássicos de furação e fresagem para uma máquina com troca de ferramenta manual ou automática; são iniciados como os programas que são quando estão junto a este. A escolha pode ser memorizada.
* A **vista em planta**: a mesa com cada furo por diâmetro de broca e os trajetos de fresagem por cima, arrastada com o rato e ampliada com a roda; um botão (ou um duplo clique) repõe a vista.
* A **vista 3D da máquina**: calhas, mesa perfurada, pórtico móvel e arrumo de ferramentas, com a mesa do tamanho definido na configuração. Roda-se arrastando, amplia-se com a roda e move-se com Shift ou o botão direito. Os perfis de máquina (CCD/2, CCD, CCD Premium e CCD XL) vêm das medidas publicadas; a máquina é reconhecida pela mesa da configuração.
* **Abrir ficheiros**: um ficheiro de furação, um ficheiro HP-GL ou um arquivo ZIP com um trabalho lá dentro, a partir de uma janela Abrir com explorador de pastas e unidades, largando os ficheiros sobre a janela, com `Ctrl+O`, ou indicados na linha de comandos. Um nome num arquivo que sairia da pasta de trabalho não é listado, e nenhum ficheiro é lido acima de um limite de tamanho.
* **Panelização**: cópias da placa em colunas e linhas, colocadas pelo espaço entre placas, pela distância de uma à seguinte ou tantas quantas caibam na mesa; as cópias são desenhadas e o trabalho executa-as.
* O **trabalho**: corre com os motores dos programas clássicos e o seu ficheiro de máquina (`demo` simulador, `rs232`, `usb`, `node` ou `server`), mostra o progresso e faz ao operador as perguntas da máquina (o fuso, a troca de ferramenta).
* A **placa e as ferramentas**: uma biblioteca de materiais de base de muitos fabricantes (Bungard, Fortex, CIF, FR-4 genérico, CEM e FR-2, Isola, Panasonic, Shengyi, ITEQ, Ventec, Nelco, Arlon, Rogers, Taconic, Bergquist, DuPont, MG Chemicals, MSC, Yuxinda, ThinFlex), com os valores das suas folhas de dados quando os fabricantes os publicam (senão, o campo fica vazio), escolhida por material, espessura, cobre, faces de cobre e tamanho, e memorizada; as ferramentas do trabalho são listadas como furação ou fresagem com o seu avanço e a sua velocidade, a que trabalha acende-se, e cada valor tem valores predefinidos (pelo diâmetro da broca e pelo material da placa) ou pode ser clicado e escrito. A lista junta os materiais escritos à mão com a base de materiais da suite (os laminados, as placas de PTFE e RF, com carga cerâmica e de núcleo metálico que uma máquina de placas pode furar e fresar: mais de 650 no total), restringe-se por fabricante, por tipo ou pelas palavras escritas numa caixa de pesquisa e segue a ordem alfabética; um material cujo fabricante não indica espessura ou cobre também aparece, marcado como sem dados do fabricante, e a janela pede esses dois valores (uma caixa para os escrever, com valores habituais para começar que nunca se apresentam como dados do fabricante).
* **Placas sem cobre para fresar e furar:** além das placas com cobre, a biblioteca inclui placas lisas nas suas espessuras habituais (liga de alumínio de 0,2 a 5 mm, cobre de 0,1 a 5 mm, PTFE de 0,2 a 5 mm, contraplacado de bétula, MDF, balsa e tília de 0,5 a 5 mm, acrílico, policarbonato, ABS, POM, nylon, PVC, HDPE, PETG, G10 e papel fenólico). Não têm cobre (a janela da placa di-lo e oculta as faces de cobre) nem valores elétricos que ninguém publica para elas, e cada tipo de material tem os seus próprios valores iniciais de velocidade, avanço e profundidade por passagem para furar e fresar, sempre dentro dos limites do fuso.
* As **definições**: o tema, o idioma, o tamanho útil da mesa, a velocidade da simulação (um trabalho demora o que a máquina demoraria, de x0,5 a x50), se o trabalho pergunta nas trocas de ferramenta e no arranque do fuso, e se esta janela abre diretamente da próxima vez. Os botões acendem-se sob o ponteiro e afundam-se ao premir.
* **Pontes no exterior do painel:** na janela Painelização o exterior pode ser cortado com pontes que seguram as placas até serem partidas: quantas por lado, de que largura e onde (repartidas, perto das extremidades ou juntas ao centro); a vista do plano mostra os percursos cortados. O fabricante, a espessura e o tamanho da placa também se escolhem em listas pendentes.
* **Segunda face de uma placa (espelho):** na janela de painelização o trabalho é espelhado da esquerda para a direita ou de cima para baixo sobre os furos de fixação do trabalho, ou sobre o seu próprio centro se não os tiver, furação e fresagem em conjunto; pode ser anulado e os ficheiros originais não são alterados. Experimentado apenas em testes, não numa máquina.
* **Um furo, uma linha ou um texto à mão:** a janela Adicionar coloca-os pela posição escrita, com um tipo de letra de traços próprio para o texto; os ficheiros do trabalho são reescritos numa pasta própria, os originais não são alterados e Anular retira-o. Experimentado apenas em testes, não numa máquina.
* **Fuso e trocador de ferramentas à mão:** uma janela liga o fuso e experimenta o trocador; cada arranque é perguntado antes, Pausa, Parar, Esc e o botão de emergência param-no, e está desativada sem uma ligação real (e através do servidor). Experimentado apenas com o simulador, nunca numa máquina.
* **Preencher figuras fechadas (desligado até se pedir):** na janela de Panelização as figuras fechadas do ficheiro de fresagem podem ser preenchidas com cortes retos (e o preenchimento retirado); a largura da ferramenta define-se ao lado e duas linhas distam metade dela. Uma figura dentro de outra fica de pé e o centro da ferramenta nunca se aproxima de um contorno mais do que o seu raio. O ficheiro preenchido é uma cópia; o original não é alterado. O painel é também reduzido, com um aviso, a 10 000 cópias e 1 000 000 de furos e pontos. Experimentado só em testes; nada foi cortado numa máquina.
* **Calibração da mesa:** um separador da janela Definições mede a altura da mesa numa grelha de pontos (7 por 5 por omissão), desenha o mapa (azul em baixo, vermelho em cima) com a diferença e a inclinação em mm por metro, e guarda-o com a máquina. Enquanto o nó apalpador não estiver ligado, o apalpador é simulado e a correção dos trabalhos ainda não é aplicada.
* **O trabalho continua depois de uma falha:** enquanto um trabalho corre, o que precisa para continuar (o ficheiro, o painel, os furos feitos) é guardado em tempo real; se a janela, o computador ou a ligação falhar, o arranque seguinte pergunta se continua por onde ia ou se o cancela. A janela abre maximizada e os botões do trabalho são brilhantes (verde para iniciar, azul para pausar, vermelho para parar).
* **Avisos falados:** além dos tons, o fim do trabalho e o pedido de ferramenta podem ser ditos por uma voz, no idioma e no género escolhidos na mesma lista de sons (`sound_finish = voice:es:f`). As vozes da pasta `voices/` são sintéticas (Piper) e de uso livre, com uma frase lenta e formal; há vozes para inglês, espanhol, italiano, alemão e francês (feminina e masculina) e para português e chinês (masculina), o japonês não tem nenhuma livre de distribuir e toca o tom, e não há gravação real de uma pessoa: ponha os seus próprios ficheiros WAV nas mesmas pastas e eles substituem-nas. Veja `voices/README.txt`.
* **Um catálogo de ferramentas:** uma janela (a partir da das ferramentas) lista mais de 450 ferramentas com a haste de 1/8 de polegada (3,175 mm) do mandril de uma Bungard, em doze tipos: as brocas desde a série micro de 0,05 mm até 7 mm (pequenas, de gama média e grandes com quebra-aparas), brocas para ranhuras, fresas de diamante, de corte descendente, ascendente, quebra-aparas e com revestimento de diamante, fresas retas, fresas em V, de ponta esférica, brocas de centrar e escareadores. Cada uma tem a sua série, o comprimento do seu gume e as rotações, os avanços e a profundidade de passagem da tabela do fabricante para FR-4; um clique desenha a ferramenta (com as suas medidas) e diz para que serve, e um fuso que roda menos do que a tabela (24 000 rotações por defeito, mudam-se na janela) recebe a mesma ferramenta com os avanços reduzidos em proporção. Uma fresa em V indica a largura do seu sulco a uma profundidade. A placa de exemplo traz o isolamento de quatro pistas, cortado com uma fresa em V (ferramenta 3 da tabela de fresagem).
* **Os trabalhos seguem a mesa, e o nó da cabeça de furação:** uma caixa do separador de calibração faz com que a furação e a fresagem corrijam o seu Z com o mapa da mesa (só um mapa completo, só quando pedido); uma janela (a partir da de Ligação) define como se chega ao EH3D-NODE-BUNGARD-AUX (sem usar, direto ou pelo servidor), o seu endereço e token e se a sua câmara é mostrada, e mostra a imagem da câmara, a velocidade e a temperatura do fuso, a saída de proteção e uma medição da mesa sob a cabeça. Pelo servidor consulta o nó através do servidor, com o endereço, o token e o id da máquina da janela de ligação (o servidor guarda o token do nó); o apalpador da calibração continua simulado. Num nó escrito `https://`, a janela guarda também a impressão digital do certificado e avisa se falta ou se mudou (não experimentado na placa).
* **Mais fácil de ler e de mover:** a lista de ferramentas do cartão do trabalho desloca-se em vez de empurrar as camadas para fora da janela, todas as listas pendentes abertas têm uma barra que funciona (arrastar, clicar, roda), um botão da vista 2D move só o desenho sobre a placa e a mesa, cada ferramenta de fresagem tem a sua própria cor nas vistas 2D e 3D (um ficheiro com três fresas mostra três cores), e as linguetas são cortadas no contorno de uma placa mesmo com uma só cópia, e só no contorno, nunca nas cavidades e pistas do interior.
* **Animações discretas:** os ecrãs e as janelas aparecem com um fundido e, enquanto um trabalho corre, o anel do cabeçote respira e emite uma onda, os tracejados dos trajetos ainda por cortar avançam sobre eles, uma luz atravessa a barra de progresso e a ferramenta que trabalha respira na lista. Em repouso nada se mexe.
* **Um resumo antes de iniciar:** sobre a vista do trabalho, uma janela enumera o que faz, quanto demora, até onde vai cada eixo (uma simulação em seco do plano exato) e o que parece errado no ficheiro (um trabalho minúsculo ou longe do canto, maior do que a mesa ou esticado por uma escala diferente de 1); OK inicia o trabalho e Cancelar deixa-o. Um plano que levaria um eixo além do seu curso é recusado (`dry_run = reject`, por defeito) ou apenas assinalado (`warn`); `confirm_start` no ficheiro da máquina retira a janela. A medição e o resumo vêm de `eh3d-summary` em EH3D-COMMON, de modo que todos os programas dizem o mesmo.

## 🧩 Papel no EH3D

O EH3D-BUNGARD-GUI é a interface moderna das máquinas Bungard na família EH3D. Depende por caminho das pastas irmãs EH3D-COMMON (a cena, os temas e os textos em oito línguas do `eh3d-view`, e o leitor de ZIP do `eh3d-archive`), EH3D-DRILLPRO e EH3D-ROUTEPRO (os seus motores e os seus programas clássicos): têm de estar junto a esta.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-BUNGARD-GUI: quem o usa, o que contém e de que depende" width="100%">
</p>

Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã


<p align="center">
  <img src="images/screenshots/main.png" alt="ecrã principal" width="100%">
</p>

<p align="center"><em>O ecrã principal: o trabalho com as suas ferramentas à esquerda, a vista em planta da placa ao centro e a máquina em 3D à direita, com o progresso do trabalho por baixo.</em></p>

<p align="center">
  <img src="images/screenshots/viewer-3d.png" alt="máquina em 3D" width="100%">
</p>

<p align="center"><em>A máquina em 3D, rodada de lado: a estrutura, a mesa e a cabeça sobre a placa, com o botão de paragem de emergência e o botão que abre o painel que move a máquina.</em></p>

<p align="center">
  <img src="images/screenshots/atc-slots.png" alt="posições das ferramentas na barra" width="100%">
</p>

<p align="center"><em>As posições das ferramentas na barra do trocador: cada ferramenta do trabalho tem a sua posição, e o trabalho não arranca enquanto alguma não a tiver.</em></p>

<p align="center">
  <img src="images/screenshots/settings.png" alt="definições gerais" width="100%">
</p>

<p align="center"><em>A janela de definições, separador Geral: tema, idioma, unidades, velocidade da simulação e ecrã inteiro.</em></p>

<p align="center">
  <img src="images/screenshots/board.png" alt="janela da placa" width="100%">
</p>

<p align="center"><em>A janela da placa: fabricante, material, espessura, cobre e tamanho, com uma biblioteca de mais de 650 materiais de base.</em></p>

## ✨ Funcionalidades

* Temas: Forge (o predefinido), Neon Arcade, Glass Pro, o cinzento clássico do Windows e um que segue as cores do Windows.
* Oito línguas em toda a janela: inglês, espanhol, francês, italiano, alemão, chinês, japonês e português de Portugal.
* As caixas de texto têm o menu do botão direito (Cortar, Copiar, Colar, Selecionar tudo, Anular) e aceitam os atalhos habituais; a largura da lista do trabalho, da vista em planta e da vista da máquina ajusta-se arrastando as barras finas que existem entre elas (um duplo clique repõe o valor predefinido); a janela pode ocupar todo o ecrã (F11 ou Definições); avisa-se quando uma placa não cabe na mesa da máquina ativa, nem sequer rodada 90 graus; e a lista de placas está por ordem alfabética e mostra também, de uma só vez, as placas de todos os fabricantes.
* Perfis de máquina com as medidas publicadas e uma mesa ajustável: a máquina em 3D cresce com a área útil da configuração.
* Uma janela das máquinas e estações: com a ligação ao servidor mostra todas as máquinas do servidor agrupadas por estação, o que cada uma faz, o seu trabalho com o progresso, os trabalhos prontos, e escolhe a máquina para onde vão os trabalhos da janela; `--fleet FICHEIRO.json` mostra uma resposta guardada sem servidor.
* Escolher um modelo de máquina nas definições ajusta as duas vistas à sua mesa: a planta 2D, a máquina 3D (estrutura, calhas, pórtico e armazém de ferramentas desse modelo) e o zoom recomeçam com as novas medidas.
* Trabalhos em arquivos ZIP: mostram-se o primeiro ficheiro de furação e o primeiro de fresagem, e os restantes são listados para carregar com um clique.
* Panelização em três modos (espaço, passo, tantas quantas caibam) com as cópias desenhadas na mesa.
* Progresso do trabalho em direto e as perguntas da máquina ao operador.
* Uma linha sob a barra de progresso diz o que o trabalho está a fazer: a ferramenta em uso (número, diâmetro, tipo, nome no catálogo e lugar no rack), os seus passos feitos sobre o total, a ferramenta seguinte, as ferramentas concluídas, o tempo restante e o estado; é igual na simulação. O desenho fica bloqueado enquanto a máquina trabalha.
* Uma janela Acerca de com a versão, a licença e a ligação em uso.
* Definições em separadores com todos os modelos Bungard MTC e ATC (mesa, trocador de ferramentas, limites) e as unidades dos passos e das coordenadas (mm ou mil), tudo com efeito real no trabalho.
* Um botão de emergência que se pode mostrar e esconder, e que se move, com a máquina parada, arrastando com o dedo ou o rato a pega ao lado (ou o próprio botão com o botão direito do rato); tocar no botão faz sempre parar. Uma paragem ativa só se retira mantendo o botão premido durante um segundo (`estop_release_hold_s` no ficheiro de definições). Ele e os botões de parar atuam assim que o botão do rato é premido, continua ao alcance por cima de qualquer janela ou lista aberta, e Esc para um trabalho em curso antes de fechar o que quer que seja (experimentado apenas em testes, não numa máquina); o Start apaga-se enquanto o trabalho corre e volta com Pausa ou Stop; a simulação continua em segundo plano.
* Um painel para mover a máquina à mão (o botão com quatro setas da barra da vista plana): uma cruz para X e Y e uma coluna para Z, passos de 0,01 a 50 mm ou uma seta mantida, três velocidades, a posição da máquina e do trabalho, os zeros, o início e quatro posições guardadas. A cabeça move-se na vista plana e na 3D e, com ligação, pelo jog da janela Offset do DRILLPRO e do ROUTEPRO; não se move enquanto um trabalho corre ou com a paragem de emergência ativa. Os passos e as velocidades estão num ficheiro (`bungard-gui.jog.cfg`). Com uma ligação real pergunta primeiro, com um sim e um não, antes de a máquina ir à sua origem (no primeiro movimento e ao fechar o painel). Não testado numa máquina real. Numa ligação real, as três velocidades não são oferecidas: a velocidade é a da máquina.
* Abrir outro ficheiro ou fechar a janela com alterações por guardar pergunta primeiro; fechar com um trabalho em curso pergunta se é para o parar e sair ou continuar a trabalhar. Um trabalho interrompido prossegue com a sua rotação, a sua placa e as ferramentas das cargas anteriores, e uma placa movida na janela não é enviada ao servidor EH3D, que ainda não aceita esse deslocamento (experimentado apenas em testes, não numa máquina).
* Uma vista 2D que segue cada ferramenta, roda em conjunto os ficheiros de furação e de fresagem e move a placa; uma biblioteca com mais de 650 materiais de base; sons no fim do trabalho e na troca de ferramenta.
* Ficheiros de outros programas: o contorno de uma placa Gerber (`.GKO`, `.GM1`, `.GML` ou um `.GBR` que se declara perfil) e um desenho DXF abrem-se como trabalhos de fresagem; os círculos e arcos dos ficheiros de traçado (`CI`, `AA`, `AR`) são cortados em cordas pelo ângulo de corda da configuração.
* Um trabalho que não cabe na mesa é recusado antes de começar; a janela Abrir lista os últimos ficheiros abertos; a janela das ferramentas conta os furos de cada broca na placa e em todos os trabalhos, com um botão que repõe os contadores a zero.
* A largura e a profundidade da placa trocam-se com um toque (um botão na janela das placas e um ícone na vista 2D que roda a placa sozinha, ficando o desenho onde está), porque uma placa que não cabe na máquina muitas vezes cabe rodada; as ferramentas da barra dos modelos ATC são desenhadas redondas em 3D; uma falha dentro de um trabalho para a máquina e é mostrada, e cada encerramento inesperado fica também em `eh3d-crash.log` na pasta de configuração.
* A janela de ferramentas abre-se sobre um ficheiro que abre (pela janela Abrir, pelos recentes ou largando-o), como os programas clássicos mostram as ferramentas de um ficheiro depois de o carregar; uma caixa nas definições desliga-a.
* Listas pendentes onde uma escolha tem muitos valores: o tema, o idioma, o modelo da máquina e o som de cada evento escolhem-se numa lista que desliza, em vez de filas de botões. O fim do trabalho e o pedido de ferramenta têm cada um a sua lista de 60 sons, dos agudos aos graves (carrilhões, notas a subir e a descer, fanfarras, apitos, alarmes, pancadas, sirenes), o tom padrão, nenhum ou um ficheiro próprio; ao escolher um, ele toca.
* **Luz e verificação de qualidade com a câmara da cabeça:** a janela do nó liga e desliga o anel de LEDs, e a janela Verificação de qualidade olha para a placa depois do trabalho: julga os furos do trabalho (existem, redondos, do tamanho certo, no sítio), os canais fresados (tão largos como a ferramenta, regulares, sem estreitamentos) e a própria foto, marca cada furo na imagem, mostra um veredicto grande como um cartaz (APROVADO, REPROVADO ou não avaliável) e faz o anel dizer o mesmo a cores. Os perfis (padrão, passo fino, protótipo), as tolerâncias, a escala e a sua calibração com um furo conhecido guardam-se num ficheiro e entregam-se ao servidor. O resultado também pode ser dito em voz alta: mais dois sons nas definições, para uma verificação correta e outra que não o é, cada um desligado, um apito, um som do catálogo, um ficheiro teu ou uma voz que diz que a verificação visual da placa está correta ou não está correta, como os outros sons.
* **Uma máquina em 3D que se comporta como a real:** em repouso a cabeça espera em home, e mover a placa na vista em planta nunca a move. Ao começar um trabalho a máquina arranca, faz home, viaja até ao primeiro ponto do trabalho e só então o trabalho começa, com a cabeça a segui-lo, em furação e em fresagem; no fim volta a home. As barras das listas têm as suas setas para cima e para baixo.
* **Dois fusos e um catálogo que os conhece:** a máquina leva o fuso original (63000 rpm) ou o que tem variador de frequência (24000 rpm), escolhido nas definições, cada um com os seus limites (rotação, avanços XY e Z, ferramenta mais grossa) guardados no ficheiro de definições. Na janela das ferramentas cada ferramenta tem um botão Catálogo: escolhe-se uma broca ou fresa e as suas velocidades, avanços e passagens passam para a ferramenta. Se o fuso não os puder dar, a janela diz: sugere os valores que pode usar (a mesma mordida por volta, XY ou Z mais lentos) ou marca a ferramenta como incompatível e não deixa tomá-la. As listas de placas mostram 16 materiais de cada vez.
* **Furação, fresagem ou ambas, ferramenta a ferramenta:** a furação e a fresagem do trabalho ativam-se ou desativam-se no painel esquerdo e na janela das ferramentas (com as duas: primeiro a furação e depois a fresagem, uma a seguir à outra, sem a máquina voltar a home pelo meio), e o ponto de cada ferramenta desativa-a para o trabalho a deixar de fora.
* **Vários ficheiros de uma vez e exemplos profissionais:** a janela Abrir escolhe dois ou mais ficheiros com Ctrl+clique ou Shift+clique (furação e fresagem juntas; vários do mesmo tipo formam um só trabalho, com as ferramentas numeradas pelo diâmetro). A pasta `examples` do pacote traz quatro desenhos de complexidade real, cada um com o seu ficheiro de furação e de fresagem: uma placa de microcontrolador de 32 bits (barras de pinos, entalhe USB, anel de vias do LQFP), um andar de entrada analógico de quatro canais (amplificadores DIP, BNC e bornes, anéis de guarda, uma ranhura de isolamento), um amplificador e filtro de 2,4 GHz (SMA de borda, cercas de vias, costura da blindagem, fresagem de isolamento ao longo da linha de 50 ohms) e uma fonte de 5 V 3 A (TO-220, eletrolíticos, vias térmicas).
* **Oito idiomas:** toda a janela fala inglês, espanhol, italiano, alemão, francês, português (de Portugal), chinês e japonês, os oito da suite. Um idioma que a janela tinha antes e já não tem, pedido com `--lang`, dá inglês e avisa.
* **Windows sem a janela preta:** os programas com janela (este, DRILLPRO, ROUTEPRO e PHOENIX-CNC) já não abrem consola no Windows; lançados a partir de um terminal continuam a escrever lá a ajuda e os erros. **Janelas que se movem:** toda a janela sobre a principal arrasta-se pela parte de cima e tem um X no canto superior direito.
* **Pré-visualização na janela de abrir:** à direita da lista desenha-se a planta do ficheiro de furação ou de fresagem escolhido, antes de o abrir (furos com o seu diâmetro, trajetos, tamanho da placa). Um interruptor por baixo ativa-a ou retira-a e a lista ocupa o espaço que a planta deixa; a escolha fica guardada. Um ficheiro que não é lido por inteiro (um rasgo, um número ilegível) não tem planta.
* **Edição do trabalho na vista 2D:** uma ferramenta da lista da esquerda pode ser retirada do trabalho (os seus furos ou trajetos desaparecem do ficheiro e de todas as vistas); na vista 2D a ferramenta de seleção apanha furos e trajetos com um clique ou com uma caixa (da esquerda para a direita: o que fica totalmente dentro; da direita para a esquerda: o que a caixa tocar; Ctrl ou Shift soma), e podem ser copiados, colados uns milímetros mais além, cortados e eliminados, com os botões ou com Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+A e Del. Os ficheiros que uma edição escreve são novos; o original nunca é alterado.
* **Relevo e ícones por todo o lado:** botões, caixas de seleção, caixas de texto, barras das listas (com os seus botõezinhos de seta) e as caixas das listas têm gradiente, borda de luz e sombra, e respondem ao ponteiro com um brilho e afundando-se ao premir, em todos os temas; o X do canto de uma janela é vermelho, gira e brilha sob o ponteiro; os botões pequenos da vista 2D e da janela de abrir são ícones com uma nota que diz o seu nome.
* **Mais edição na vista 2D, começar por uma ferramenta e portas série:** o que está escolhido pode ser arrastado (ou movido com as setas: 1 mm, 0,1 mm com Shift, 10 mm com Ctrl), cortado, e cada edição pode ser anulada e refeita; num painel, um furo de qualquer cópia é o mesmo furo da placa. Cada ferramenta da lista tem um botão para começar o trabalho por ela (as anteriores ficam de fora) e mostra quantos furos ou trajetos estão feitos do total. Depois de panelizar, as duas vistas voltam ao meio do trabalho. A janela de ligação lista as portas série do sistema para RS-232 e USB-RS232 e escolhe a primeira por si.
* **Launcher, painéis e camadas em relevo:** os cartões do launcher e os painéis têm gradiente, sombra e brilho sob o ponteiro, a lista de ferramentas do trabalho e as caixas das camadas também respondem ao ponteiro, e o "<" que volta ao launcher é agora um botão com a sua nota.
* **O trocador de ferramentas dos modelos ATC:** antes de começar um trabalho, uma janela mostra as ranhuras da barra (a ranhura 0 é a ferramenta de teste, no fuso, e fica livre) e o que vai em cada uma, nas posições escolhidas para elas; um trabalho com mais ferramentas do que as que cabem faz-se por cargas: as que cabem, uma paragem para recarregar a barra e as restantes. As ferramentas de furação e de fresagem partilham a carga enquanto couberem.
* **A barra de ferramentas dos modelos ATC:** a barra na extremidade da máquina, onde as ferramentas esperam, é desenhada na vista em planta e na vista 3D: os seus lugares em linha com o número, as ferramentas neles (a cor do tamanho e o número), a ferramenta no cabeçote, a que se vai buscar a seguir e o lugar livre onde se deixa a usada. Um botão da janela de Definições abre uma janela onde se fixa a posição exata (X, Y, Z) da primeira e da última ferramenta e o número de lugares; os lugares intermédios ficam igualmente espaçados e são guardados no ficheiro da máquina com os restantes lugares do trocador, junto dos comprimentos das ferramentas (38 mm, 21 mm do anel à ponta), da altura a que a pinça se desloca sobre as ferramentas e do lado por onde entra. **Nada disto foi testado numa máquina real.**
* **Onde está cada ferramenta na barra (modelos ATC):** as ferramentas não têm de estar na barra pela ordem em que o trabalho as usa. A janela «Posições na barra» (um botão por baixo da lista de ferramentas) lista cada broca e cada fresa do trabalho com uma lista pendente de posições para cada uma; o trabalho não arranca enquanto uma ferramenta não tiver posição, duas partilharem uma ou uma posição não estiver definida no ficheiro da máquina, e o aviso diz quais. As posições são guardadas para cada máquina, pelo tipo e pelo diâmetro da ferramenta e pelo seu número, e «Atribuir por ordem» e «Apagar atribuição» preenchem-nas e esvaziam-nas. Cada troca de ferramenta, nos motores deste computador e no pedido ao servidor, vai para a posição dada à ferramenta.
* **Atualizações a partir do GitHub:** o botão Atualizar da janela Sobre procura a versão mais recente deste repositório, mostra a versão instalada e a nova com as notas da versão em texto simples, transfere o pacote do sistema (Windows de 64 ou 32 bits, ou Linux), verifica o seu SHA-256 com o ficheiro `.sha256` da versão e só então o coloca no lugar do programa em execução, guardando o antigo para se poder anular a atualização. Um pacote que não traga o programa na pasta da versão anunciada pela publicação não é instalado. Uma versão posterior à 0.3.0 só é instalada com a sua ficha assinada com a chave das versões, `eh3d-release.json`, que tem de nomear este programa, essa versão e o pacote descarregado; uma versão que publica uma ficha ou uma assinatura tem ainda de concordar com ela. Pergunta sempre (nunca instala sozinho), não envia nada da pessoa nem da máquina e pode ser desligado; a procura ao arrancar, as horas entre duas procuras e o endereço da API estão no ficheiro de definições (`updates`, `updates_at_start`, `updates_interval_hours`, `updates_api_url`). É testado contra um servidor local que faz de GitHub, não contra as versões reais. Quando uma consulta encontra uma versão posterior, uma linha na janela principal di-lo e indica o nome da janela de atualizações.
* **O fuso desenhado:** a vista 3D desenha o fuso original com as medidas da sua ficha técnica; as oito medidas estão no ficheiro de definições (`spindle_drawing`, em mm).
* **As ferramentas são trocadas pela máquina, e a simulação mostra-o:** nos modelos ATC nunca se pede uma ferramenta ao operador, nem na furação nem na fresagem: a cabeça vai ao lugar da ferramenta na barra, apanha-a (deixando a que tinha no seu próprio lugar), volta à placa e trabalha. A vista 3D segue os passos do plano, pelo que se veem as viagens à barra, as trocas e as penetrações, e o seu fuso é o original em tamanho real (174 mm de comprimento, corpo redondo de 33 mm, nariz de 20 mm com um colar de 27 mm) com a ferramenta do trabalho na pinça. Na simulação, um ficheiro de máquina sem posições da barra é planeado com as posições com que a barra é desenhada; com uma ligação real as ferramentas são pedidas até as posições estarem definidas.
* **A barra superior** agrupa os seus botões médios, cada um com um desenho e uma palavra: o ficheiro; a placa, as ferramentas e as cópias; as definições, a ligação e os nós; e o programa.
* **Catálogo da Bungard na biblioteca de placas:** os quatro materiais Bungard trazem os dados do catálogo 2024/25 (espessuras de 0,5 a 2,5 mm, cobre de 18, 35 e 70 um e 105 um a 1,5 mm, os cortes padrão e os painéis de 510 x 570 e 510 x 1150 mm; painéis FR2, FR3 e CEM-1). As setas do catálogo de fusos, do controlo de qualidade e dos materiais, e as caixas dos números, também têm ícones e relevo.
* **O servidor a partir da linha de comandos:** `bungard-gui --server-status` pergunta ao servidor EH3D como está e mostra as métricas da ligação, e `bungard-gui --machines` lista as máquinas e as estações do servidor, ambos sem janela. Leem `server_address`, `server_token`, `server_machine` e os limites da ligação a partir do ficheiro da máquina (`server_timeout_s`, 1 a 120, 15 por omissão; `server_retries`, 0 a 5, 2 por omissão; `server_mdns`, `off` por omissão; `server_max_answer_mib`, 1 a 256, 8 por omissão) e perguntam através do cliente da suite (`eh3d-serverclient` do EH3D-COMMON): um limite de tempo e novas tentativas com pausas crescentes em cada pedido, e as recusas do servidor são explicadas pelo seu código no idioma do sistema.

## 🔌 Interfaces

* **Janela:** o lançador e o visualizador, com o rato e o teclado (`Enter` aceita a escolha do lançador, `Esc` volta atrás, `Ctrl+O` abre ficheiros).
* **Linha de comandos:** `bungard-gui [FICHEIRO...] [--drill FICHEIRO.NCD] [--route FICHEIRO.PLT] [--zip TRABALHO.ZIP] [--lang CÓDIGO] [--theme NOME] [--data PASTA] [--connection FICHEIRO] [--screen launcher|viewer] [--machine MODEL]`; os ficheiros sem opção abrem-se como diz a sua extensão. `--modal`, `--panel`, `--yaw`, `--shot` e `--start` definem uma janela, o painel, a rotação da vista 3D, uma imagem da janela e o arranque do trabalho, para as imagens. `--help` (ou `-h`) e `--version` (ou `-V`) imprimem as opções e a versão e terminam; uma opção mal escrita, repetida ou com um valor sem sentido (um painel de zero, um zoom de 0, um nome de janela que não existe) é um erro que o diz, e um idioma ou um tema desconhecido indica as escolhas possíveis.
* **Um ficheiro que não é lido por inteiro não é aceite:** um traçado com uma coordenada que não é um número é recusado, e um ficheiro de furação com ranhuras ou um traçado assim não é junto, rodado nem editado numa cópia que as perderia sem dizer nada.
* **Registo:** o programa escreve `bungard-gui.log` na pasta das definições (`%APPDATA%\EH3D` no Windows, `~/.config/eh3d` noutros sistemas; os mais antigos são `bungard-gui.log.1`, `.2`...). Cada linha tem a hora local, os segundos desde 1970, a versão, o processo, o nível e a parte do programa. Regista o arranque (versão, sistema, opções, pastas, as definições lidas), as mudanças da janela (foco ganho ou perdido, minimizada, maximizada, ecrã inteiro, tamanho, ecrã), o ecrã e a janela por cima, cada ação dos botões, os ficheiros abertos ou largados e o que a leitura encontrou, a ligação (testada, guardada, falhada), o trabalho (início, pausa, paragem, fim de cada parte, perguntas da máquina, paragem de emergência), os avisos a vermelho, a atualização, o ficheiro de recuperação, as threads de fundo, um batimento com a memória do processo e do sistema e os tempos das imagens, um pânico com o seu rasto e, no Windows, uma exceção não tratada do sistema. Uma linha está no disco assim que é escrita; a mesma linha repetida só é contada e uma avalancha de linhas é cortada. As palavras-passe, as chaves e os tokens nunca são escritos. Uma execução que termina por si escreve `=== clean exit`; no arranque seguinte, se não a encontrar, diz `previous run ended without a clean exit` e copia as últimas linhas do registo anterior. O ficheiro de definições aceita `log = yes|no` (yes), `log_level = error|warn|info|debug` (info), `log_max_kb` (1024: tamanho a que começa um ficheiro novo, de 64 a 65536), `log_files` (3: quantos ficheiros se guardam, de 1 a 20) e `log_heartbeat_s` (30: segundos entre dois batimentos, de 5 a 3600). A janela Definições tem, no separador Geral, uma secção Registo com o interruptor, o nível de detalhe (error, warn, info, debug), o tamanho máximo de um ficheiro (256 KB, 1, 4 ou 16 MB) e dois botões, um para abrir a pasta do registo e outro para copiar o caminho do seu ficheiro; as alterações aplicam-se na próxima vez que o programa iniciar. Uma execução de captura (`--shot`) não escreve registo.
* **Relatório:** o botão Relatório da janela das ferramentas abre uma janela com as peças (as cópias do painel), os furos e os trajetos por ferramenta, o tempo previsto do trabalho (uma estimativa) e o que parece errado (um trabalho vazio, trabalho fora da mesa, uma placa que não cabe, um trabalho mais longo do que o limite), e um botão copia tudo como texto. `bungard-gui --report --drill FICHEIRO.NCD --route FICHEIRO.PLT [--panel COLUNAS,LINHAS] [--lang CÓDIGO]` escreve o mesmo relatório no terminal, sem janela. Os valores da estimativa (segundos de um furo, velocidade da cabeça e do corte, segundos de uma troca de ferramenta, o limite de um trabalho longo) estão em `bungard-gui.report.cfg`, junto do ficheiro das definições, por cima dos que vêm em `src/report_defaults.cfg`. As palavras estão em `locales/report/`, um ficheiro para cada uma das oito línguas.
* **Máquina:** através dos motores do EH3D-DRILLPRO e do EH3D-ROUTEPRO e do ficheiro de máquina que partilham: o RS-232 do computador, um adaptador USB-RS232, o EH3D-NODE-BUNGARD ou o EH3D-SERVER. Sem ficheiro de máquina o trabalho corre no simulador.

## ⚙️ Configuração

A ligação é o **ficheiro da máquina** do EH3D-DRILLPRO e do EH3D-ROUTEPRO (`machine.cfg`, com `connection = demo|rs232|usb|node|server` e cada valor afinado numa máquina real): `--connection FICHEIRO` aponta para ele, e sem um o trabalho corre no simulador. `--data PASTA` é a pasta com os ficheiros de máquina e ferramentas dos programas clássicos (`DRILLPRO.DCF`, `DRILLPRO.DTD`, `ROUTEPRO.RCF`, `ROUTEPRO.RTD`; a pasta `testdata/` tem exemplos). A janela de definições altera a largura e a profundidade úteis da mesa e guarda-as nesses ficheiros. O que a janela memoriza (a escolha do lançador, o idioma e o tema) fica num pequeno ficheiro na pasta de definições do utilizador, com os outros programas EH3D. `--theme forge|neon|glass|windows-classic|system` e `--lang en|es|it|de|fr|pt|zh|ja` escolhem o aspeto e o idioma. Um ficheiro de furação que não declara o formato dos números é recusado até se escolher com `--drill-format NOME` (`mils`, `inch-2.4-tz`, `inch-2.4-lz`, `metric-3.3-tz`, `metric-3.3-lz`; guardado em `DRILLPRO.FMT` na pasta de dados). Na janela, um ficheiro de furação recusado abre uma pergunta com os formatos e a sua explicação: só um clique escolhe, um formato que não lê o ficheiro não é guardado, e o separador do trabalho nas definições altera-o depois.

**Todas as definições num só ficheiro.** A janela de ligação guarda o ficheiro da máquina, os ficheiros de máquina e de ferramentas dos dois programas e os ficheiros de definições deste programa num só ficheiro («Guardar todas as definições») e repõe-nos («Repor todas as definições»): primeiro lê e verifica a cópia inteira, cada ficheiro substituído fica como `.bak` e nada é guardado nem iniciado até o programa ser reiniciado. O trabalho a retomar, o mapa da mesa e os registos não fazem parte.

**As profundidades são escritas pelo operador.** A tabela de ferramentas de exemplo de `testdata/`, os valores predefinidos da janela de ferramentas e uma broca escolhida no catálogo nunca dão por si só a uma fresa mais de 0,1 mm: escreva a profundidade de cada ferramenta (por exemplo 1,9 para recortar uma placa de 1,6 mm). As tabelas que já tenha não são alteradas.

**Trocador de ferramentas (modelos ATC).** O trocador lê mais cinco linhas do ficheiro da máquina, depois das posições do suporte, cada uma com uma chave e um valor em mm: `RACK_TOOL_LENGTH` (38), `RACK_RING_TO_TIP` (21), `RACK_CLEARANCE` (8: a que altura acima das pontas das ferramentas o mandril se desloca de uma posição para a outra), `RACK_APPROACH` (-8: o lado da barra por onde o mandril entra em X, negativo a partir do lado da mesa, 0 a direito para baixo sobre a posição) e `RACK_REACH_X` (150: até onde, para lá do bordo da mesa, a barra pode estar). Um ficheiro sem estas linhas dá estes valores. A altura a que se agarra uma ferramenta é o Z da sua posição (definido na janela da barra de ferramentas). **Nada disto foi verificado numa máquina ATC real e ficam quatro dúvidas:** o lado por onde o mandril deve entrar, o Z a que se agarra uma ferramenta, quantas posições tem a barra de cada modelo (15 aqui: a ferramenta de teste, 14 ferramentas e o detetor de rutura) e se o leitor DOS original do ficheiro da máquina aceita as linhas `RACK_`. Até uma máquina responder, acertam-se no ficheiro.

## 🚀 Início rápido

```bash
cargo build --release --features gui
cargo test --all-targets --features gui
cargo clippy --all-targets --features gui -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Execute-o com `run.bat` (Windows) ou `./run.sh` (Linux e macOS); ambos compilam primeiro a janela se for preciso e, sem argumentos, abrem o lançador com a placa de teste de `testdata/` no simulador. Precisam de Rust e das pastas irmãs `EH3D-COMMON`, `EH3D-DRILLPRO` e `EH3D-ROUTEPRO`. `cargo run --release --features gui -- --zip TRABALHO.ZIP` abre um trabalho empacotado num arquivo ZIP. No Linux a janela precisa de X11 ou Wayland.

## 🧪 Testes

A bateria tem 851 testes (`cargo test --all-targets --features gui`). Verificam o lançador e o que memoriza, as definições, como um ficheiro de furação ou HP-GL se torna a cena, os perfis de máquina, o painel e a linha de comandos. Os motores que usa (protocolo, movimento, porta de segurança) são testados no EH3D-DRILLPRO e no EH3D-ROUTEPRO. A CI também executa `cargo fmt --check` e `cargo clippy` com os avisos como erros, e `python -I tools/ci_validate.py` verifica o manifesto, as versões, o registo de alterações e os oito README.

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`, e cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilam a janela (`cargo build --release --features gui`) e `test.bat` / `test.sh` executam os testes; nenhum altera a versão.

**Pacotes já compilados:** o fluxo `Release binaries` deste repositório compila o programa para Windows (64 e 32 bits), e Linux, cada pacote com a licença, este README e os ficheiros de teste como exemplos, e o seu SHA-256. As versões publicadas deste repositório incluem-nos.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-BUNGARD-GUI" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-BUNGARD-GUI/
├── src/
│   ├── gui.rs                                   a janela: lançador, vista em planta, vista 3D, progresso do trabalho
│   ├── gui/extra.rs                             abrir ficheiros, panelização, definições da mesa, Acerca de, mover as vistas
│   ├── gui/fleet.rs                             janela das máquinas e estações do servidor
│   ├── inspection.rs gui/inspect.rs             a verificação de qualidade do trabalho com a câmara
│   ├── gui/machine3d.rs                         a máquina da vista 3D: arranque, home, primeiro ponto, trabalho
│   ├── gui/opener.rs  gui/board.rs              janelas Abrir, placa, ferramentas e definições
│   ├── jobs.rs                                  um ficheiro de furação ou HP-GL convertido na cena que as vistas desenham
│   ├── boards.rs                                a biblioteca de materiais de base, unida à base da suite
│   ├── machines.rs                              os perfis das máquinas Bungard e a área de trabalho a partir da mesa
│   ├── launcher.rs                              as opções do lançador, os programas clássicos e o que fica memorizado
│   ├── link.rs                                  a ligação do ficheiro da máquina: que chaves escreve
│   ├── configbundle.rs                          todas as definições e tabelas num ficheiro, e a reposição
│   ├── machinefile.rs                           o ficheiro da máquina inteiro: verificar, guardar uma cópia, trazer uma cópia de volta
│   ├── machinefile_text.rs                      as palavras dos botões do ficheiro da máquina inteiro
│   ├── applog.rs gui/diag.rs                    o ficheiro de registo do programa e o que a janela lhe comunica
│   ├── report.rs  gui/reportpane.rs             o relatório de um trabalho para copiar (janela e --report)
│   ├── cli.rs                                   a linha de comandos
│   ├── lib.rs bin/                              a raiz da biblioteca e o executável bungard-gui
│   ├── spindle.rs                               os dois fusos, os seus limites e se uma ferramenta serve
│   ├── updates.rs gui/update.rs                 a atualização a partir do GitHub: versão, pacote, soma de controlo, instalação e anulação
│   ├── jog.rs jog_text.rs                       o painel manual: lógica e textos
│   ├── jog_defaults.cfg                         os valores iniciais do painel manual
│   ├── catalogue.rs defaults.rs                 o catálogo de brocas e os valores das ferramentas
│   ├── profile.rs                               o perfil de alumínio dos eixos
│   ├── jobflow.rs jobinfo.rs                    a ordem de um trabalho e a barra de estado
│   ├── slots.rs panes.rs                        os lugares das ferramentas e as três vistas
│   ├── recovery.rs                              o trabalho guardado para continuar após uma falha
│   ├── report_defaults.cfg                      os valores do relatório de um trabalho
│   ├── reportcmd.rs                             o comando --report, sem janela
│   ├── server_wire.rs servercmd.rs              os pedidos ao servidor e --server-status
│   ├── sshsig.rs updates_text.rs                a assinatura de um pacote e os seus textos
│   ├── gui/care.rs care_text.rs                 as perguntas antes de se perderem alterações
│   ├── gui/addobject.rs strokefont.rs           furo, linha ou texto à mão
│   ├── gui/handpanel.rs handtool.rs             fuso e trocador à mão
│   └── fixing.rs tool_text.rs                   furos de fixação e os textos
├── tests/                                       os testes que olham para os ficheiros do repositório
├── testdata/                                    uma placa pequena: ficheiros de furação e contorno e os ficheiros de exemplo de máquina e ferramentas
├── docs/                                        as fontes das duas imagens
├── tools/                                       verificação de CI, verificação do README e ferramentas das imagens
├── images/                                      faixa, as duas imagens e as capturas de ecrã
├── locales/                                     as palavras do relatório, oito línguas
├── voices/                                      avisos falados
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── build.sh build.bat                           compilam a janela
├── run.sh run.bat                               arrancam a janela, com os ficheiros de teste se não houver argumentos
├── eh3d.project.json bump_manifest_version.py   manifesto e utilitário de versão
├── Cargo.toml Cargo.lock                        o pacote Rust e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* Nenhum trabalho foi comandado a partir desta janela numa máquina real: só correu no simulador dos motores do EH3D-DRILLPRO e do EH3D-ROUTEPRO.
* A janela de Ligação escreve no ficheiro da máquina apenas as chaves da ligação; a de definições escreve as chaves que oferece (a mesa, o modelo, as unidades, os sons e a velocidade da simulação) e a de ferramentas os avanços, as velocidades e as profundidades; o resto dos ficheiros de máquina e ferramentas não se edita aqui.
* A pausa retém no fim de um furo ou percurso, não a meio dele.
* Só se comandam as máquinas CCD e CCD/2; os perfis da CCD Premium e da CCD XL são desenhados, mas a sua própria unidade de controlo não é suportada.
* A janela precisa das pastas irmãs EH3D-COMMON, EH3D-DRILLPRO e EH3D-ROUTEPRO junto a si, porque depende delas por caminho.

**A seguir**

* Uma pausa a meio de um furo ou percurso, não só no fim.
* Empacotar com os programas clássicos, para que uma só transferência tenha tudo.
* Um teste numa máquina real.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): o programa de furação; esta janela usa o seu motor e o seu programa clássico
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): o programa de fresagem; esta janela usa o seu motor e o seu programa clássico
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): a vista (cena, temas, textos em oito línguas) e o leitor de ZIP que esta janela usa
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): um nó ESP32-S3 que fica na caixa da máquina e envia os passos pela sua própria porta série
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): o centro da família EH3D: pode executar o trabalho na máquina através do seu nó

## 📚 Documentação

* [Ligação e afinação](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/CONNECTION.md): o ficheiro da máquina, as ligações e cada valor (EH3D-DRILLPRO)
* [Notas do protocolo](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/PROTOCOL.md): o que se sabe sobre como a unidade de controlo é comandada (EH3D-DRILLPRO)
* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Avisos de terceiros](docs/THIRD_PARTY_NOTICES): os crates com que o programa é compilado, as suas licenças e os seus avisos de direitos de autor.
* [O que a janela precisa do servidor EH3D](docs/SERVER_CONTRACT_NEEDS.md): as alterações da interface de trabalhos que os programas já enviam e que o servidor tem de aceitar.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.

## 🤝 Contribuir e comunidade

* Antes de um pull request execute `cargo fmt --all --check`, `cargo clippy --all-targets --features gui -- -D warnings`, `cargo test --all-targets --features gui` e `python -I tools/ci_validate.py`: tudo tem de passar. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` com `tools/make_architecture.py` e `tools/make_structure.py`.
* Não descreva como a funcionar numa máquina o que só foi experimentado no simulador.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatórios: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
