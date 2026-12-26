<img src="docs/logo.svg" alt="Relief" width="96">

# Relief

*[English](README.md) · Français*

Un **compresseur qui montre ce qu'il fait**, en plugin CLAP et VST3 pour Linux. L'onde qui entre,
celle qui sort et le gain retiré défilent ensemble ; le seuil et son coude sont dessinés dans l'onde
et s'y règlent à la souris. Toute l'image est redessinée à l'instant où l'on tourne un réglage. On
compresse à l'œil, puis on vérifie à l'oreille.

![L'interface de Relief](docs/relief.fr.png)

Le mode d'emploi est dans le manuel : [français](docs/MANUEL.fr.md), [anglais](docs/MANUAL.md).

## État du projet

Relief est tout neuf : c'est sa première version.

Ce qui a été vérifié jusqu'ici :

- Par les tests automatiques : la courbe et son coude, les temps d'attaque, de maintien et de
  relâchement, les trois styles à leurs réglages les plus durs, l'anticipation, le filtre de
  détection, la remontée des creux, le mélange, l'écoute du retiré, le bypass, l'indépendance à la
  taille de tampon, les échantillons invalides.
- Par les mêmes tests, contre le son réellement traité, échantillon par échantillon : que l'onde
  affichée montre bien ce que fait le compresseur, et que les chiffres des pics, des creux et de la
  réduction sont justes.
- L'interface, sur des captures du binaire autonome, en français et en anglais.

**Essayé à l'oreille dans un seul hôte :** le plugin CLAP dans Bitwig Studio sous Linux, sur des
pistes de voix, de piano et de guitare, où il a donné le résultat voulu. Les buts ont été refaits
depuis, sur la grille des pics et des creux, et n'ont été vérifiés que par la mesure. Le plugin
VST3 et les autres hôtes n'ont pas été essayés. Le plugin CLAP passe clap-validator, hormis les
tests écartés sous [Validation](#validation).

### Ce que Relief ne fera pas

- **Régler le niveau de sortie à votre place.** Il n'y a pas de gain automatique, et le bypass
  n'égalise pas les niveaux. Les chiffres avant › après sont là pour régler le gain à la main.
- **Multibande, milieu/côté ou entrée de détection externe.** Les deux canaux reçoivent toujours le
  même gain.
- **Limiter en crête vraie.** L'anticipation est un simple retard et les crêtes sont celles des
  échantillons.

## Fonctions

**Toute l'onde affichée suit les réglages en temps réel.** Le plugin garde les dernières secondes
du son qui entre et recalcule ce que le compresseur en fait avec les réglages du moment : tourner le
seuil, l'attaque, le relâchement, le taux, le coude ou le gain redessine aussitôt toute l'onde de
sortie et la courbe de réduction, pas seulement le son à venir. Avec **Figer**, l'onde reste en
place et on règle sur un passage fixe.

- **L'onde d'entrée en gris, l'onde de sortie en bleu par-dessus.** Le gris qui dépasse du bleu est
  ce que le compresseur a retiré : les pics rabotés se voient un par un.
- **La réduction de gain en orange**, en haut, sur la même échelle de temps : à quelle vitesse le
  gain descend (attaque) et remonte (relâchement) par rapport aux notes.
- **Le seuil en jaune**, avec la bande du **coude** autour. Glisser de haut en bas dans l'onde pose
  le seuil là où est le pointeur ; la molette le déplace d'un demi-décibel, Ctrl + molette règle le
  taux.
- **La courbe** d'entrée/sortie, avec un point qui suit le son.
- **Pics et creux** sur la durée affichée, avant › après tous les réglages, et de combien chacun
  monte (vert) ou descend (orange). Ils suivent un réglage à l'instant où on le tourne. En dessous,
  la réduction (moyenne, maximale, part du temps où le compresseur travaille).
- **Un avertissement dans l'onde** quand les creux descendent avec les pics : si le seuil est sous
  les creux, donc que tout est baissé, il dit de combien et quel seuil les laisserait tranquilles ;
  si le seuil est bon mais que le gain n'a pas le temps de remonter, il dit de raccourcir le
  relâchement. Avec une attaque lente, qui vise le corps des notes, il ne parle que si le son est
  presque toujours au-dessus du seuil.
- **Seuil, Taux, Coude, Attaque, Relâchement, Gain.** Le taux va de 1:1 à 20:1 avec l'essentiel de
  la course en bas de l'échelle (1,05:1, 1,2:1…) et Maj pour le réglage fin.
- **Creux** : remonte ce qui est sous le seuil, jusqu'à 12 dB, sans toucher aux pics (compression
  vers le haut). Le bruit de fond, très en dessous, n'est pas remonté.
- **Mix** (compression parallèle), **Maintien**, **Plage** (réduction maximale), **Anticipation**
  (jusqu'à 20 ms, compensée par l'hôte), **Filtre de détection** (tient les graves hors de la
  détection).
- **Trois styles** : **Net** lit les crêtes et fait exactement ce que disent les réglages ;
  **Velours** lit le niveau moyen et rend lentement une partie d'une longue réduction ; **Vintage**
  écoute sa propre sortie, comme les compresseurs anciens.
- **Dix buts sur deux rangées**, selon ce qu'ils visent. Les pics, avec un seuil haut et une
  attaque rapide : Dompter les pics, Régulariser, Épaissir, Éloigner, Limiter. Les creux, avec un
  seuil bas et une attaque lente : Punch, Moins de pièce, Rapprocher, Groove, Coller un bus. Un but
  choisit le style et les réglages, et pose le seuil d'après le son mesuré, selon la part du temps
  que le son passe au-dessus.
- **Relâchement au tempo** : le relâchement dure une note (1/32 à 1/2) au tempo du projet.
- **Bypass**, avec un fondu de 20 ms, et **Écouter le retiré**.
- **Vumètres** d'entrée et de sortie, en crête (tenue 1,5 s) et en moyenne sur 300 ms comme un
  vumètre, et la réduction sur sa propre échelle. Lectures et pas au demi-décibel.
- L'affichage couvre 3, 6 ou 12 secondes, en échelle linéaire ou en décibels.
- **Aucun gain automatique.**
- Interface en français et en anglais, selon la langue du système.

## Compatibilité

Relief est un plugin CLAP et VST3 : en principe, il tourne dans tout hôte qui charge l'un de ces
formats. **Il n'a été essayé que dans Bitwig Studio sous Linux, en CLAP.** Tout le reste découle
des formats que chaque hôte accepte et reste à vérifier. Les retours sont bienvenus.

**Systèmes**

- **Linux x86-64** est le seul système sur lequel il a tourné. Il faut X11 ou XWayland.
- **Windows x86-64** est compilé par l'intégration continue, qui y lance aussi les tests et
  clap-validator. Personne n'a ouvert cette version dans un hôte ni vu sa fenêtre. L'interface y
  démarre en anglais, car la langue du système est lue à la façon de Linux ; le bouton **FR** /
  **EN** fonctionne.
- **macOS** est pris en charge par la bibliothèque sur laquelle le plugin est construit (nih-plug),
  et le code n'a rien de propre à un autre système, mais il n'y a jamais été compilé ni lancé.

**Hôtes qui devraient fonctionner**

| Hôte | Systèmes | Format |
|---|---|---|
| Bitwig Studio | Linux, Windows, macOS | CLAP ou VST3 |
| Reaper | Linux, Windows, macOS | CLAP ou VST3 |
| Ardour, Mixbus | Linux, Windows, macOS | VST3 |
| Qtractor, Zrythm | Linux | CLAP ou VST3 |
| Renoise, Tracktion Waveform | Linux, Windows, macOS | VST3 |

**Ce que le plugin demande à l'hôte**

- **Le tempo**, facultatif, pour le relâchement au tempo. Sans lui, c'est le bouton de relâchement
  qui compte.
- **La compensation du retard.** Le plugin est toujours en retard de 20 ms, la plus longue
  anticipation, quel que soit le réglage d'anticipation, et il l'annonce : le retard ne change
  jamais pendant la lecture.
- Rien d'autre.

## Installation

### Depuis une release

Chaque release de la [page des releases](https://github.com/r3dlight/relief/releases/latest)
contient une archive pour Linux x86-64, compilée sur Ubuntu 22.04, avec les deux plugins, un script
d'installation et les manuels. La télécharger, puis :

```sh
tar xzf Relief-*-linux-x86_64.tar.gz
cd Relief-*-linux-x86_64
./install.sh
```

Le script copie le plugin CLAP dans `~/.clap`. Pour un hôte qui ne connaît que le VST3, lancer
`./install.sh vst3` à la place, qui copie le plugin VST3 dans `~/.vst3`. `./install.sh uninstall`
retire les deux. Relancer ensuite la recherche des plugins dans l'hôte. Le plugin a besoin de X11
ou XWayland, et d'OpenGL.

Les releases après la 0.1.0 contiennent aussi une archive zip pour Windows x86-64, avec les deux
plugins et les manuels. À partir de la prochaine release elle contient aussi `install.bat` : un
double-clic copie le plugin CLAP dans `%LOCALAPPDATA%\Programs\Common\CLAP`, le dossier de
l'utilisateur courant, sans droits d'administrateur (`install.bat vst3` pour le plugin VST3,
`install.bat uninstall` pour retirer les deux). Ce script n'a jamais été exécuté sur une machine
Windows. À la main : copier `Relief.clap` dans `C:\Program Files\Common Files\CLAP`, ou le
dossier `Relief.vst3` dans `C:\Program Files\Common Files\VST3` : un seul des deux formats.

La suite de cette section concerne la compilation depuis les sources.

### Prérequis

- Linux x86-64 avec X11 ou XWayland, et OpenGL.
- [Rust](https://rustup.rs) et Cargo, version 1.88 ou plus récente. La version stable suffit
  (vérifié avec Rust 1.100).
- Les paquets de développement suivants (noms Debian, Ubuntu, Pop!_OS) :

```sh
sudo apt install build-essential pkg-config \
    libx11-dev libx11-xcb-dev libxcursor-dev libxcb1-dev libxcb-icccm4-dev libxcb-dri2-0-dev \
    libxkbcommon-dev libgl-dev libasound2-dev libjack-jackd2-dev
```

`libasound2-dev` et `libjack-jackd2-dev` ne servent qu'au binaire autonome.

### Compiler

```sh
cargo xtask bundle relief --release
```

Les plugins sont créés dans `target/bundled/` : `Relief.clap` et `Relief.vst3`.

### Installer

```sh
mkdir -p ~/.clap && cp target/bundled/Relief.clap ~/.clap/
# ou, pour un hôte qui ne connaît que le VST3 :
mkdir -p ~/.vst3 && cp -r target/bundled/Relief.vst3 ~/.vst3/
```

N'installer qu'un des deux formats pour éviter les doublons dans la liste de l'hôte, puis relancer
la recherche des plugins.

## Utilisation

Le [manuel](docs/MANUEL.fr.md) explique tout ; en résumé :

1. Poser Relief sur une piste et lancer la lecture.
2. Cliquer un but, ou choisir soi-même le style et les réglages.
3. Glisser dans l'onde pour déplacer le seuil ; cliquer **Figer** pour travailler sur un passage
   fixe.
4. Lire **Pics** et **Creux** : orange, ça descend ; vert, ça monte.
5. Régler le **Gain** de sortie à la main, puis comparer avec **Bypass**.

| Geste | Effet |
|---|---|
| Glisser de haut en bas dans l'onde | Pose le seuil là où est le pointeur |
| Molette sur l'onde | Seuil, un demi-décibel par cran |
| Ctrl + molette sur l'onde | Taux |
| Glisser un bouton, Maj pour le réglage fin | Le règle |
| Molette sur un bouton | Un pas |
| Double-clic sur un bouton | Valeur par défaut |

La langue suit celle du système et se change avec le bouton **FR** / **EN** ; le choix est
enregistré avec le projet.

## Limites actuelles

- L'anticipation est un simple retard du son : le gain commence à descendre avant le pic, mais rien
  ne garantit qu'il soit arrivé au seuil à temps. Ce n'est pas un limiteur de crête exact.
- Pas de suréchantillonnage : une attaque très courte avec beaucoup de réduction peut créer du
  repliement.
- Les crêtes mesurées sont celles des échantillons, pas les crêtes vraies entre échantillons.
- Les deux canaux reçoivent toujours le même gain ; pas de mode milieu/côté, pas d'entrée de
  détection externe.
- L'onde affichée est recalculée à partir d'une trace du son à 4 000 points par seconde. Elle suit
  le traitement réel à un dixième de décibel près environ en moyenne (mesuré sur des salves de son
  grave, de son aigu et de bruit, dans les trois styles) ; l'écart peut atteindre deux décibels
  pendant un instant, au début d'une frappe, avec une attaque de 1 ms ou plus. En dessous de 1 ms,
  le gain bouge plus vite que ne dure un point de la trace : sur un clic, un point peut être faux
  de nombreux décibels. Les vumètres, eux, mesurent le son réellement traité.
- Le plus haut pic de sortie donné dans **Pics** vient de cette image : il peut être faux de trois
  quarts de décibel au plus. Les autres chiffres s'accordent avec la vraie sortie à un demi-décibel
  ou mieux.
- Un changement du filtre de détection ne vaut que pour le son à venir, pas pour l'onde déjà
  affichée.
- L'anticipation est sans effet en style Vintage.
- Les temps des boutons ne sont exacts qu'en style Net (attaque et relâchement font 90 % du chemin
  dans le temps affiché ; le relâchement dure environ 4 ms de plus, le temps qu'une crête est
  tenue). En Velours, le relâchement est plusieurs fois plus long après une longue réduction, c'est
  voulu, et la détection du niveau moyen n'attaque pas en moins de 2 ms environ. En Vintage, la
  boucle rend l'attaque plus rapide que ne dit le bouton, d'autant plus que le taux est élevé
  (environ 27 ms pour 100 ms à 4:1).
- Avec l'anticipation, le gain attend ce temps-là avant de remonter, pour que la fin d'une note
  garde son gain : le relâchement commence plus tard, de la durée de l'anticipation.
- **Creux** retire son gain dès qu'un pic passe le pied du coude. Sur un son dense dont les pics
  sont juste sous le coude, cela agit comme un limiteur : à écouter avant de s'y fier.
- La détection ne lit rien au-dessus de +18 dBFS.
- Le plugin retarde toujours le son de 20 ms, même sans anticipation. L'hôte le compense au
  mixage ; joué en direct à travers le plugin, le retard s'entend. Tourner l'anticipation pendant
  la lecture peut faire un clic.
- Le bypass n'égalise pas les niveaux.
- La fenêtre est redessinée en continu et ne se redimensionne pas.

## Développement

### Organisation du code

| Chemin | Contenu |
|---|---|
| `src/compress.rs` | Le compresseur : courbe et coude, détection (niveau, attaque, maintien, relâchement, les trois styles, la remontée des creux), anticipation, gain de sortie, mélange, bypass. |
| `src/scope.rs` | La trace de l'entrée tenue par le fil audio, l'image qui en est recalculée pour l'affichage, et les chiffres (pics, creux, réduction, l'avertissement). |
| `src/goals.rs` | Les dix buts, ce que chacun vise et l'endroit où il pose le seuil. |
| `src/lib.rs` | Le plugin : paramètres, traitement, vumètres, export CLAP et VST3. |
| `src/editor.rs` | L'interface. |
| `src/i18n.rs` | Les textes, en français et en anglais. |
| `src/main.rs` | Le binaire autonome, pour travailler sur l'interface sans hôte. |
| `docs/` | Manuels d'utilisation (`MANUAL.md`, `MANUEL.fr.md`), leur conversion en HTML (`build-html.sh`, `manual.css`, `links.lua`, résultat dans `html/`), logo et captures d'écran. |
| `packaging/install.sh` | Le script d'installation livré dans l'archive de release. |
| `xtask/` | La commande d'assemblage (`cargo xtask bundle`). |

### Comment ça marche

- **Le gain** est calculé en décibels, sans boucle en Net et en Velours : niveau, courbe à coude
  doux, puis un glissement à un pôle pour l'attaque et un autre pour le relâchement, chacun faisant
  90 % d'un saut dans le temps affiché. Net lit les crêtes de l'onde, chacune tenue 3 ms ; Velours
  et Vintage lisent le niveau moyen sur 8 ms.
- **Velours** ajoute une enveloppe lente qui garde la moitié d'une longue réduction et la rend six
  fois plus lentement.
- **Vintage** renvoie son propre gain dans le niveau qu'il lit. La courbe est résolue pour cette
  boucle, donc le son se pose sur la même courbe que dans les autres styles, coude compris.
- **La remontée des creux** suit le niveau moyen de l'entrée telle qu'elle est (pas de ce que laisse
  le filtre de détection), monte au rythme du relâchement et est plafonnée aussitôt par la crête de
  l'onde, pour qu'un pic ne soit jamais remonté.
- **L'image.** Le fil audio écrit une trace de l'entrée, 4 000 pas par seconde, dans un anneau de
  cases atomiques : ni verrou, ni allocation. L'interface lit les 13,5 dernières secondes et leur
  applique le même détecteur avec les réglages du moment. Tant que seul le temps avance, seuls les
  nouveaux pas sont calculés.
- **Rien dans le chemin audio n'alloue ni ne verrouille** ; une compilation de débogage s'arrête si
  cela arrive.

### Tests

```sh
cargo test --lib
```

### Validation

L'intégration continue passe le plugin CLAP dans
[clap-validator](https://github.com/free-audio/clap-validator), sauf le test
`state-invalid-random`, qui donne au plugin un mégaoctet d'octets au hasard en guise d'état :
nih-plug essaie d'allouer la longueur annoncée et le processus s'arrête. Le défaut est dans la
bibliothèque et ne se montre qu'avec un fichier de projet abîmé.

Les trois tests `state-reproducibility` sont écartés aussi. Depuis juillet 2026, le validateur veut
que le plugin demande une relecture de ses paramètres après le chargement d'un état, ce que nih-plug
ne fait pas. L'état lui-même revient à l'identique : les trois tests passent avec le validateur
d'avant ce changement.

```sh
clap-validator validate target/bundled/Relief.clap --only-failed \
  --exclude 'state-(invalid-random|reproducibility)'
```

### Intégration continue

`.github/workflows/ci.yml` tourne à chaque push et à chaque pull request. Sur Linux x86-64, il
vérifie le formatage et les lints, lance les tests, assemble les plugins, valide le plugin CLAP et
dépose une archive avec les deux plugins, le script d'installation, la licence, les README et les
manuels en HTML. Sur Windows x86-64, il lance les tests, assemble, valide et dépose une archive
zip. Pousser un tag comme `v0.1.0`, qui doit correspondre à la version de `Cargo.toml`, publie en
plus une release avec ces archives et leurs sommes de contrôle. C'est la version Linux qui décide :
si Windows échoue, la release sort sans son archive. macOS n'est pas compilé : les machines macOS
hébergées n'étaient pas disponibles quand cela a été essayé.

```sh
git tag v0.1.0
git push origin v0.1.0
```

### Les manuels

`docs/MANUAL.md` et `docs/MANUEL.fr.md` sont les sources. Après les avoir modifiés, reconstruire
les pages HTML livrées dans l'archive de release (il faut pandoc) :

```sh
docs/build-html.sh
```

### Travailler sur l'interface sans hôte

Le binaire autonome lit une variable d'environnement pour démarrer dans un état donné :

```sh
RELIEF_DEMO=1      cargo run --release -- -b dummy   # une batterie et une note tenue, compressées
RELIEF_DEMO=low    cargo run --release -- -b dummy   # seuil beaucoup trop bas : l'avertissement
RELIEF_DEMO=bypass cargo run --release -- -b dummy   # en bypass
```

Sans `-b dummy`, il se connecte à JACK ou ALSA. `--dpi-scale 0.94` rend la fenêtre un peu plus
petite ; c'est ainsi que les captures d'écran ont été prises.

### Traduire

Tous les textes de l'interface sont dans `src/i18n.rs`, une structure `Strings` par langue. Le
compilateur refuse une traduction incomplète. Pour essayer une langue sans changer celle du
système :

```sh
LC_ALL=en_US.UTF-8 RELIEF_DEMO=1 cargo run --release -- -b dummy
```

La documentation tient dans des fichiers à garder synchronisés : `README.md` et `docs/MANUAL.md`
(anglais), `README.fr.md` et `docs/MANUEL.fr.md` (français).

### À faire

- Écouter les dix buts sur de vraies pistes et affiner leurs réglages : ils suivent la grille des
  pics et des creux et passent leurs tests sur des sons de synthèse, mais n'ont pas été jugés à
  l'oreille.
- Essayer le plugin VST3, et le plugin dans d'autres hôtes que Bitwig Studio.
- Une comparaison à volume égal, une anticipation exacte, du suréchantillonnage, des traits de
  mesure sur l'onde au tempo de l'hôte, une entrée de détection externe.
- Renseigner le contact dans `src/lib.rs` (`EMAIL`). L'éditeur (`r3dlight`) et l'identifiant CLAP
  (`org.r3dlight.relief`) sont fixés ; l'identifiant ne doit plus changer, sinon les projets
  existants ne retrouveront plus le plugin.

## Licence

Relief est distribué sous **GPL version 3 ou ultérieure**. Le texte est dans [LICENSE](LICENSE). Ce
choix découle de l'export VST3 : les liaisons VST3 qu'utilise nih-plug sont sous GPLv3.

## Remerciements

- [nih-plug](https://github.com/robbert-vdh/nih-plug) de Robbert van der Helm, pour la bibliothèque
  de plugin et l'export CLAP et VST3.
- [egui](https://github.com/emilk/egui) et
  [egui-baseview](https://github.com/BillyDM/egui-baseview) pour l'interface.
- Les fiches de compression de Musician on a Mission, pour
  la grille des pics et des creux que suivent les buts. Les réglages de chaque but sont ceux de
  Relief.
- D. Giannoulis, M. Massberg et J. D. Reiss, « Digital Dynamic Range Compressor Design — A Tutorial
  and Analysis », *Journal of the Audio Engineering Society*, 2012.
