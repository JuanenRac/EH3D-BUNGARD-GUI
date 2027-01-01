<!-- =============================================================================
EH3D-BUNGARD-GUI
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-BUNGARD-GUI banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-BUNGARD-GUI
<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### La ventana moderna para las máquinas Bungard CCD: un lanzador, una vista 2D y otra 3D del trabajo, taladrado y fresado juntos, en ocho idiomas

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-851-0f6cbd.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.5.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que se ejecuta hoy:** un programa en Rust con una ventana y 851 pruebas que se ejecutan en un ordenador. El lanzador ofrece la interfaz moderna o los programas clásicos de taladrado y fresado para una máquina con cambio de herramienta manual (MTC) o automático (ATC). El visor abre archivos de taladrado, archivos de trazado HP-GL y archivos ZIP de trabajos (desde un explorador de carpetas, arrastrando y soltando o desde la línea de órdenes), dibuja la vista en planta con cada agujero por diámetro de broca y las trayectorias de fresado encima, muestra la máquina en 3D con la mesa del tamaño elegido en la configuración, paneliza la placa y sigue el trabajo mientras corre. El trabajo se ejecuta en el **simulador** de los motores de EH3D-DRILLPRO y EH3D-ROUTEPRO; el mismo archivo de máquina que ellos leen decide cómo se llega a una máquina real (el RS-232 del ordenador, un adaptador USB-RS232, o el EH3D-NODE-BUNGARD directamente o a través de EH3D-SERVER), y **ninguna de esas vías se ha probado desde esta ventana**. Las ventanas de conexión, ajustes y herramientas cambian los valores que ofrecen, aún no se pueden editar los archivos enteros de máquina y herramientas.

---

> **Estado de seguridad (safety) y de seguridad informática:** este programa no es un sistema de seguridad. No gestiona finales de carrera; su botón de emergencia es una parada por programa y no sustituye a la parada de emergencia de la máquina. Además, nunca ha movido una máquina real. Con una conexión real en el archivo de la máquina, el trabajo movería la máquina a través de los motores de EH3D-DRILLPRO y EH3D-ROUTEPRO: lee antes sus notas, saca la herramienta, ten una mano en el interruptor de la máquina y está listo para parar el trabajo. Esos motores arman su compuerta de seguridad en cuanto conectan: la conexión real es la declaración del operador de que la máquina está lista. El proyecto es independiente: no lo ha hecho, respaldado ni soportado Bungard Elektronik, y los nombres de producto aparecen solo para decir con qué formatos de archivo y máquinas está pensado para funcionar.

## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.5.0` |
| Madurez | Funcional |
| Pruebas | 851 |
| Pila tecnológica | Rust |
| En hardware real | No. Se ha ejecutado solo en el simulador y en un ordenador; no se ha manejado ninguna máquina desde esta ventana |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura](#-estructura-del-repositorio) · [Relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Ventana y lanzador | 🟡 | Una ventana en Rust con un lanzador (la interfaz moderna o los programas clásicos), cinco temas y ocho idiomas; funciona en un ordenador y se ha mirado con imágenes del trabajo simulado. |
| Vistas | 🟡 | La vista en planta (agujeros por diámetro, trayectorias de fresado) y la vista 3D de la máquina con raíles, mesa perforada, puente móvil y almacén de herramientas, ajustada al tamaño de la mesa; ambas se arrastran y se amplían. Una trayectoria de fresado se dibuja a la profundidad a la que corta su herramienta y sigue la mesa medida; cada punto de la trayectoria tiene su altura, calculada a partir de la herramienta y de la mesa medida. |
| Archivos y panelización | 🟡 | Los archivos de taladrado, HP-GL y los archivos ZIP se abren desde un explorador, arrastrando y soltando o desde la línea de órdenes; la placa se repite en tres modos. Probado con los pequeños archivos de muestra de este repositorio. |
| Ajustes | 🟠 | El ancho y el fondo útiles de la mesa se cambian y se guardan en los archivos de la máquina; el resto de los archivos de máquina y herramientas se sigue editando con los programas clásicos. |
| Control de la máquina | 🔴 | El trabajo pasa por los motores de EH3D-DRILLPRO y EH3D-ROUTEPRO, así que en principio están todas sus conexiones; solo ha corrido en el simulador. La ventana de Conexión elige el enlace (el RS-232 del ordenador, un adaptador USB-RS232, el nodo EH3D o el servidor EH3D), lo prueba y lo guarda en el archivo de la máquina, y Pausa detiene la máquina al acabar el taladro o tramo en curso, con el cabezal separado de la placa (un trabajo del servidor no se puede pausar desde aquí). |
| Pruebas | 🟡 | Pasan 851 pruebas en un ordenador (`cargo test --all-targets --features gui`): el lanzador, los ajustes, la lectura de los archivos a la escena, los perfiles de máquina, el panel y la línea de órdenes. Ninguna toca una máquina. Incluyen una simulación con semilla fija de un trabajo que se corta y se reanuda, con fallos inyectados y recuperación. |
| Paquetes ya compilados | 🟠 | Un flujo de trabajo compila el programa para Windows (64 y 32 bits), y Linux con los archivos de muestra; las versiones publicadas de este repositorio los llevan. |

## 🎯 Resumen

* El **lanzador**: la interfaz moderna, o los programas clásicos de taladrado y fresado para una máquina con cambio de herramienta manual o automático; se arrancan como los programas que son cuando están junto a este. La elección se puede recordar.
* La **vista en planta**: la mesa con cada agujero por diámetro de broca y las trayectorias de fresado encima, que se arrastra con el ratón y se amplía con la rueda; un botón (o un doble clic) devuelve la vista a su sitio.
* La **vista 3D de la máquina**: raíles, mesa perforada, puente móvil y almacén de herramientas, con la mesa del tamaño fijado en la configuración. Se gira arrastrando, se amplía con la rueda y se mueve con Mayús o el botón derecho. Los perfiles de máquina (CCD/2, CCD, CCD Premium y CCD XL) salen de las medidas publicadas; la máquina se deduce de la mesa de la configuración.
* **Abrir archivos**: un archivo de taladrado, un archivo HP-GL o un archivo ZIP con un trabajo dentro, desde una ventana Abrir con explorador de carpetas y unidades, soltando los archivos sobre la ventana, con `Ctrl+O`, o dados en la línea de órdenes. Un nombre dentro de un archivo que saldría de la carpeta de trabajo no se lista, y no se lee ningún archivo por encima de un límite de tamaño.
* **Panelización**: copias de la placa en columnas y filas, colocadas por la separación entre placas, por la distancia de una a la siguiente o tantas como quepan en la mesa; las copias se dibujan y el trabajo las hace.
* El **trabajo**: se ejecuta con los motores de los programas clásicos y su archivo de máquina (`demo` simulador, `rs232`, `usb`, `node` o `server`), muestra el progreso mientras corre y plantea al operador las preguntas de la máquina (el husillo, el cambio de herramienta).
* La **placa y las herramientas**: una biblioteca de materiales base de muchos fabricantes (Bungard, Fortex, CIF, FR-4 genérico, CEM y FR-2, Isola, Panasonic, Shengyi, ITEQ, Ventec, Nelco, Arlon, Rogers, Taconic, Bergquist, DuPont, MG Chemicals, MSC, Yuxinda, ThinFlex), con los valores de sus hojas de datos cuando los fabricantes los publican (si no, el campo queda vacío), que se elige por material, grosor, cobre, caras de cobre y tamaño, y se recuerda; las herramientas del trabajo se listan como taladro o fresado con su avance y su velocidad, la que trabaja se ilumina, y cada valor tiene valores por defecto (según el diámetro de la broca y el material de la placa) o se puede pulsar y escribir. La lista une los materiales escritos a mano con la base de materiales de la suite (las placas laminadas, de PTFE y RF, con carga cerámica y de núcleo metálico que una máquina de placas puede taladrar y fresar: más de 650 en total), se acota por fabricante, por tipo o por las palabras escritas en una caja de búsqueda y va en orden alfabético; un material cuyo fabricante no da espesor o cobre también aparece, marcado como sin datos del fabricante, y la ventana pide esos dos valores (una caja para escribirlos, con valores habituales para empezar que nunca se presentan como datos del fabricante).
* **Planchas sin cobre para fresar y taladrar:** además de las placas con cobre, la biblioteca trae planchas lisas en sus grosores habituales (aleación de aluminio de 0,2 a 5 mm, cobre de 0,1 a 5 mm, PTFE de 0,2 a 5 mm, contrachapado de abedul, MDF, balsa y tilo de 0,5 a 5 mm, acrílico, policarbonato, ABS, POM, nailon, PVC, HDPE, PETG, G10 y papel fenólico). No llevan cobre (la ventana de la placa lo dice y oculta las caras de cobre) ni datos eléctricos que nadie publica para ellas, y cada tipo de material tiene sus propios valores de partida de velocidad, avance y profundidad por pasada para taladrar y fresar, siempre dentro de los límites del husillo.
* Los **ajustes**: el tema, el idioma, el tamaño útil de la mesa, la velocidad de la simulación (un trabajo tarda lo que tardaría la máquina, de x0,5 a x50), si el trabajo pregunta en los cambios de herramienta y al arrancar el husillo, y si esta ventana se abre directamente la próxima vez. Los botones se iluminan bajo el puntero y se hunden al pulsarlos.
* **Muescas en el exterior del panel:** en la ventana de Panelización el exterior se puede rutear con muescas que sujetan las placas hasta romperlas: cuántas por lado, de qué ancho y dónde (repartidas, cerca de los extremos o juntas en el centro); la vista del plano muestra los trazos cortados. El fabricante, el grosor y el tamaño de la placa también se eligen en listas desplegables.
* **Segunda cara de una placa (espejo):** en la ventana de panelización el trabajo se refleja de izquierda a derecha o de arriba abajo sobre los agujeros de fijación del trabajo, o sobre su propio centro si no tiene, taladrado y fresado a la vez; se puede deshacer y los ficheros originales no se tocan. Probado solo en pruebas automáticas, no en una máquina.
* **Un taladro, una línea o un texto a mano:** la ventana Añadir los sitúa escribiendo la posición, con una fuente de trazos propia para el texto; los ficheros del trabajo se escriben de nuevo en su propia carpeta, los originales no se tocan y Deshacer lo quita. Probado solo en pruebas automáticas, no en una máquina.
* **Husillo y cambiador a mano:** una ventana enciende el husillo y prueba el cambiador; cada arranque se pregunta antes, Pausa, Parada, Esc y el botón de emergencia lo detienen, y queda desactivada sin una conexión real (y a través del servidor). Probado solo contra el simulador, nunca en una máquina.
* **Rellenar figuras cerradas (apagado hasta que se pide):** en la ventana de Panelización las figuras cerradas del fichero de fresado se pueden rellenar con cortes rectos (y quitar otra vez el relleno); el ancho de la herramienta se fija al lado y dos líneas distan la mitad. Una figura dentro de otra queda en pie y el centro de la herramienta nunca se acerca a un contorno más que su radio. El fichero rellenado es una copia; el original no se toca. Además el panel se recorta, con un aviso, a 10 000 copias y 1 000 000 de agujeros y puntos. Probado solo en tests; no se ha cortado nada en una máquina.
* **Calibración de la mesa:** una pestaña de la ventana de Ajustes mide la altura de la mesa en una malla de puntos (7 por 5 por defecto), dibuja el mapa (azul abajo, rojo arriba) con la diferencia y la inclinación en mm por metro, y lo guarda con la máquina. Mientras no se conecte el nodo palpador, el palpador es simulado y la corrección de los trabajos aún no se aplica.
* **El trabajo sigue tras un fallo:** mientras un trabajo corre, lo que necesita para seguir (el archivo, el panel, los agujeros hechos) se guarda en tiempo real; si se cae la ventana, el equipo o el enlace, al volver a arrancar pregunta si seguir por donde iba o cancelarlo. La ventana se abre maximizada y los botones del trabajo son brillantes (verde para iniciar, azul para pausar, rojo para parar).
* **Avisos hablados:** además de los tonos, el fin del trabajo y la petición de herramienta pueden decirse con una voz, en el idioma y el género elegidos en la misma lista de sonidos (`sound_finish = voice:es:f`). Las voces de la carpeta `voices/` son sintéticas (Piper) y de uso libre, con una frase lenta y formal; hay voces en inglés, español, italiano, alemán y francés (femenina y masculina) y en portugués y chino (masculina), el japonés no tiene ninguna libre de distribuir y suena con el tono, y no hay grabación real de una persona: pon tus propios archivos WAV en las mismas carpetas y los sustituyen. Mira `voices/README.txt`.
* **Un catálogo de herramientas:** una ventana (desde la de herramientas) lista más de 450 herramientas con el mango de 1/8 de pulgada (3,175 mm) del portabrocas de una Bungard, en doce tipos: las brocas desde la serie micro de 0,05 mm hasta 7 mm (pequeñas, de gama media y grandes con rompevirutas), brocas para ranuras, fresas de diamante, de corte descendente, ascendente, rompevirutas y con recubrimiento de diamante, fresas rectas, fresas en V, de punta esférica, brocas de centrar y avellanadores. Cada una tiene su serie, la longitud de su filo y las vueltas, los avances y la profundidad de pasada de la tabla del fabricante para FR-4; al pulsar una se dibuja (con sus medidas) y se dice para qué sirve, y un husillo que gira menos que la tabla (24 000 vueltas por defecto, se cambia en la ventana) recibe la misma herramienta con los avances reducidos en proporción. Una fresa en V indica qué ancho tiene su surco a una profundidad. La placa de ejemplo trae el aislamiento de cuatro pistas, cortado con una fresa en V (herramienta 3 de la tabla de fresado).
* **Los trabajos siguen la mesa, y el nodo del cabezal de taladro:** una casilla de la pestaña de calibración hace que el taladrado y el fresado corrijan su Z con el mapa de la mesa (solo un mapa completo, solo cuando se pide); una ventana (desde la de Conexión) fija cómo se llega a EH3D-NODE-BUNGARD-AUX (sin usar, directo o por el servidor), su dirección y token y si se muestra su cámara, y enseña la imagen de la cámara, la velocidad y la temperatura del husillo, la salida de protección y una medida de la mesa bajo el cabezal. Por el servidor consulta el nodo mediante el servidor, con la dirección, el token y el id de máquina de la ventana de conexión (el servidor guarda el token del nodo); el palpador de la calibración sigue simulado. En un nodo escrito `https://` la ventana guarda además la huella de su certificado y avisa si falta o ha cambiado (sin probar en placa).
* **Más fácil de leer y de mover:** la lista de herramientas de la tarjeta del trabajo se desplaza en vez de empujar las capas fuera de la ventana, todas las listas desplegables abiertas tienen una barra que funciona (arrastrar, pulsar, rueda), un botón de la vista 2D mueve solo el diseño sobre la placa y la mesa, cada herramienta de fresado tiene su propio color en las vistas 2D y 3D (un archivo con tres fresas muestra tres colores), y las muescas se cortan en el exterior de una placa aunque haya una sola copia, y solo en el exterior, nunca en las cajeras y pistas del interior.
* **Animaciones discretas:** las pantallas y las ventanas aparecen con un fundido y, mientras corre un trabajo, el anillo del cabezal respira y emite una onda, las rayas de las trayectorias por cortar avanzan sobre ellas, una luz cruza la barra de progreso y la herramienta que trabaja respira en la lista. En reposo nada se mueve.
* **Un resumen antes de empezar:** sobre la vista del trabajo, una ventana enumera qué hace, cuánto tarda, hasta dónde llega cada eje (una simulación en seco del plan exacto) y qué parece mal en el archivo (un trabajo minúsculo o lejos de la esquina, mayor que la mesa o estirado por una escala distinta de 1); Aceptar inicia el trabajo y Cancelar lo deja. Un plan que sacaría un eje de su recorrido se rechaza (`dry_run = reject`, por defecto) o solo se avisa (`warn`); `confirm_start` en el archivo de la máquina quita la ventana. La medida y el resumen vienen de `eh3d-summary` en EH3D-COMMON, de modo que todos los programas dicen lo mismo.

## 🧩 Papel en EH3D

EH3D-BUNGARD-GUI es la interfaz moderna de las máquinas Bungard en la familia EH3D. Depende por ruta de las carpetas hermanas EH3D-COMMON (la escena, los temas y los textos en ocho idiomas de `eh3d-view`, y el lector de ZIP de `eh3d-archive`), EH3D-DRILLPRO y EH3D-ROUTEPRO (sus motores y sus programas clásicos): deben estar junto a esta.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-BUNGARD-GUI: quién lo usa, qué contiene y de qué depende" width="100%">
</p>

Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba contra el código.

## 🖼️ Capturas de pantalla


<p align="center">
  <img src="images/screenshots/main.png" alt="pantalla principal" width="100%">
</p>

<p align="center"><em>La pantalla principal: el trabajo con sus herramientas a la izquierda, la vista en planta de la placa en el centro y la máquina en 3D a la derecha, con el progreso del trabajo debajo.</em></p>

<p align="center">
  <img src="images/screenshots/viewer-3d.png" alt="máquina en 3D" width="100%">
</p>

<p align="center"><em>La máquina en 3D, girada de lado: el bastidor, la mesa y el cabezal sobre la placa, con el botón de parada de emergencia y el botón que abre el panel que mueve la máquina.</em></p>

<p align="center">
  <img src="images/screenshots/atc-slots.png" alt="posiciones de las herramientas en la barra" width="100%">
</p>

<p align="center"><em>Las posiciones de las herramientas en la barra del cambiador: cada herramienta del trabajo tiene su hueco y el trabajo no empieza mientras alguna no lo tenga.</em></p>

<p align="center">
  <img src="images/screenshots/settings.png" alt="ajustes generales" width="100%">
</p>

<p align="center"><em>La ventana de ajustes, pestaña General: tema, idioma, unidades, velocidad de la simulación y pantalla completa.</em></p>

<p align="center">
  <img src="images/screenshots/board.png" alt="ventana de la placa" width="100%">
</p>

<p align="center"><em>La ventana de la placa: fabricante, material, grosor, cobre y tamaño, con una biblioteca de más de 650 materiales base.</em></p>

## ✨ Funciones

* Temas: Forge (el predeterminado), Neon Arcade, Glass Pro, el gris clásico de Windows y uno que sigue los colores de Windows.
* Ocho idiomas en toda la ventana: inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.
* Los cuadros de texto tienen el menú del botón derecho (Cortar, Copiar, Pegar, Seleccionar todo, Deshacer) y aceptan los atajos habituales; el ancho de la lista del trabajo, de la vista en planta y de la vista de la máquina se ajusta arrastrando las barras finas que hay entre ellas (un doble clic devuelve el valor por defecto); la ventana puede ocupar toda la pantalla (F11 o Ajustes); se avisa de una placa que no cabe en la mesa de la máquina activa, ni siquiera girada 90 grados; y la lista de placas está en orden alfabético y también muestra a la vez las placas de todos los fabricantes.
* Perfiles de máquina con las medidas publicadas y una mesa ajustable: la máquina en 3D crece con el área útil de la configuración.
* Una ventana de máquinas y estaciones: con la conexión al servidor muestra todas las máquinas del servidor agrupadas por estación, lo que hace cada una, su trabajo con el progreso, los trabajos listos, y elige la máquina a la que van los trabajos de la ventana; `--fleet ARCHIVO.json` muestra una respuesta guardada sin servidor.
* Al elegir un modelo de máquina en los ajustes, las dos vistas se ajustan a su mesa: el plano 2D, la máquina 3D (bastidor, carriles, puente y almacén de herramientas de ese modelo) y el zoom empiezan de nuevo con las medidas nuevas.
* Trabajos en archivos ZIP: se muestran el primer archivo de taladrado y el primero de fresado, y los demás se listan para cargarlos con un clic.
* Panelización en tres modos (separación, paso, tantas como quepan) con las copias dibujadas en la mesa.
* Progreso del trabajo en vivo y las preguntas de la máquina al operador.
* Una línea bajo la barra de progreso dice qué está haciendo el trabajo: la herramienta en uso (número, diámetro, tipo, nombre en el catálogo y lugar en el rack), sus pasos hechos sobre el total, la herramienta siguiente, las herramientas terminadas, el tiempo restante y el estado; es igual en la simulación. El diseño queda bloqueado mientras la máquina trabaja.
* Una ventana Acerca de con la versión, la licencia y la conexión en uso.
* Ajustes en pestañas con todos los modelos Bungard MTC y ATC (mesa, cambiador de herramientas, límites) y las unidades de pasos y coordenadas (mm o mil), todo con efecto real en el trabajo.
* Un botón de emergencia que se puede mostrar y ocultar, y que se mueve, con la máquina parada, arrastrando con el dedo o el ratón el tirador de al lado (o el propio botón con el botón derecho del ratón); tocar el botón siempre para. Una parada puesta solo se quita manteniendo pulsado el botón un segundo (`estop_release_hold_s` en el archivo de ajustes). Él y los botones de parar actúan al bajar el botón del ratón, sigue al alcance por encima de cualquier ventana o lista abierta, y Esc detiene un trabajo en marcha antes de cerrar nada (probado solo en pruebas, no en una máquina); Start se apaga mientras el trabajo corre y vuelve con Pausa o Stop; la simulación sigue en segundo plano.
* Un panel para mover la máquina a mano (el botón con cuatro flechas de la barra de la vista plana): una cruz para X e Y y una columna para Z, pasos de 0,01 a 50 mm o una flecha mantenida, tres velocidades, la posición de la máquina y del trabajo, los ceros, inicio y cuatro posiciones guardadas. El cabezal se mueve en la vista plana y en la 3D y, con enlace, por el jog de la ventana Offset de DRILLPRO y ROUTEPRO; no se mueve mientras corre un trabajo o está la parada de emergencia. Los pasos y las velocidades están en un archivo (`bungard-gui.jog.cfg`). Con un enlace real pregunta antes, con un sí y un no, de que la máquina vaya a su origen (en el primer movimiento y al cerrar el panel). No probado en una máquina real. Con un enlace real no se ofrecen las tres velocidades: la velocidad es la de la máquina.
* Abrir otro fichero o cerrar la ventana con cambios sin guardar pregunta antes; cerrar con un trabajo en marcha pregunta si pararlo y salir o seguir trabajando. Un trabajo cortado sigue con su giro, su placa y las herramientas de las cargas anteriores, y una placa movida en la ventana no se envía al servidor EH3D, que aún no admite ese desplazamiento (probado solo en tests, no en una máquina).
* Una vista 2D que sigue cada herramienta, gira juntos los archivos de taladrado y fresado y mueve la placa; una biblioteca de más de 650 materiales base; sonidos al terminar el trabajo y en el cambio de herramienta.
* Archivos de otros programas: el contorno de una placa Gerber (`.GKO`, `.GM1`, `.GML` o un `.GBR` que se declara perfil) y un dibujo DXF se abren como trabajos de fresado; los círculos y arcos de los archivos de trazado (`CI`, `AA`, `AR`) se cortan en cuerdas según el ángulo de cuerda de la configuración.
* Un trabajo que no cabe en la mesa se rechaza antes de empezar; la ventana Abrir lista los últimos archivos abiertos; la ventana de herramientas cuenta los agujeros de cada broca en la placa y en todos los trabajos, con un botón que pone los contadores a cero.
* El ancho y el fondo de la placa se intercambian con un toque (un botón en la ventana de placas y un icono en la vista 2D que gira la placa sola, con el diseño donde está), porque una placa que no entra en la máquina muchas veces entra girada; las herramientas de la barra de los modelos ATC se dibujan redondas en 3D; un fallo dentro de un trabajo para la máquina y se muestra, y cada cierre inesperado queda también en `eh3d-crash.log` en la carpeta de configuración.
* La ventana de herramientas se abre sobre un archivo que abres (desde la ventana Abrir, los recientes o soltándolo), como los programas clásicos muestran las herramientas de un archivo tras cargarlo; una casilla de los ajustes lo desactiva.
* Listas desplegables donde una elección tiene muchos valores: el tema, el idioma, el modelo de la máquina y el sonido de cada evento se eligen en una lista que se desplaza, en lugar de filas de botones. El final del trabajo y la petición de herramienta tienen cada uno su lista de 60 sonidos, de los agudos a los graves (carillones, notas que suben y bajan, fanfarrias, pitidos, alarmas, golpes, sirenas), el tono estándar, ninguno o un archivo propio; al elegir uno suena.
* **Luz y verificación de calidad con la cámara del cabezal:** la ventana del nodo enciende y apaga el aro de LEDs, y la ventana Verificación de calidad mira la placa después del trabajo: juzga los agujeros del trabajo (que estén, redondos, del tamaño justo, en su sitio), los canales fresados (tan anchos como la herramienta, regulares, sin estrechamientos) y la propia foto, marca cada agujero sobre la imagen, muestra un veredicto grande como un cartel (CORRECTO, NO CORRECTO o no se puede juzgar) y hace que el aro diga lo mismo en color. Los perfiles (estándar, paso fino, prototipo), las tolerancias, la escala y su calibración con un agujero conocido se guardan en un archivo y se entregan al servidor. El resultado también puede decirse en voz alta: dos sonidos más en los ajustes, para una comprobación correcta y otra que no lo es, cada uno apagado, un pitido, un sonido del catálogo, un archivo tuyo o una voz que dice que la comprobación visual de la placa es correcta o no es correcta, como los otros sonidos.
* **Una máquina en 3D que se comporta como la real:** en reposo el cabezal espera en home, y mover la placa en la vista en planta nunca lo mueve. Al empezar un trabajo la máquina arranca, hace home, viaja al primer punto del trabajo y solo entonces empieza el trabajo, con el cabezal siguiéndolo, en taladrado y en fresado; al terminar vuelve a home. Las barras de las listas tienen sus flechas arriba y abajo.
* **Dos husillos y un catálogo que los conoce:** la máquina lleva el husillo original (63000 rpm) o el que tiene variador de frecuencia (24000 rpm), que se elige en los ajustes, cada uno con sus límites (vueltas, avances XY y Z, herramienta más gruesa) guardados en el archivo de ajustes. En la ventana de herramientas cada herramienta tiene un botón Catálogo: se elige una broca o fresa y sus velocidades, avances y pasadas pasan a la herramienta. Si el husillo no puede darlos, la ventana lo dice: sugiere los valores que sí puede usar (el mismo bocado por vuelta, XY o Z más lentos) o marca la herramienta como incompatible y no deja tomarla. Las listas de placas muestran 16 materiales a la vez.
* **Taladrado, fresado o ambos, herramienta a herramienta:** el taladrado y el fresado del trabajo se activan o desactivan en el panel izquierdo y en la ventana de herramientas (con los dos: primero el taladrado y luego el fresado, uno detrás de otro, sin que la máquina vuelva a home entre medias), y el punto de cada herramienta la desactiva para que el trabajo la deje fuera.
* **Varios archivos a la vez y ejemplos profesionales:** la ventana Abrir elige dos o más archivos con Ctrl+clic o Mayús+clic (taladrado y fresado juntos; varios del mismo tipo forman un solo trabajo, con las herramientas numeradas por su diámetro). La carpeta `examples` del paquete trae cuatro diseños de complejidad real, cada uno con su archivo de taladrado y de fresado: una placa de microcontrolador de 32 bits (cabezales, muesca USB, anillo de vías del LQFP), un frontal analógico de cuatro canales (amplificadores DIP, BNC y bornas, anillos de guarda, una ranura de aislamiento), un amplificador y filtro de 2,4 GHz (SMA de borde, vallas de vías, cosido del blindaje, fresado de aislamiento a lo largo de la línea de 50 ohmios) y una fuente de 5 V 3 A (TO-220, electrolíticos, vías térmicas).
* **Ocho idiomas:** toda la ventana habla inglés, español, italiano, alemán, francés, portugués (de Portugal), chino y japonés, los ocho de la suite. Un idioma que la ventana tenía antes y ya no tiene, pedido con `--lang`, da inglés y lo avisa.
* **Windows sin la ventana negra:** los programas con ventana (este, DRILLPRO, ROUTEPRO y PHOENIX-CNC) ya no abren consola en Windows; si se lanzan desde un terminal siguen escribiendo allí su ayuda y sus errores. **Ventanas que se mueven:** toda ventana sobre la principal se arrastra por su parte superior y lleva una X en la esquina superior derecha.
* **Vista previa en la ventana de abrir:** a la derecha de la lista se dibuja el plano del archivo de taladro o de fresado elegido, antes de abrirlo (agujeros con su diámetro, trayectos, tamaño de la placa). Un interruptor debajo lo activa o lo quita y la lista ocupa el sitio que deja el plano; la elección se guarda. Un archivo que no se lee entero (una ranura, un número ilegible) no tiene plano.
* **Edición del trabajo en el visor 2D:** una herramienta de la lista de la izquierda se puede quitar del trabajo (sus agujeros o trayectos desaparecen del archivo y de todos los visores); en el visor 2D la herramienta de selección toma agujeros y trayectos con un clic o con un recuadro (de izquierda a derecha: lo que queda por completo dentro; de derecha a izquierda: lo que el recuadro toque; Ctrl o Mayús suma), y se pueden copiar, pegar unos milímetros más allá, cortar y eliminar, con los botones o con Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+A y Supr. Los archivos que escribe una edición son nuevos; el original no se cambia nunca.
* **Relieve e iconos en todas partes:** botones, casillas, cajas de texto, barras de las listas (con sus botoncitos de flecha) y las cajas de las listas tienen degradado, borde de luz y sombra, y responden al puntero con un brillo y hundiéndose al pulsarlos, en todos los temas; la X de la esquina de una ventana es roja, gira y brilla bajo el puntero; los botones pequeños del visor 2D y de la ventana de abrir son iconos con una nota que dice su nombre.
* **Más edición en el visor 2D, empezar por una herramienta y puertos serie:** lo elegido se puede arrastrar (o mover con las flechas: 1 mm, 0,1 mm con Mayús, 10 mm con Ctrl), cortar, y cada edición se puede deshacer y rehacer; en un panel, un agujero de cualquier copia es el mismo agujero de la placa. Cada herramienta de la lista tiene un botón para empezar el trabajo por ella (las anteriores se dejan fuera) y muestra cuántos agujeros o trayectos van hechos del total. Tras panelizar, las dos vistas vuelven al centro del trabajo. La ventana de conexión lista los puertos serie del sistema para RS-232 y USB-RS232 y toma el primero por sí sola.
* **Launcher, paneles y capas con relieve:** las tarjetas del launcher y los paneles tienen degradado, sombra y brillo bajo el puntero, la lista de herramientas del trabajo y las casillas de las capas también responden al puntero, y el "<" que vuelve al launcher es ahora un botón con su nota.
* **El cambiador de herramientas de los modelos ATC:** antes de empezar un trabajo, una ventana muestra las ranuras de la barra (la ranura 0 es la herramienta de prueba, en el husillo, y queda libre) y qué va en cada una, en los puestos elegidos para ellas; un trabajo con más herramientas de las que caben se hace por cargas: las que caben, una parada para recargar la barra y el resto. Las herramientas del taladro y del fresado comparten carga mientras quepan.
* **La barra de herramientas de los modelos ATC:** la barra del extremo de la máquina donde esperan las herramientas se dibuja en la vista en planta y en la 3D: sus puestos en línea con su número, las herramientas en ellos (el color de su tamaño y su número), la herramienta del cabezal, la que se va a coger y el puesto libre donde se deja la usada. Un botón de la ventana de Ajustes abre una ventana donde se fija la posición exacta (X, Y, Z) de la primera y de la última herramienta y el número de puestos; los puestos intermedios se reparten a partes iguales y se guardan en el archivo de la máquina con los demás puestos del cambiador, junto a las longitudes de las herramientas (38 mm, 21 mm del anillo a la punta), la altura a la que viaja la pinza por encima de las herramientas y el lado por el que entra. **Nada de esto se ha probado en una máquina real.**
* **Dónde está cada herramienta en la barra (modelos ATC):** las herramientas no tienen que estar en la barra en el orden en que las usa el trabajo. La ventana «Posiciones en la barra» (un botón bajo la lista de herramientas) lista cada broca y cada fresa del trabajo con una lista desplegable de puestos para cada una; el trabajo no arranca mientras una herramienta no tenga puesto, dos compartan uno o un puesto no esté definido en el archivo de la máquina, y el aviso dice cuáles. Los puestos se guardan para cada máquina, por el tipo y el diámetro de la herramienta y por su número, y «Asignar en orden» y «Borrar asignación» los llenan y los vacían. Cada cambio de herramienta, en los motores de este ordenador y en la petición al servidor, va al puesto que tiene la herramienta.
* **Actualizaciones desde GitHub:** el botón Actualizar de la ventana Acerca de busca la última versión de este repositorio, muestra la versión instalada y la nueva con las notas de la versión como texto plano, descarga el paquete del sistema (Windows de 64 o 32 bits, o Linux), comprueba su SHA-256 con el archivo `.sha256` de la versión y solo entonces lo pone en lugar del programa en marcha, guardando el viejo para poder deshacer la actualización. Un paquete que no lleva el programa en la carpeta de la versión que anuncia la publicación no se instala. Una release posterior a la 0.3.0 solo se instala con su ficha firmada con la clave de las releases, `eh3d-release.json`, que tiene que nombrar este programa, esa versión y el paquete descargado; una release que publica una ficha o una firma tiene además que coincidir con ella. Pregunta siempre (nunca instala por sí solo), no envía nada de la persona ni de la máquina y se puede apagar; mirar al arrancar, las horas entre dos búsquedas y la dirección de la API están en el archivo de ajustes (`updates`, `updates_at_start`, `updates_interval_hours`, `updates_api_url`). Se prueba contra un servidor local que hace de GitHub, no contra las versiones reales. Cuando una consulta encuentra una versión posterior, una línea en la ventana principal lo dice y nombra la ventana de actualizaciones.
* **El husillo dibujado:** la vista 3D dibuja el husillo original con las medidas de su hoja de datos; las ocho medidas están en el archivo de ajustes (`spindle_drawing`, en mm).
* **La máquina cambia las herramientas, y la simulación lo muestra:** en los modelos ATC nunca se pide una herramienta al operario, ni al taladrar ni al fresar: el cabezal va al puesto de la herramienta en la barra, la toma (dejando la que llevaba en su propio puesto), vuelve a la placa y trabaja. La vista 3D sigue los pasos del plan, así que se ven los viajes a la barra, los cambios y las penetraciones, y su husillo es el original a tamaño real (174 mm de largo, cuerpo redondo de 33 mm, nariz de 20 mm con un collar de 27 mm) con la herramienta del trabajo en la pinza. En la simulación, un archivo de máquina sin posiciones de la barra se planifica con las posiciones con que se dibuja la barra; con una conexión real se piden las herramientas hasta que se fijen las posiciones.
* **La barra superior** agrupa sus botones medianos, cada uno con un dibujo y una palabra: el archivo; la placa, las herramientas y las copias; los ajustes, la conexión y los nodos; y el programa.
* **Catálogo de Bungard en la biblioteca de placas:** los cuatro materiales Bungard llevan los datos del catálogo 2024/25 (espesores de 0,5 a 2,5 mm, cobre de 18, 35 y 70 um y 105 um a 1,5 mm, los cortes estándar y los paneles de 510 x 570 y 510 x 1150 mm; paneles FR2, FR3 y CEM-1). Las flechas del catálogo de husillos, del control de calidad y de los materiales, y las cajas de los números, tienen también iconos y relieve.
* **El servidor desde la línea de órdenes:** `bungard-gui --server-status` pregunta al servidor EH3D cómo está y muestra las métricas del enlace, y `bungard-gui --machines` lista las máquinas y las estaciones del servidor, ambos sin ventana. Leen `server_address`, `server_token`, `server_machine` y los límites del enlace del archivo de máquina (`server_timeout_s`, 1 a 120, 15 por defecto; `server_retries`, 0 a 5, 2 por defecto; `server_mdns`, `off` por defecto; `server_max_answer_mib`, 1 a 256, 8 por defecto) y preguntan a través del cliente de la suite (`eh3d-serverclient` de EH3D-COMMON): un límite de tiempo y reintentos con pausas crecientes en cada petición, y las negativas del servidor se explican por su código en el idioma del sistema.

## 🔌 Interfaces

* **Ventana:** el lanzador y el visor, con el ratón y el teclado (`Enter` acepta la elección del lanzador, `Esc` vuelve atrás, `Ctrl+O` abre archivos).
* **Línea de órdenes:** `bungard-gui [ARCHIVO...] [--drill ARCHIVO.NCD] [--route ARCHIVO.PLT] [--zip TRABAJO.ZIP] [--lang CÓDIGO] [--theme NOMBRE] [--data DIR] [--connection ARCHIVO] [--screen launcher|viewer] [--machine MODEL]`; los archivos sin opción se abren como dice su extensión. `--modal`, `--panel`, `--yaw`, `--shot` y `--start` fijan una ventana, el panel, el giro de la vista 3D, una imagen de la ventana y el inicio del trabajo, para las imágenes. `--help` (o `-h`) y `--version` (o `-V`) imprimen las opciones y la versión y terminan; una opción mal escrita, repetida o con un valor sin sentido (un panel de cero, un zoom de 0, un nombre de ventana que no existe) es un error que lo dice, y un idioma o un tema desconocido nombra las opciones válidas.
* **Un archivo que no se lee entero no se acepta:** un trazado con una coordenada que no es un número se rechaza, y un archivo de taladrado con ranuras o un trazado así no se une, gira ni edita en una copia que las perdería sin avisar.
* **Registro:** el programa escribe `bungard-gui.log` en la carpeta de ajustes (`%APPDATA%\EH3D` en Windows, `~/.config/eh3d` en otros sistemas; los anteriores son `bungard-gui.log.1`, `.2`...). Cada línea lleva la hora local, los segundos desde 1970, la versión, el proceso, el nivel y la parte del programa. Registra el arranque (versión, sistema, opciones, carpetas, los ajustes leídos), los cambios de la ventana (foco ganado o perdido, minimizada, maximizada, pantalla completa, tamaño, pantalla), la pantalla y la ventana superior, cada acción de los botones, los archivos abiertos o soltados y lo que encontró su lectura, la conexión (probada, guardada, fallida), el trabajo (inicio, pausa, parada, fin de cada parte, preguntas de la máquina, parada de emergencia), los avisos en rojo, la actualización, el archivo de recuperación, los hilos de fondo, un latido con la memoria del proceso y del sistema y los tiempos de los fotogramas, un pánico con su traza y, en Windows, una excepción no controlada del sistema. Una línea está en el disco en cuanto se escribe; la misma línea repetida solo se cuenta y una avalancha de líneas se corta. Las contraseñas, las claves y los tokens no se escriben nunca. Un arranque que termina por sí mismo escribe `=== clean exit`; el siguiente arranque, si no la encuentra, dice `previous run ended without a clean exit` y copia las últimas líneas del registro anterior. El archivo de ajustes admite `log = yes|no` (yes), `log_level = error|warn|info|debug` (info), `log_max_kb` (1024: tamaño al que se empieza un archivo nuevo, de 64 a 65536), `log_files` (3: cuántos archivos se guardan, de 1 a 20) y `log_heartbeat_s` (30: segundos entre dos latidos, de 5 a 3600). La ventana Ajustes tiene, en la pestaña General, una sección Registro con el interruptor, el nivel de detalle (error, warn, info, debug), el tamaño máximo de un archivo (256 KB, 1, 4 o 16 MB) y dos botones, uno para abrir la carpeta del registro y otro para copiar la ruta de su archivo; los cambios se aplican la próxima vez que se inicie el programa. Una ejecución de captura (`--shot`) no escribe registro.
* **Informe:** el botón Informe de la ventana de herramientas abre una ventana con las piezas (las copias del panel), los agujeros y los trayectos por herramienta, el tiempo que se espera que dure el trabajo (una estimación) y lo que parece mal (un trabajo vacío, trabajo fuera de la mesa, una placa que no cabe, un trabajo más largo que el límite), y un botón lo copia todo como texto. `bungard-gui --report --drill ARCHIVO.NCD --route ARCHIVO.PLT [--panel COLUMNAS,FILAS] [--lang CÓDIGO]` escribe el mismo informe en el terminal, sin ventana. Las cifras de la estimación (segundos que tarda un agujero, velocidad del cabezal y del corte, segundos de un cambio de herramienta, el límite de un trabajo largo) están en `bungard-gui.report.cfg`, junto al archivo de ajustes, sobre las que vienen en `src/report_defaults.cfg`. Las palabras están en `locales/report/`, un archivo por cada uno de los ocho idiomas.
* **Máquina:** a través de los motores de EH3D-DRILLPRO y EH3D-ROUTEPRO y el archivo de máquina que comparten: el RS-232 del ordenador, un adaptador USB-RS232, el EH3D-NODE-BUNGARD o EH3D-SERVER. Sin archivo de máquina el trabajo se ejecuta en el simulador.

## ⚙️ Configuración

La conexión es el **archivo de la máquina** de EH3D-DRILLPRO y EH3D-ROUTEPRO (`machine.cfg`, con `connection = demo|rs232|usb|node|server` y cada valor afinado en una máquina real): `--connection ARCHIVO` apunta a él, y sin uno el trabajo se ejecuta en el simulador. `--data DIR` es la carpeta con los archivos de máquina y herramientas de los programas clásicos (`DRILLPRO.DCF`, `DRILLPRO.DTD`, `ROUTEPRO.RCF`, `ROUTEPRO.RTD`; la carpeta `testdata/` tiene muestras). La ventana de ajustes cambia el ancho y el fondo útiles de la mesa y los guarda en esos archivos. Lo que la ventana recuerda (la elección del lanzador, el idioma y el tema) se guarda en un pequeño archivo en la carpeta de ajustes del usuario, con los demás programas de EH3D. `--theme forge|neon|glass|windows-classic|system` y `--lang en|es|it|de|fr|pt|zh|ja` eligen el aspecto y el idioma. Un archivo de taladros que no declara el formato de sus números se rechaza hasta elegirlo con `--drill-format NOMBRE` (`mils`, `inch-2.4-tz`, `inch-2.4-lz`, `metric-3.3-tz`, `metric-3.3-lz`; guardado en `DRILLPRO.FMT` de la carpeta de datos). En la ventana, un taladrado rechazado abre una pregunta con los formatos y su explicación: solo un clic elige, un formato que no lee el archivo no se guarda, y la pestaña del trabajo de los ajustes lo cambia después.

**Todos los ajustes en un solo archivo.** La ventana de conexión guarda el archivo de la máquina, los archivos de máquina y de herramientas de los dos programas y los archivos de ajustes de este programa en un solo archivo («Guardar todos los ajustes») y los recupera («Recuperar todos los ajustes»): antes se lee y comprueba la copia entera, cada archivo sustituido se conserva como `.bak` y no se guarda ni se arranca nada hasta reiniciar el programa. El trabajo por reanudar, el mapa de la mesa y los registros no forman parte de ella.

**Las profundidades las escribe el operario.** La tabla de herramientas de ejemplo de `testdata/`, los valores por defecto de la ventana de herramientas y una broca tomada del catálogo nunca dan por sí solos a una fresa más de 0,1 mm: escriba la profundidad de cada herramienta (por ejemplo 1,9 para recortar una placa de 1,6 mm). Las tablas que ya tenga no se cambian.

**Cambiador de herramientas (modelos ATC).** El cambiador lee cinco líneas más del archivo de la máquina, después de las posiciones del soporte, cada una con una clave y un valor en mm: `RACK_TOOL_LENGTH` (38), `RACK_RING_TO_TIP` (21), `RACK_CLEARANCE` (8: cuánto por encima de las puntas de las herramientas viaja el mandril de una posición a otra), `RACK_APPROACH` (-8: el lado de la barra por el que entra el mandril en X, negativo desde el lado de la mesa, 0 directo hacia abajo sobre la posición) y `RACK_REACH_X` (150: cuánto más allá del borde de la mesa puede estar la barra). Un archivo sin ellas usa estos valores. La altura a la que se agarra una herramienta es la Z de su posición (se fija en la ventana de la barra de herramientas). **Nada de esto se ha comprobado en una máquina ATC real y quedan cuatro dudas:** el lado por el que debe entrar el mandril, la Z a la que se agarra una herramienta, cuántas posiciones tiene la barra de cada modelo (15 aquí: la herramienta de prueba, 14 herramientas y el detector de rotura) y si el lector DOS original del archivo de la máquina acepta las líneas `RACK_`. Hasta que una máquina responda, se ajustan en el archivo.

## 🚀 Inicio rápido

```bash
cargo build --release --features gui
cargo test --all-targets --features gui
cargo clippy --all-targets --features gui -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Ejecútalo con `run.bat` (Windows) o `./run.sh` (Linux y macOS); ambos compilan la ventana primero si hace falta y, sin argumentos, abren el lanzador con la placa de prueba de `testdata/` en el simulador. Necesitan Rust y las carpetas hermanas `EH3D-COMMON`, `EH3D-DRILLPRO` y `EH3D-ROUTEPRO`. `cargo run --release --features gui -- --zip TRABAJO.ZIP` abre un trabajo empaquetado en un archivo ZIP. En Linux la ventana necesita X11 o Wayland.

## 🧪 Pruebas

La suite tiene 851 pruebas (`cargo test --all-targets --features gui`). Comprueban el lanzador y lo que recuerda, los ajustes, cómo un archivo de taladrado o HP-GL se convierte en la escena, los perfiles de máquina, el panel y la línea de órdenes. Los motores que usa (protocolo, movimiento, puerta de seguridad) se prueban en EH3D-DRILLPRO y EH3D-ROUTEPRO. La CI también ejecuta `cargo fmt --check` y `cargo clippy` con los avisos como errores, y `python -I tools/ci_validate.py` comprueba el manifiesto, las versiones, el registro de cambios y los ocho README.

## 🏗️ Compilación y publicación

La versión vive en `Cargo.toml` y en `eh3d.project.json`, y cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilan la ventana (`cargo build --release --features gui`) y `test.bat` / `test.sh` ejecutan las pruebas; ninguno cambia la versión.

**Paquetes ya compilados:** el flujo `Release binaries` de este repositorio compila el programa para Windows (64 y 32 bits), y Linux, cada paquete con la licencia, este README y los archivos de prueba como ejemplos, y su SHA-256. Las versiones publicadas de este repositorio los llevan.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-BUNGARD-GUI" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-BUNGARD-GUI/
├── src/
│   ├── gui.rs                                   la ventana: lanzador, vista en planta, vista 3D, progreso del trabajo
│   ├── gui/extra.rs                             abrir archivos, panelización, ajustes de la mesa, Acerca de, mover las vistas
│   ├── gui/fleet.rs                             ventana de máquinas y estaciones del servidor
│   ├── inspection.rs gui/inspect.rs             la verificación de calidad del trabajo con la cámara
│   ├── gui/machine3d.rs                         la máquina de la vista 3D: arranque, home, primer punto, trabajo
│   ├── gui/opener.rs  gui/board.rs              ventanas Abrir, placa, herramientas y ajustes
│   ├── jobs.rs                                  un archivo de taladrado o HP-GL convertido en la escena que dibujan las vistas
│   ├── boards.rs                                la biblioteca de materiales base, unida a la base de la suite
│   ├── machines.rs                              los perfiles de las máquinas Bungard y el área de trabajo según la mesa
│   ├── launcher.rs                              las opciones del lanzador, los programas clásicos y lo que se recuerda
│   ├── link.rs                                  la conexión del archivo de máquina: qué claves escribe
│   ├── configbundle.rs                          todos los ajustes y tablas guardados en un archivo y recuperados
│   ├── machinefile.rs                           el archivo de máquina entero: comprobar, guardar una copia, recuperar una copia
│   ├── machinefile_text.rs                      las palabras de los botones del archivo de máquina entero
│   ├── applog.rs gui/diag.rs                    el archivo de registro del programa y lo que le cuenta la ventana
│   ├── report.rs  gui/reportpane.rs             el informe de un trabajo para copiar (ventana y --report)
│   ├── cli.rs                                   la línea de órdenes
│   ├── lib.rs bin/                              la raíz de la biblioteca y el ejecutable bungard-gui
│   ├── spindle.rs                               los dos husillos, sus límites y si una herramienta les sirve
│   ├── updates.rs gui/update.rs                 la actualización desde GitHub: versión, paquete, suma de control, instalación y deshacer
│   ├── jog.rs jog_text.rs                       el panel manual: lógica y textos
│   ├── jog_defaults.cfg                         los valores iniciales del panel manual
│   ├── catalogue.rs defaults.rs                 el catálogo de brocas y los valores de herramienta
│   ├── profile.rs                               el perfil de aluminio de los ejes
│   ├── jobflow.rs jobinfo.rs                    el orden de un trabajo y la barra de estado
│   ├── slots.rs panes.rs                        los sitios de herramienta y las tres vistas
│   ├── recovery.rs                              el trabajo guardado para seguir tras un fallo
│   ├── report_defaults.cfg                      las cifras del informe de un trabajo
│   ├── reportcmd.rs                             la orden --report, sin ventana
│   ├── server_wire.rs servercmd.rs              las peticiones al servidor y --server-status
│   ├── sshsig.rs updates_text.rs                la firma de un paquete y sus textos
│   ├── gui/care.rs care_text.rs                 las preguntas antes de perder cambios
│   ├── gui/addobject.rs strokefont.rs           un taladro, una línea o un texto a mano
│   ├── gui/handpanel.rs handtool.rs             husillo y cambiador a mano
│   └── fixing.rs tool_text.rs                   agujeros de fijación y textos
├── tests/                                       las pruebas que miran los archivos del repositorio
├── testdata/                                    una placa pequeña: archivos de taladrado y contorno, y los archivos de muestra de máquina y herramientas
├── docs/                                        las fuentes de las dos imágenes
├── tools/                                       comprobación de CI, comprobación del README y herramientas de las imágenes
├── images/                                      banner, las dos imágenes y las capturas de pantalla
├── locales/                                     las palabras del informe, ocho idiomas
├── voices/                                      avisos hablados
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── build.sh build.bat                           compilan la ventana
├── run.sh run.bat                               arrancan la ventana, con los archivos de prueba si no se dan argumentos
├── eh3d.project.json bump_manifest_version.py   manifiesto y utilidad de versión
├── Cargo.toml Cargo.lock                        el paquete de Rust y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* Ningún trabajo se ha manejado desde esta ventana en una máquina real: solo ha corrido en el simulador de los motores de EH3D-DRILLPRO y EH3D-ROUTEPRO.
* La ventana de Conexión escribe en el archivo de la máquina solo las claves del enlace; la de ajustes escribe las claves que ofrece (la mesa, el modelo, las unidades, los sonidos y la velocidad de la simulación) y la de herramientas los avances, las velocidades y las profundidades; el resto de los archivos de máquina y herramientas no se edita aquí.
* La pausa detiene al acabar un taladro o tramo, no en mitad de él.
* Solo se manejan las máquinas CCD y CCD/2; los perfiles de la CCD Premium y la CCD XL se dibujan, pero su propia unidad de control no está soportada.
* La ventana necesita las carpetas hermanas EH3D-COMMON, EH3D-DRILLPRO y EH3D-ROUTEPRO junto a ella, porque depende de ellas por ruta.

**Siguiente**

* Una pausa en mitad de un taladro o tramo, no solo al acabarlo.
* Empaquetar con los programas clásicos, para que una sola descarga lo tenga todo.
* Una prueba en una máquina real.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): el programa de taladrado; esta ventana usa su motor y su programa clásico
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): el programa de fresado; esta ventana usa su motor y su programa clásico
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): la vista (escena, temas, textos en ocho idiomas) y el lector de ZIP que usa esta ventana
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): un nodo ESP32-S3 que va en la caja de la máquina y saca los pasos por su propio puerto serie
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): el centro de la familia EH3D: puede ejecutar el trabajo en la máquina a través de su nodo

## 📚 Documentación

* [Conexión y ajuste](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/CONNECTION.md): el archivo de la máquina, las conexiones y cada valor (EH3D-DRILLPRO)
* [Notas del protocolo](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/PROTOCOL.md): lo que se sabe de cómo se maneja la unidad de control (EH3D-DRILLPRO)
* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Avisos de terceros](docs/THIRD_PARTY_NOTICES): las bibliotecas con las que se compila el programa, sus licencias y sus avisos de derechos de autor.
* [Lo que la ventana necesita del servidor EH3D](docs/SERVER_CONTRACT_NEEDS.md): los cambios de la interfaz de trabajos que los programas ya envían y que el servidor debe aceptar.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecuta `cargo fmt --all --check`, `cargo clippy --all-targets --features gui -- -D warnings`, `cargo test --all-targets --features gui` y `python -I tools/ci_validate.py`: todo debe pasar. Consulta [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio en el texto se hace en los ocho archivos, y las dos imágenes se dibujan a partir de `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* No describas como funcionando en una máquina lo que solo se ha probado en el simulador.
* Informa de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
