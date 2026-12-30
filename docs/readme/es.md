<h1 align="center">Folio</h1>

<p align="center">Mira qué hay dentro de un juego de Unreal Engine o Unity: sus texturas, modelos, materiales y datos. Y saca lo que necesites.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/licence-MIT-d9c08a?labelColor=161920" alt="Licencia: MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-d9c08a?labelColor=161920" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/Linux-x86__64-d9c08a?labelColor=161920" alt="Linux">
  <img src="https://img.shields.io/badge/Unreal%20Engine-4%20%7C%205-d9c08a?labelColor=161920" alt="Unreal Engine 4 y 5">
  <img src="https://img.shields.io/badge/Unity-2019%2B-d9c08a?labelColor=161920" alt="Unity 2019 o posterior">
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="zh-CN.md">简体中文</a> ·
  <a href="ko.md">한국어</a> ·
  <a href="ja.md">日本語</a> ·
  <a href="de.md">Deutsch</a> ·
  <a href="fr.md">Français</a> ·
  Español ·
  <a href="uk.md">Українська</a>
</p>

![Una vasija esmaltada que se puede girar en Folio, junto a la carpeta donde está](../images/es/model.webp)

- Recorre todos los archivos de un juego por carpetas, con miniaturas, aunque sean cientos de miles.
- Encuentra cualquier archivo mientras escribes.
- Gira un modelo con sus texturas, reproduce sus animaciones y lee materiales, tablas de datos y propiedades.
- Extrae un archivo, una carpeta o el juego entero: como imágenes, `.glb` y `.json`, o como archivos originales.
- Mira qué archivos sustituyó un parche y cómo eran antes.

Folio solo lee. Nunca cambia un juego y nunca usa la red.

## Primeros pasos

1. Descarga Folio de la [última versión](https://github.com/tonewright/folio/releases/latest) y descomprímelo: `Folio-*-windows.zip` para Windows, `Folio-*-linux.tar.gz` para Linux.
2. Cierra tu juego. Folio no lee un juego que se está ejecutando.
3. Abre `Folio.exe`, o `folio` en Linux, y elige tu juego. Si no está, [añádelo](#añadir-un-juego).
4. Elige una carpeta a la izquierda y luego un archivo.

> [!NOTE]
> Windows puede avisarte antes del primer inicio, porque Folio no está firmado. La página de la versión explica qué hacer (en inglés).

Al iniciarse, Folio abre tu último juego. Elige otro arriba a la derecha.

En Windows, Folio necesita [WebView2](https://developer.microsoft.com/microsoft-edge/webview2), que Windows 11 ya incluye. En Linux
necesita [WebKitGTK 4.1](https://webkitgtk.org): el paquete `libwebkit2gtk-4.1-0` en Debian 12, Ubuntu 22.04 y posteriores, `webkit2gtk4.1` en Fedora
o `webkit2gtk-4.1` en Arch.

## Explorar

![Los archivos de una carpeta con sus miniaturas](../images/es/browse.webp)

**Carpetas** muestra los archivos tal como los carga el juego. **Archivos de juego** muestra lo que contiene cada uno
de los grandes archivos en los que el juego guarda los demás, también lo que un parche ha sustituido. Elige ahí
**Cerrar archivos de juego** antes de jugar.

| Archivo | Qué ves |
| :--- | :--- |
| Textura | La imagen, de hasta 4096 píxeles de ancho, entera o canal por canal |
| Modelo | Su forma para girarla: con sus texturas, lisa, en malla de alambre o por sus normales |
| Animación | Se reproduce en un modelo al que le va. Para ver las de un modelo, elige **Buscar animaciones** debajo de él. |
| Material | Sus texturas, colores, números y opciones, y su material padre |
| Tabla de datos | Sus filas, que puedes filtrar |
| Cualquier otro recurso | Sus propiedades, en las que puedes buscar, y los archivos que usa |
| Texto o imagen | El archivo completo: texto de hasta 32 MB, e imágenes como `.png` |
| Cualquier archivo | Sus bytes |

Un nombre en dorado abre el archivo al que se refiere.

<table>
  <tr>
    <td width="50%"><img src="../images/es/material.webp" alt="Un material con sus texturas, colores y números"></td>
    <td width="50%"><img src="../images/es/table.webp" alt="Una tabla de datos cuyas filas llevan a texturas"></td>
  </tr>
</table>

| Para hacer esto | Usa |
| :--- | :--- |
| Encontrar un archivo en cualquier parte | Escribe, y **Enter** abre el primer resultado |
| Buscar a la vez archivos, juegos y pantallas | **Ctrl+K** |
| Buscar en el archivo abierto | **Ctrl+F** |
| Abrir el archivo siguiente o el anterior | **↓** y **↑** |
| Ir atrás y adelante | **Alt+←** y **Alt+→** |
| Girar un modelo, moverlo o acercarte | Arrastra, arrastra con **Shift** o usa la rueda |
| Seleccionar varios archivos | Haz clic con **Ctrl** o **Shift**, o pulsa **Ctrl+A** |
| Ensanchar o estrechar un panel | Arrastra la línea que tiene al lado. Haz doble clic en ella para restablecer el ancho. |
| Salir de una búsqueda, una selección o un archivo | **Escape** |

## Extraer archivos

![La cola, con archivos y una carpeta a la espera, y dónde guardarlos](../images/es/queue.webp)

1. Haz clic derecho en un archivo, una carpeta o un archivo de juego. Antes puedes seleccionar varios archivos.
2. Elige **Extraer**, o **Añadir a la cola** para reunir más. La cola es el tercer botón del borde izquierdo.
3. Elige dónde guardar y el formato, y después **Extraer**. Mientras tanto puedes seguir explorando.

| Formato | Qué obtienes |
| :--- | :--- |
| **Listo para usar** | Texturas en `.png` o `.dds`, modelos en `.glb` con sus huesos y texturas de color, y todo lo demás en `.json` |
| **Archivos originales** | Los archivos del juego, sin cambios |

Los archivos conservan las carpetas que tienen en el juego y sustituyen a los del mismo nombre en la carpeta elegida. Los
sonidos, las animaciones y las formas de la cara no se convierten. Si un archivo no se puede convertir, recibes el original y
Folio te dice por qué.

## Plugins

![El panel de un plugin junto a una textura, con sus hashes](../images/es/plugin.webp)

Un plugin añade un panel junto al archivo abierto. [Hashes](../../plugins/hashes), el primero, muestra los hashes
con los que los mods identifican una textura o un modelo. Puedes descargarlo con la [última versión](https://github.com/tonewright/folio/releases/latest).

1. Suelta un archivo `.folioplugin` en la ventana de Folio, o elige **Añadir plugin** en **Ajustes**.
2. Mira qué puede leer el plugin y elige **Añadir plugin**.
3. Abre un archivo, elige **Plugins** arriba a la derecha y luego el plugin. Solo se ve un panel a la vez.

Un plugin solo lee lo que has permitido. No puede conectarse a Internet, cambiar archivos ni ver tus claves. Folio no comprueba
quién lo hizo.

Puedes [escribir el tuyo](../PLUGINS.md) con unas pocas líneas de JavaScript (en inglés).

## Añadir un juego

Folio busca Wuthering Waves, Neverness to Everness, Silver Palace y Zenless Zone Zero donde Steam, Epic Games y el
lanzador de Kuro dicen que están, y en una carpeta `Games` en la raíz de cada unidad. Para cualquier otro juego, elige **Añadir juego**:

| Ajuste | Qué poner |
| :--- | :--- |
| **Carpetas de archivos de juego** | La carpeta con los archivos `.pak` o `.utoc` del juego, a menudo `Content\Paks`. En un juego de Unity, la carpeta cuyo nombre termina en `_Data`. También se leen sus subcarpetas. |
| **Preajuste del motor** | En un juego de Unreal Engine deja el primero, salvo que sea Wuthering Waves o sus archivos no se abran. En uno de Unity, elige **Unity 2019 o posterior**. |
| **Archivo de claves AES** | Las claves del juego, si sus archivos están cifrados. |
| **Mapeo de propiedades** | Un archivo `.usmap` para esta versión del juego. Casi todos los juegos de Unreal Engine 5 lo necesitan. |
| **Archivo de claves** | Solo Unity: un archivo `.txt` con las tablas en hexadecimal de un juego que codifica sus archivos, como Zenless Zone Zero. |
| **Estructura de los tipos** | Solo Unity: un archivo `.txt` con los campos de cada tipo, para los pocos juegos que no los incluyen. |
| **Proceso del juego** | El nombre del `.exe` del juego, para que Folio sepa cuándo se ejecuta. |

Para Wuthering Waves añade dos carpetas, `Client\Content` y `Client\Saved\Resources`, en ese orden. La segunda contiene las
actualizaciones del juego.

### Claves

Folio no trae claves ni las descarga. Dale un archivo tuyo:

- `.json`, en la forma que lee FModel.
- `.txt` o `.keys`, con una clave de 64 dígitos hexadecimales en cada línea.

Folio recuerda dónde está el archivo, nunca lo que contiene.

## Algo no va bien

| Ves esto | Qué hacer |
| :--- | :--- |
| **Bloqueado** junto a un archivo de juego | Necesita una clave. Tras una actualización, consigue un archivo de claves nuevo y vuelve a abrir el juego. |
| Folio te pide que cierres el juego | No lee nada mientras el juego se ejecuta. Si acabas de cerrarlo, espera un momento. |
| Los modelos o las propiedades no se abren | Añade el **Mapeo de propiedades** de esta versión del juego, o prueba otro **Preajuste del motor**. |
| Un modelo no está instalado | El juego aún no ha descargado esa parte. |
| Un modelo se ve pálido o liso | Folio muestra las texturas de color de un modelo, no los efectos que añade el juego. |
| El juego es nuevo o está muy modificado | Puede usar formatos propios que Folio no sabe leer. [Cuéntanoslo](https://github.com/tonewright/folio/issues/new/choose). |
| Falla otra cosa | Elige **Detalles** y luego **Copiar detalles**, e [infórmanos](https://github.com/tonewright/folio/issues/new/choose). |

## Idiomas

Folio habla inglés, chino, coreano, japonés, alemán, francés, español y ucraniano. Elige el tuyo en **Ajustes**. Ningún
hablante nativo ha revisado aún las traducciones, así que las [correcciones](../../CONTRIBUTING.md#translate) son bienvenidas.

## Participar

[CONTRIBUTING](../../CONTRIBUTING.md) explica cómo compilar y cambiar Folio, [ARCHITECTURE](../ARCHITECTURE.md) cómo está
hecho, y el [CHANGELOG](../../CHANGELOG.md) qué hay de nuevo. Todos seguimos el
[código de conducta](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md). Estas páginas están en inglés.

## Licencia

El código propio de Folio está bajo la [licencia MIT](../../LICENSE). Un Folio compilado contiene bibliotecas bajo
GPL-3.0-or-later, así que distribuirlo se rige por la GPL. Los detalles están en [NOTICES](../../NOTICES.md).

Unreal Engine es una marca de Epic Games, y Unity lo es de Unity Technologies. Folio no tiene relación con ellas ni con los
estudios cuyos juegos lee. Úsalo solo con archivos que tengas derecho a abrir.
