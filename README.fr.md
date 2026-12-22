<img src="docs/logo.svg" alt="Relief" width="96">

# Relief

*[English](README.md) · Français*

Un **compresseur qui montre ce qu'il fait**, en plugin CLAP et VST3 pour Linux. L'onde qui entre,
celle qui sort et le gain retiré défilent ensemble ; le seuil et son coude sont dessinés dans l'onde
et s'y règlent à la souris. On compresse à l'œil, puis on vérifie à l'oreille.

![L'interface de Relief](docs/relief.fr.png)

## Ce qu'on voit

**Toute l'onde affichée suit les réglages en temps réel.** Le plugin garde les dernières secondes
du son qui entre et recalcule ce que le compresseur en fait avec les réglages du moment : tourner le
seuil, l'attaque, le relâchement, le taux, le coude ou le gain redessine aussitôt toute l'onde de
sortie et la courbe de réduction, pas seulement le son à venir. Avec **Figer**, l'onde reste en place
et on règle sur un passage fixe.

- **L'onde d'entrée en gris, l'onde de sortie en bleu par-dessus.** Le gris qui dépasse du bleu est
  ce que le compresseur a retiré : les pics rabotés se voient un par un.
- **La réduction de gain en orange**, en haut, sur la même échelle de temps : on voit à quelle
  vitesse le gain descend (attaque) et remonte (relâchement) par rapport aux notes.
- **Le seuil en jaune**, avec la bande du **coude** autour. Glisser de haut en bas dans l'onde pose
  le seuil là où est le pointeur ; la molette le déplace d'un demi-décibel, Ctrl + molette règle le
  taux.
- **La courbe** d'entrée/sortie, avec un point qui suit le son.
- **Pics et creux** sur la durée affichée, avant › après tous les réglages, et de combien chacun
  monte (vert) ou descend (orange) : ce que les réglages font au plus haut pic, et aux creux (ce
  qui joue 6 dB ou plus sous le niveau moyen). Ils suivent un réglage à l'instant où on le tourne.
  En dessous, la réduction (moyenne, maximale, part du temps où le compresseur travaille).
- **Bypass** : laisse passer le son tel qu'il est entré, pour juger à l'oreille ; les réglages
  restent en place et l'onde montre le son intact. Le retard de l'anticipation est gardé, pour que
  rien ne saute dans le temps. Le niveau n'est pas égalisé : un son compressé avec du gain de
  sortie est plus fort ou plus faible que le son en bypass, et l'oreille préfère le plus fort.
- **Les niveaux** d'entrée et de sortie, en crête (tenue 1,5 s) et en moyenne sur 300 ms comme un
  vumètre, et la réduction sur sa propre échelle. Lecture au demi-décibel.
- L'affichage couvre 3, 6 ou 12 secondes, en échelle linéaire (l'onde d'un éditeur audio) ou en
  décibels (les sons faibles se voient), et se **fige** pour regarder de près.

## Les réglages

- **Seuil, Taux, Coude, Attaque, Relâchement, Gain** : les réglages de base. Le taux va de 1:1 à
  20:1 avec beaucoup de course en bas de l'échelle (1,05:1, 1,2:1…) et Maj pour le réglage fin.
- **Un avertissement dans l'onde** quand les creux descendent avec les pics : si le seuil est sous
  les creux, donc que tout est baissé, il dit de combien et quel seuil les laisserait tranquilles ;
  si le seuil est bon mais que le gain n'a pas le temps de remonter (3 dB ou plus encore retirés
  dans les creux), il dit de raccourcir le relâchement. Les creux sont ce qui joue 6 dB ou plus
  sous le niveau moyen du passage affiché.
- **Creux** : remonte ce qui est sous le seuil, jusqu'à 12 dB, sans toucher aux pics (compression
  vers le haut). Le bruit de fond, très en dessous, n'est pas remonté. La part remontée se voit en
  vert en bas de l'onde.
- **Mix** : compression parallèle.
- **Maintien, Plage** (réduction maximale), **Anticipation** (jusqu'à 20 ms, compensée par l'hôte),
  **Filtre de détection** (tient les graves hors de la détection).
- **Relâchement au tempo** : le relâchement dure une note (1/32 à 1/2) au tempo du projet.
- **Écouter le retiré** : fait entendre ce que le compresseur enlève.
- **Il n'y a pas de gain automatique.** Le gain de sortie se règle à la main ; les chiffres
  avant › après sont là pour le décider.

### Trois styles

- **Net** : lit les crêtes de l'entrée et fait exactement ce que disent les réglages. Chaque crête
  de l'onde est tenue 3 ms, pour qu'un son tenu reçoive un gain stable.
- **Velours** : lit le niveau moyen ; après une réduction longue ou profonde, une partie est rendue
  lentement, pour que le niveau ne pompe pas.
- **Vintage** : écoute sa propre sortie, comme les compresseurs anciens ; l'attaque est plus ronde.

### Six buts

**Dompter les pics, Égaliser une voix, Punch, Coller un bus, Épaissir, Limiter.** Un but choisit le
style et les réglages, et **place le seuil d'après le son mesuré** sur la durée affichée (entre son
niveau moyen et ses pics, selon le but). Faire jouer la piste d'abord. Ce sont des points de départ :
le gain reste le vôtre.

## Installer

Il faut Rust et, pour compiler, les paquets de développement X11 et OpenGL de la distribution.

```sh
cargo xtask bundle relief --release      # target/bundled/Relief.clap et Relief.vst3
cp packaging/install.sh target/bundled/
target/bundled/install.sh                # le plugin CLAP, dans ~/.clap
```

Pour voir l'interface sans hôte : `RELIEF_DEMO=1 cargo run --release -- --backend dummy`.

## État du projet

Relief est tout neuf. Vérifié par les tests automatiques : la courbe et son coude, les temps
d'attaque, de maintien et de relâchement, les trois styles, l'anticipation, le filtre de détection,
les creux, la fidélité de l'onde affichée au traitement réel, le mélange, l'écoute du retiré, l'indépendance à la taille de tampon, les échantillons
invalides, les mesures de l'affichage. L'interface a été contrôlée sur des captures du binaire
autonome, en français et en anglais.

**Pas encore essayé dans un hôte, pas encore écouté sur de la vraie musique, et aucun geste à la
souris n'a été essayé.**

Limites connues :

- L'anticipation est un simple retard du son : le gain commence à descendre avant le pic, mais rien
  ne garantit qu'il soit arrivé au seuil à temps. Ce n'est pas un limiteur de crête exact.
- Pas de suréchantillonnage : une attaque très courte avec beaucoup de réduction peut créer du
  repliement.
- Les crêtes mesurées sont celles des échantillons, pas les crêtes vraies entre échantillons.
- Changer l'anticipation pendant la lecture peut faire un clic.
- Les deux canaux reçoivent toujours le même gain ; pas de mode milieu/côté, pas d'entrée de
  détection externe.
- L'onde affichée est recalculée à partir d'une trace du son à 4 000 points par seconde. Elle suit
  le traitement réel à un dixième de décibel près environ en moyenne (mesuré sur des salves de son
  grave, de son aigu et de bruit, dans les trois styles) ; l'écart peut atteindre deux décibels
  pendant un instant, au début d'une frappe, avec une attaque de 1 ms ou plus. En dessous de 1 ms,
  le gain bouge plus vite que ne dure un point de la trace : sur un clic, un point peut être faux
  de nombreux décibels. Les vumètres, eux,
  mesurent le son réellement traité.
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
- Creux retire son gain dès qu'un pic passe le pied du coude. Sur un son dense dont les pics sont
  juste sous le coude, cela agit comme un limiteur : à écouter avant de s'y fier.
- La détection ne lit rien au-dessus de +18 dBFS.
- Changer l'anticipation, ou passer vers ou depuis Vintage avec de l'anticipation, change la
  latence : l'hôte peut couper le son un instant.
- L'affichage est redessiné en continu.

## À faire

- Essayer dans Bitwig Studio et régler les styles et les buts à l'oreille.
- Valider le plugin CLAP avec clap-validator.
- Comparaison avec/sans à volume égal, anticipation exacte, suréchantillonnage, traits de mesure
  sur l'onde au tempo de l'hôte, entrée de détection externe.

## Licence

GPL-3.0-or-later, voir [LICENSE](LICENSE).
