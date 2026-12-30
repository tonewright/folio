<h1 align="center">Folio</h1>

<p align="center">Sieh nach, was in einem Spiel mit Unreal Engine oder Unity steckt: Texturen, Modelle, Materialien und Daten. Und hol heraus, was du brauchst.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/licence-MIT-d9c08a?labelColor=161920" alt="Lizenz: MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-d9c08a?labelColor=161920" alt="Windows 10 und 11">
  <img src="https://img.shields.io/badge/Linux-x86__64-d9c08a?labelColor=161920" alt="Linux">
  <img src="https://img.shields.io/badge/Unreal%20Engine-4%20%7C%205-d9c08a?labelColor=161920" alt="Unreal Engine 4 und 5">
  <img src="https://img.shields.io/badge/Unity-2019%2B-d9c08a?labelColor=161920" alt="Unity 2019 oder neuer">
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="zh-CN.md">简体中文</a> ·
  <a href="ko.md">한국어</a> ·
  <a href="ja.md">日本語</a> ·
  Deutsch ·
  <a href="fr.md">Français</a> ·
  <a href="es.md">Español</a> ·
  <a href="uk.md">Українська</a>
</p>

![Ein glasiertes Gefäß zum Drehen in Folio, neben dem Ordner, in dem es liegt](../images/de/model.webp)

- Durchsuche alle Dateien eines Spiels nach Ordnern, mit Vorschaubildern, auch wenn es Hunderttausende sind.
- Finde jede Datei schon beim Tippen.
- Drehe Modelle mit ihren Texturen, spiel ihre Animationen ab und lies Materialien, Datentabellen und Eigenschaften.
- Extrahiere eine Datei, einen Ordner oder das ganze Spiel: als Bilder, `.glb` und `.json` oder als Originaldateien.
- Sieh, welche Dateien ein Patch ersetzt hat und wie sie vorher waren.

Folio liest nur. Es verändert nie ein Spiel und nutzt nie das Netzwerk.

## Erste Schritte

1. Lade Folio von der [neuesten Version](https://github.com/tonewright/folio/releases/latest) herunter und entpacke es: `Folio-*-windows.zip` für Windows, `Folio-*-linux.tar.gz` für Linux.
2. Beende dein Spiel. Folio liest kein Spiel, das gerade läuft.
3. Starte `Folio.exe`, unter Linux `folio`, und wähle dein Spiel. Fehlt es, [füge es hinzu](#ein-spiel-hinzufügen).
4. Wähle links einen Ordner, dann eine Datei.

> [!NOTE]
> Vor dem ersten Start kann Windows dich warnen, da Folio nicht signiert ist. Was dann zu tun ist, steht auf der Seite der Version (Englisch).

Folio öffnet beim Start dein letztes Spiel. Ein anderes wählst du oben rechts.

Unter Windows braucht Folio [WebView2](https://developer.microsoft.com/microsoft-edge/webview2), das Windows 11 schon mitbringt. Unter Linux
braucht es [WebKitGTK 4.1](https://webkitgtk.org): das Paket `libwebkit2gtk-4.1-0` ab Debian 12 und Ubuntu 22.04, `webkit2gtk4.1` unter Fedora
oder `webkit2gtk-4.1` unter Arch.

## Umsehen

![Die Dateien eines Ordners mit ihren Vorschaubildern](../images/de/browse.webp)

**Ordner** zeigt die Dateien so, wie das Spiel sie lädt. **Archive** zeigt, was in jedem Archiv liegt, auch die Dateien, die
ein Patch ersetzt hat. Wähle dort **Archive schließen**, bevor du spielst.

| Datei | Was du siehst |
| :--- | :--- |
| Textur | Das Bild, bis 4096 Pixel breit, ganz oder ein Kanal für sich |
| Modell | Seine Form zum Drehen: mit Texturen, einfarbig, als Drahtgitter oder nach Normalen |
| Animation | Sie läuft auf einem Modell, zu dem sie passt. Für die eines Modells wähle darunter **Animationen suchen**. |
| Material | Seine Texturen, Farben, Zahlen und Schalter und sein übergeordnetes Material |
| Datentabelle | Ihre Zeilen, die du filtern kannst |
| Jedes andere Asset | Seine Eigenschaften, die du durchsuchen kannst, und die Dateien, die es nutzt |
| Text oder Bild | Die ganze Datei: Text bis 32 MB und Bilder wie `.png` |
| Jede Datei | Ihre Bytes |

Ein Name in Gold öffnet die Datei, für die er steht.

<table>
  <tr>
    <td width="50%"><img src="../images/de/material.webp" alt="Ein Material mit seinen Texturen, Farben und Zahlen"></td>
    <td width="50%"><img src="../images/de/table.webp" alt="Eine Datentabelle, deren Zeilen zu Texturen führen"></td>
  </tr>
</table>

| Das möchtest du | So geht es |
| :--- | :--- |
| Irgendwo eine Datei finden | Tippe los, **Enter** öffnet den ersten Treffer |
| Dateien, Spiele und Ansichten zugleich durchsuchen | **Ctrl+K** |
| In der offenen Datei suchen | **Ctrl+F** |
| Die nächste oder vorige Datei öffnen | **↓** und **↑** |
| Zurück und vorwärts gehen | **Alt+←** und **Alt+→** |
| Ein Modell drehen, verschieben oder näher holen | Ziehen, mit **Shift** ziehen oder scrollen |
| Mehrere Dateien auswählen | Klicken mit **Ctrl** oder **Shift**, oder **Ctrl+A** |
| Einen Bereich breiter oder schmaler machen | Die Linie daneben ziehen. Ein Doppelklick darauf setzt die Breite zurück. |
| Suche, Auswahl oder Datei verlassen | **Escape** |

## Dateien extrahieren

![Die Warteschlange mit Dateien und einem Ordner, und wohin sie gespeichert werden](../images/de/queue.webp)

1. Klicke mit der rechten Maustaste auf eine Datei, einen Ordner oder ein Archiv. Du kannst vorher mehrere Dateien auswählen.
2. Wähle **Extrahieren** oder erst **Zur Warteschlange**, um mehr zu sammeln. Die Warteschlange ist der dritte Knopf am linken Rand.
3. Wähle Speicherort und Format, dann **Extrahieren**. Währenddessen kannst du weiterstöbern.

| Format | Was du bekommst |
| :--- | :--- |
| **Fertig nutzbar** | Texturen als `.png` oder `.dds`, Modelle als `.glb` mit Knochen und Farbtexturen, alles andere als `.json` |
| **Originaldateien** | Die Dateien des Spiels, unverändert |

Dateien behalten ihre Ordner aus dem Spiel und ersetzen im gewählten Ordner Dateien mit demselben Namen. Töne, Animationen und
Gesichtsformen werden nicht umgewandelt. Lässt sich eine Datei nicht umwandeln, bekommst du das Original, und Folio nennt den
Grund.

## Plugins

![Der Bereich eines Plugins neben einer Textur, mit ihren Hashes](../images/de/plugin.webp)

Ein Plugin fügt neben der geöffneten Datei einen Bereich hinzu. [Hashes](../../plugins/hashes), das erste, zeigt die Hashes,
mit denen Mods eine Textur oder ein Modell benennen. Du kannst es bei der [neuesten Version](https://github.com/tonewright/folio/releases/latest) herunterladen.

1. Zieh eine `.folioplugin`-Datei auf das Fenster von Folio, oder wähle **Plugin hinzufügen** in **Einstellungen**.
2. Sieh nach, was das Plugin lesen kann, und wähle dann **Plugin hinzufügen**.
3. Öffne eine Datei, wähle oben rechts **Plugins** und dann das Plugin. Es ist immer nur ein Bereich zu sehen.

Ein Plugin liest nur, was du erlaubt hast. Es kann nicht ins Internet, keine Dateien ändern und deine Schlüssel nicht sehen.
Folio prüft nicht, von wem es stammt.

Mit ein paar Zeilen JavaScript kannst du [ein eigenes schreiben](../PLUGINS.md) (auf Englisch).

## Ein Spiel hinzufügen

Folio sucht Wuthering Waves, Neverness to Everness, Silver Palace und Zenless Zone Zero dort, wo sie laut Steam,
Epic Games und Kuros Launcher liegen, und in einem Ordner `Games` direkt auf jedem Laufwerk. Für jedes andere Spiel wähle **Spiel hinzufügen**:

| Einstellung | Was du einträgst |
| :--- | :--- |
| **Archivordner** | Den Ordner mit den `.pak`- oder `.utoc`-Dateien des Spiels, oft `Content\Paks`. Bei einem Unity-Spiel den Ordner, dessen Name auf `_Data` endet. Unterordner werden mitgelesen. |
| **Engine-Voreinstellung** | Lass bei einem Unreal-Engine-Spiel die erste stehen, außer deines ist Wuthering Waves oder seine Dateien öffnen sich nicht. Wähle bei einem Unity-Spiel **Unity 2019 oder neuer**. |
| **AES-Schlüsseldatei** | Die Schlüssel des Spiels, falls seine Dateien verschlüsselt sind. |
| **Eigenschaftszuordnungen** | Eine `.usmap`-Datei für diese Version des Spiels. Die meisten Spiele mit Unreal Engine 5 brauchen eine. |
| **Schlüsseldatei** | Nur Unity: eine `.txt`-Datei mit den Tabellen in Hex-Ziffern, falls das Spiel seine Archive verwürfelt, wie Zenless Zone Zero. |
| **Typbeschreibungen** | Nur Unity: eine `.txt`-Datei mit den Feldern jedes Typs, für die wenigen Spiele, denen sie fehlen. |
| **Spielprozess** | Der Name der `.exe` des Spiels, damit Folio merkt, wann es läuft. |

Für Wuthering Waves füge zwei Ordner hinzu, `Client\Content` und `Client\Saved\Resources`, in dieser Reihenfolge. Im zweiten
liegen die Updates des Spiels.

### Schlüssel

Folio enthält keine Schlüssel und lädt keine herunter. Gib ihm eine eigene Datei:

- `.json` in der Form, die FModel liest.
- `.txt` oder `.keys` mit einem Schlüssel aus 64 Hexadezimalziffern je Zeile.

Folio merkt sich, wo die Datei liegt, aber nie, was darin steht.

## Etwas stimmt nicht

| Du siehst | Das hilft |
| :--- | :--- |
| **Gesperrt** neben einem Archiv | Es braucht einen Schlüssel. Hol dir nach einem Spiel-Update eine neue Schlüsseldatei und öffne das Spiel erneut. |
| Folio bittet dich, das Spiel zu beenden | Es liest nichts, solange das Spiel läuft. Hast du es gerade erst beendet, warte einen Moment. |
| Modelle oder Eigenschaften öffnen sich nicht | Gib die **Eigenschaftszuordnungen** für diese Version des Spiels an oder versuche eine andere **Engine-Voreinstellung**. |
| Ein Modell ist nicht installiert | Das Spiel hat diesen Teil noch nicht heruntergeladen. |
| Ein Modell wirkt blass oder schlicht | Folio zeigt die Farbtexturen eines Modells, nicht die Effekte, die das Spiel hinzufügt. |
| Das Spiel ist neu oder stark verändert | Vielleicht nutzt es eigene Formate, die Folio nicht lesen kann. [Sag uns Bescheid](https://github.com/tonewright/folio/issues/new/choose). |
| Etwas anderes geht schief | Wähle **Details**, dann **Details kopieren**, und [melde es](https://github.com/tonewright/folio/issues/new/choose). |

## Sprachen

Folio spricht Englisch, Chinesisch, Koreanisch, Japanisch, Deutsch, Französisch, Spanisch und Ukrainisch. Wähle deine Sprache
in den **Einstellungen**. Noch hat niemand mit dieser Muttersprache die Übersetzungen geprüft,
[Korrekturen](../../CONTRIBUTING.md#translate) sind also willkommen.

## Mitmachen

[CONTRIBUTING](../../CONTRIBUTING.md) sagt, wie du Folio baust und änderst, [ARCHITECTURE](../ARCHITECTURE.md), wie es
aufgebaut ist, und das [CHANGELOG](../../CHANGELOG.md), was neu ist. Für alle gilt der
[Verhaltenskodex](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md). Diese Seiten sind auf Englisch.

## Lizenz

Folios eigener Code steht unter der [MIT-Lizenz](../../LICENSE). Ein gebautes Folio enthält Bibliotheken unter
GPL-3.0-or-later, deshalb gilt für ihre Weitergabe die GPL. Einzelheiten stehen in den [NOTICES](../../NOTICES.md).

Unreal Engine ist eine Marke von Epic Games, Unity eine von Unity Technologies. Folio gehört weder zu diesen Firmen noch zu
den Studios, deren Spiele es liest. Nutze es nur mit Dateien, die du öffnen darfst.
