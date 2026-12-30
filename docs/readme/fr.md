<h1 align="center">Folio</h1>

<p align="center">Découvrez ce que contient un jeu Unreal Engine ou Unity : ses textures, modèles, matériaux et données. Puis récupérez ce qu’il vous faut.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/licence-MIT-d9c08a?labelColor=161920" alt="Licence : MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-d9c08a?labelColor=161920" alt="Windows 10 et 11">
  <img src="https://img.shields.io/badge/Linux-x86__64-d9c08a?labelColor=161920" alt="Linux">
  <img src="https://img.shields.io/badge/Unreal%20Engine-4%20%7C%205-d9c08a?labelColor=161920" alt="Unreal Engine 4 et 5">
  <img src="https://img.shields.io/badge/Unity-2019%2B-d9c08a?labelColor=161920" alt="Unity 2019 ou plus récent">
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="zh-CN.md">简体中文</a> ·
  <a href="ko.md">한국어</a> ·
  <a href="ja.md">日本語</a> ·
  <a href="de.md">Deutsch</a> ·
  Français ·
  <a href="es.md">Español</a> ·
  <a href="uk.md">Українська</a>
</p>

![Un vase émaillé à faire tourner dans Folio, à côté du dossier où il se trouve](../images/fr/model.webp)

- Parcourez tous les fichiers d’un jeu par dossier, avec des vignettes, même s’il y en a des centaines de milliers.
- Trouvez n’importe quel fichier au fil de la frappe.
- Faites tourner un modèle avec ses textures, jouez ses animations, et lisez matériaux, tables de données et propriétés.
- Extrayez un fichier, un dossier ou tout le jeu : en images, `.glb` et `.json`, ou en fichiers d’origine.
- Voyez quels fichiers un correctif a remplacés, et ce qu’ils étaient avant.

Folio ne fait que lire. Il ne modifie jamais un jeu et n’utilise jamais le réseau.

## Premiers pas

1. Téléchargez Folio depuis la [dernière version](https://github.com/tonewright/folio/releases/latest) et décompressez-le : `Folio-*-windows.zip` pour Windows, `Folio-*-linux.tar.gz` pour Linux.
2. Quittez votre jeu. Folio ne lit pas un jeu en cours d’exécution.
3. Lancez `Folio.exe`, ou `folio` sous Linux, et choisissez votre jeu. S’il n’y est pas, [ajoutez-le](#ajouter-un-jeu).
4. Choisissez un dossier à gauche, puis un fichier.

> [!NOTE]
> Windows peut vous avertir avant le premier lancement, car Folio n’est pas signé. La page de la version explique quoi faire (en anglais).

Au démarrage, Folio ouvre votre dernier jeu. Choisissez-en un autre en haut à droite.

Sous Windows, Folio a besoin de [WebView2](https://developer.microsoft.com/microsoft-edge/webview2), déjà présent dans Windows 11. Sous Linux,
il a besoin de [WebKitGTK 4.1](https://webkitgtk.org) : le paquet `libwebkit2gtk-4.1-0` sous Debian 12, Ubuntu 22.04 et ultérieurs,
`webkit2gtk4.1` sous Fedora ou `webkit2gtk-4.1` sous Arch.

## Explorer

![Les fichiers d’un dossier avec leurs vignettes](../images/fr/browse.webp)

**Dossiers** montre les fichiers tels que le jeu les charge. **Archives** montre le contenu de chaque archive, y compris les
fichiers qu’un correctif a remplacés. Choisissez-y **Fermer les archives** avant de jouer.

| Fichier | Ce que vous voyez |
| :--- | :--- |
| Texture | L’image, jusqu’à 4096 pixels de large, entière ou un canal à la fois |
| Modèle | Sa forme à faire tourner : avec ses textures, unie, en fil de fer ou selon ses normales |
| Animation | Elle se joue sur un modèle qui lui convient. Pour celles d’un modèle, choisissez **Chercher des animations** au-dessous. |
| Matériau | Ses textures, couleurs, nombres et options, et son parent |
| Table de données | Ses lignes, que vous pouvez filtrer |
| Toute autre ressource | Ses propriétés, où vous pouvez chercher, et les fichiers qu’elle utilise |
| Texte ou image | Le fichier entier : le texte jusqu’à 32 Mo, et les images comme `.png` |
| N’importe quel fichier | Ses octets |

Un nom en doré ouvre le fichier qu’il désigne.

<table>
  <tr>
    <td width="50%"><img src="../images/fr/material.webp" alt="Un matériau avec ses textures, ses couleurs et ses nombres"></td>
    <td width="50%"><img src="../images/fr/table.webp" alt="Une table de données dont les lignes mènent à des textures"></td>
  </tr>
</table>

| Pour faire ceci | Utilisez |
| :--- | :--- |
| Trouver un fichier n’importe où | Tapez, puis **Enter** ouvre le premier résultat |
| Chercher à la fois fichiers, jeux et écrans | **Ctrl+K** |
| Chercher dans le fichier ouvert | **Ctrl+F** |
| Ouvrir le fichier suivant ou précédent | **↓** et **↑** |
| Revenir en arrière et repartir en avant | **Alt+←** et **Alt+→** |
| Tourner un modèle, le déplacer ou s’en approcher | Glissez, glissez avec **Shift**, ou faites défiler |
| Sélectionner plusieurs fichiers | Cliquez avec **Ctrl** ou **Shift**, ou **Ctrl+A** |
| Élargir ou rétrécir un volet | Faites glisser la ligne à côté. Double-cliquez dessus pour rétablir la largeur d’origine. |
| Quitter une recherche, une sélection ou un fichier | **Escape** |

## Extraire des fichiers

![La file d’attente, avec des fichiers et un dossier, et l’endroit où les enregistrer](../images/fr/queue.webp)

1. Faites un clic droit sur un fichier, un dossier ou une archive. Vous pouvez d’abord sélectionner plusieurs fichiers.
2. Choisissez **Extraire**, ou **Ajouter à la file** pour en réunir d’autres. La file est le troisième bouton du bord gauche.
3. Choisissez où enregistrer et le format, puis **Extraire**. Vous pouvez continuer à parcourir pendant ce temps.

| Format | Ce que vous obtenez |
| :--- | :--- |
| **Prêt à l’emploi** | Les textures en `.png` ou `.dds`, les modèles en `.glb` avec leurs os et leurs textures de couleur, et tout le reste en `.json` |
| **Fichiers d’origine** | Les fichiers du jeu, inchangés |

Les fichiers gardent leurs dossiers du jeu et remplacent ceux du même nom dans le dossier choisi. Les sons, les animations et
les formes du visage ne sont pas convertis. Si un fichier ne peut pas être converti, vous recevez l’original et Folio vous dit
pourquoi.

## Plugins

![Le panneau d’un plugin à côté d’une texture, avec ses hachages](../images/fr/plugin.webp)

Un plugin ajoute un panneau à côté du fichier ouvert. [Hachages](../../plugins/hashes), le premier, montre les
hachages par lesquels les mods désignent une texture ou un modèle. Vous pouvez le télécharger avec la [dernière version](https://github.com/tonewright/folio/releases/latest).

1. Déposez un fichier `.folioplugin` sur la fenêtre de Folio, ou choisissez **Ajouter un plugin** dans **Paramètres**.
2. Regardez ce que le plugin peut lire, puis choisissez **Ajouter un plugin**.
3. Ouvrez un fichier, choisissez **Plugins** en haut à droite, puis le plugin. Un seul panneau est visible à la fois.

Un plugin ne lit que ce que vous avez accepté. Il ne peut ni aller sur Internet, ni modifier des fichiers, ni voir vos clés. Folio
ne vérifie pas qui l’a créé.

Vous pouvez [écrire le vôtre](../PLUGINS.md) en quelques lignes de JavaScript (en anglais).

## Ajouter un jeu

Folio cherche Wuthering Waves, Neverness to Everness, Silver Palace et Zenless Zone Zero là où Steam, Epic Games et le
lanceur de Kuro disent qu’ils sont, et dans un dossier `Games` à la racine de chaque disque. Pour tout autre jeu, choisissez **Ajouter un jeu** :

| Réglage | Ce qu’il faut indiquer |
| :--- | :--- |
| **Dossiers d’archives** | Le dossier des fichiers `.pak` ou `.utoc` du jeu, souvent `Content\Paks`. Pour un jeu Unity, le dossier dont le nom se termine par `_Data`. Ses sous-dossiers sont lus aussi. |
| **Préréglage du moteur** | Gardez le premier pour un jeu Unreal Engine, sauf si le vôtre est Wuthering Waves ou si ses fichiers ne s’ouvrent pas. Pour un jeu Unity, choisissez **Unity 2019 ou plus récent**. |
| **Fichier de clés AES** | Les clés du jeu, si ses fichiers sont chiffrés. |
| **Mappage des propriétés** | Un fichier `.usmap` pour cette version du jeu. La plupart des jeux Unreal Engine 5 en ont besoin. |
| **Fichier de clés** | Unity seulement : un fichier `.txt` avec les tables en hexadécimal d’un jeu qui brouille ses archives, comme Zenless Zone Zero. |
| **Structure des types** | Unity seulement : un fichier `.txt` avec les champs de chaque type, pour les rares jeux qui ne les contiennent pas. |
| **Processus du jeu** | Le nom du fichier `.exe` du jeu, pour que Folio sache quand il est lancé. |

Pour Wuthering Waves, ajoutez deux dossiers, `Client\Content` et `Client\Saved\Resources`, dans cet ordre. Le second contient
les mises à jour du jeu.

### Clés

Folio ne contient aucune clé et n’en télécharge aucune. Donnez-lui un fichier à vous :

- `.json`, sous la forme que lit FModel.
- `.txt` ou `.keys`, avec une clé de 64 chiffres hexadécimaux par ligne.

Folio retient où se trouve le fichier, jamais ce qu’il contient.

## Quelque chose ne va pas

| Vous voyez | Que faire |
| :--- | :--- |
| **Verrouillée** à côté d’une archive | Il lui faut une clé. Après une mise à jour du jeu, prenez un nouveau fichier de clés et rouvrez le jeu. |
| Folio vous demande de quitter le jeu | Il ne lit rien tant que le jeu est lancé. Si vous venez de le quitter, attendez un instant. |
| Les modèles ou les propriétés ne s’ouvrent pas | Ajoutez le **Mappage des propriétés** de cette version du jeu, ou essayez un autre **Préréglage du moteur**. |
| Un modèle n’est pas installé | Le jeu n’a pas encore téléchargé cette partie. |
| Un modèle paraît pâle ou uni | Folio montre les textures de couleur d’un modèle, pas les effets que le jeu ajoute. |
| Le jeu est récent ou très modifié | Il utilise peut-être ses propres formats, que Folio ne sait pas lire. [Dites-le-nous](https://github.com/tonewright/folio/issues/new/choose). |
| Autre chose ne marche pas | Choisissez **Détails**, puis **Copier les détails**, et [signalez-le](https://github.com/tonewright/folio/issues/new/choose). |

## Langues

Folio parle anglais, chinois, coréen, japonais, allemand, français, espagnol et ukrainien. Choisissez votre langue dans
**Paramètres**. Aucune personne de langue maternelle n’a encore relu les traductions, alors les
[corrections](../../CONTRIBUTING.md#translate) sont bienvenues.

## Participer

[CONTRIBUTING](../../CONTRIBUTING.md) dit comment compiler et modifier Folio, [ARCHITECTURE](../ARCHITECTURE.md) comment il
est construit, et le [CHANGELOG](../../CHANGELOG.md) ce qui est nouveau. Chacun suit le
[code de conduite](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md). Ces pages sont en anglais.

## Licence

Le code propre à Folio est sous [licence MIT](../../LICENSE). Un Folio compilé contient des bibliothèques sous
GPL-3.0-or-later : le transmettre suit donc la GPL. Les détails sont dans les [NOTICES](../../NOTICES.md).

Unreal Engine est une marque d’Epic Games, et Unity une marque d’Unity Technologies. Folio n’est lié ni à ces sociétés ni aux
studios dont il lit les jeux. Utilisez-le seulement avec des fichiers que vous avez le droit d’ouvrir.
