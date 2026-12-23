<img src="logo.svg" alt="Relief" width="96">

# Manuel d'utilisation de Relief

*[English version](MANUAL.md)*

Relief est un compresseur qui montre ce qu'il fait. L'onde qui entre, celle qui sort et le gain
retiré défilent ensemble, et toute l'image est redessinée à l'instant où l'on tourne un réglage. On
règle la compression à l'œil, puis on vérifie à l'oreille.

![L'interface de Relief](relief.fr.png)

Ce manuel explique comment se servir du plugin. Pour l'installer ou le compiler, voir le
[README](https://github.com/r3dlight/relief/blob/main/README.fr.md#installation).

## Sommaire

1. [En cinq minutes](#en-cinq-minutes)
2. [La fenêtre](#la-fenêtre)
3. [Lire l'onde](#lire-londe)
4. [Les réglages](#les-réglages)
5. [Les trois styles](#les-trois-styles)
6. [Les buts](#les-buts)
7. [Pics, creux et réduction](#pics-creux-et-réduction)
8. [Quand le seuil est trop bas](#quand-le-seuil-est-trop-bas)
9. [Remonter les creux](#remonter-les-creux)
10. [Comparer à l'oreille](#comparer-à-loreille)
11. [Les vumètres](#les-vumètres)
12. [Le relâchement au tempo](#le-relâchement-au-tempo)
13. [Aide-mémoire des gestes](#aide-mémoire-des-gestes)
14. [Recettes](#recettes)
15. [Questions fréquentes](#questions-fréquentes)
16. [Hôtes et systèmes compatibles](#hôtes-et-systèmes-compatibles)
17. [Limites connues](#limites-connues)

## En cinq minutes

1. Poser Relief sur une piste et ouvrir sa fenêtre. Lancer la lecture : l'onde défile.
2. Cliquer un **but** (Dompter les pics, Régulariser, Punch…). Il choisit un style et les
   réglages, et pose le seuil là où il faut dans le son qui joue.
3. Glisser de haut en bas **dans l'onde** pour déplacer le seuil. Le gris qui dépasse du bleu est
   ce que le compresseur retire.
4. Cliquer **Figer** pour travailler sur un passage fixe : chaque réglage tourné redessine les
   mêmes pics.
5. Lire **Pics** et **Creux** à côté de l'onde : ils disent de combien chacun monte ou descend.
6. Régler soi-même le **Gain** de sortie, puis cliquer **Bypass** pour comparer à l'oreille.

Il n'y a aucun gain automatique : le niveau de sortie se règle toujours à la main.

## La fenêtre

De haut en bas :

- **Barre du haut.** Le style (**Net**, **Velours**, **Vintage**), la durée affichée (**3 s**,
  **6 s**, **12 s**), l'échelle de l'onde (**Lin** ou **dB**), **Figer**, et le choix de la langue
  (**FR** / **EN**).
- **L'onde**, à gauche : entrée, sortie, réduction de gain, seuil et coude.
- **La courbe**, à droite : niveau de sortie en fonction du niveau d'entrée, avec un point qui suit
  le son.
- **Les chiffres**, sous la courbe : pics, creux et réduction sur la durée affichée.
- **Les buts**, sur deux rangées (pics, creux), et **Bypass** au bout.
- **Les réglages** : huit grands boutons, quatre petits.
- **Relâchement au tempo**, **Écouter le retiré**, et les **vumètres**.
- **Barre d'aide** : le rappel des gestes.

## Lire l'onde

- **En gris : l'entrée. En bleu, par-dessus : la sortie.** Là où le gris dépasse du bleu, du gain a
  été retiré. Là où le bleu dépasse du gris, du gain a été ajouté (gain de sortie, ou creux
  remontés).
- **En orange, en haut : la réduction de gain**, sur sa propre échelle en décibels (0 à -24). Elle
  montre à quelle vitesse le gain descend (attaque) et remonte (relâchement) par rapport aux notes.
- **En vert, en bas : le gain donné aux creux**, quand **Creux** est au-dessus de zéro.
- **Trait jaune : le seuil**, avec la bande du **coude** autour.

**Toute l'onde suit les réglages.** Relief garde les dernières secondes de l'entrée et recalcule ce
que le compresseur en fait avec les réglages du moment. Tourner le seuil, le taux, le coude,
l'attaque, le relâchement ou le gain redessine aussitôt toute l'onde de sortie et toute la courbe de
réduction, pas seulement le son à venir.

**Figer** arrête le défilement. Le son continue, mais l'image reste sur le même passage, et elle
est toujours redessinée à chaque réglage touché : c'est la façon de voir ce qu'un réglage fait aux
mêmes pics. La durée affichée peut encore être changée une fois l'onde figée.

**Lin** montre l'onde comme un éditeur audio. **dB** montre les niveaux en décibels, donc les sons
faibles se voient aussi ; l'onde paraît alors beaucoup plus pleine.

## Les réglages

Tous les niveaux bougent par pas d'un demi-décibel. Maintenir **Maj** pour un réglage fin ;
double-cliquer un bouton pour le remettre à sa valeur par défaut.

| Réglage | Plage | Ce qu'il fait |
|---|---|---|
| **Seuil** | -60 à 0 dB | Le niveau au-dessus duquel du gain est retiré. Se règle aussi en glissant dans l'onde. |
| **Taux** | 1:1 à 20:1 | Combien est retiré au-dessus du seuil. L'essentiel de la course est en bas de l'échelle (1,05:1, 1,2:1, 1,5:1…) pour les réglages subtils. |
| **Coude** | 0 à 24 dB | Largeur de la zone autour du seuil où le taux arrive progressivement. |
| **Attaque** | 0,05 à 250 ms | Temps que met le gain à descendre. Courte : les pics sont rattrapés. Longue : le début des notes passe. |
| **Relâchement** | 5 à 2500 ms | Temps que met le gain à remonter. |
| **Creux** | 0 à 12 dB | Remonte ce qui est sous le seuil. Voir [Remonter les creux](#remonter-les-creux). |
| **Gain** | -12 à +24 dB | Gain de sortie, réglé à la main. |
| **Mix** | 0 à 100 % | Mélange du son compressé avec le son tel qu'il est entré (compression parallèle). |
| **Maintien** | 0 à 500 ms | Temps que le gain attend avant de commencer à remonter. |
| **Plage** | 1 à 60 dB | Le gain maximal qui peut être retiré. |
| **Anticipation** | 0 à 20 ms | Le gain descend déjà quand un pic arrive. Le plugin retarde toujours le son de 20 ms, quel que soit ce réglage ; l'hôte compense. |
| **Filtre dét.** | coupé, 20 à 500 Hz | Tient les graves hors de la détection, pour qu'une basse ou une grosse caisse ne tire pas le gain vers le bas. |

L'attaque et le relâchement sont le temps que met le gain à faire 90 % du chemin.

## Les trois styles

- **Net** lit les crêtes de l'entrée et fait exactement ce que disent les réglages. Précis : pour
  dompter des pics, donner du punch ou limiter. Les temps des boutons sont exacts dans ce style.
- **Velours** lit le niveau moyen. Après une réduction longue ou profonde, une partie est rendue
  lentement, pour que le niveau ne pompe pas. Pour une voix, une basse. Le relâchement est
  plusieurs fois plus long que ne dit le bouton après une longue réduction : c'est le but du style.
- **Vintage** écoute sa propre sortie, comme les compresseurs anciens. L'attaque est plus ronde, et
  plus rapide que ne dit le bouton, d'autant plus que le taux est élevé. L'anticipation est sans
  effet dans ce style.

Dans tous les styles, le seuil veut dire la même chose, et le son se pose sur la courbe dessinée à
droite.

## Les buts

Un but est un point de départ. Il choisit le style et les réglages, et **pose le seuil d'après le
son mesuré** sur la durée affichée. Laisser jouer la piste quelques secondes d'abord. Le gain de
sortie n'est jamais touché, et le mix revient à 100 %.

Les buts sont sur deux rangées, selon ce qu'ils visent. C'est la grille habituelle de la
compression : la vitesse de l'attaque et la hauteur du seuil décident de ce que le compresseur
travaille.

- **Pics** : seuil haut et attaque rapide. Le gain descend en courtes pointes au début des notes et
  revient ; la suite n'est pas touchée.
- **Creux** : seuil bas et attaque lente. Le début de chaque note passe, puis le gain reste baissé
  plus de la moitié de la note, et revient avant la suivante.

Les deux autres coins de la grille sont laissés de côté exprès : une attaque rapide avec un seuil
bas aplatit tout, et une attaque lente avec un seuil haut ne fait rien.

Le seuil est posé d'après la part du temps que le son passe au-dessus, ce qu'on cherche quand on
règle un seuil à la main : 5 à 35 % pour les pics, 55 à 70 % pour les creux.

| But | Style | Taux | Attaque / relâchement | Temps au-dessus du seuil | Pour |
|---|---|---|---|---|---|
| **Dompter les pics** | Net | 4:1 | 1 / 60 ms | 15 % | De la marge : rattraper ce qui dépasse et relâcher aussitôt. |
| **Régulariser** | Velours | 3:1 | 3 / 300 ms | 20 % | Les moments forts sont rattrapés tout de suite et rendus lentement : une voix, une basse. Graves sous 90 Hz tenus hors de la détection. |
| **Épaissir** | Net | 8:1 | 0,5 / 40 ms | 35 % | Le début des notes est aplati fort, le corps n'est pas touché. Remonter le gain jusqu'à ce que **Pics** revienne où il était : le corps a grossi. |
| **Éloigner** | Net | 6:1, coude large | 0,2 / 100 ms | 25 % | Le début des notes est arrondi, comme par la distance : le son recule. |
| **Limiter** | Net | 20:1 | 0,3 / 80 ms, anticipation 3 ms | 5 % | Rien ne dépasse. |
| **Punch** | Net | 4:1 | 30 / 250 ms | 60 % | Le coup passe, puis le corps est tenu en bas longtemps. |
| **Moins de pièce** | Net | 6:1 | 15 / 400 ms | 70 % | Comme Punch, plus fort et plus longtemps : ce qui résonne après le coup est baissé. Remonter le gain jusqu'à ce que **Pics** revienne où il était. |
| **Rapprocher** | Net | 2,5:1, coude large | 40 / 200 ms | 55 % | Comme Punch, en douceur : le début des notes ressort un peu, le son avance. |
| **Groove** | Net | 4:1 | 30 / 60 ms | 60 % | Le corps est baissé et revient aussitôt : le niveau bouge avec le rythme. Essayer le relâchement au tempo. |
| **Coller un bus** | Vintage | 2:1, coude large | 30 / 100 ms | 55 % | Quelques décibels : les pistes du groupe bougent ensemble. Graves sous 100 Hz tenus hors de la détection. |

Les chiffres du tableau sont des points de départ choisis pour Relief ; seule la grille est d'usage
courant. Un but reste allumé tant que ses réglages ne sont pas touchés ; le seuil peut être déplacé
librement.

## Pics, creux et réduction

Sous la courbe, trois lignes mesurées sur la durée affichée :

- **Pics** : le plus haut pic avant › après tous les réglages, gain de sortie compris, puis de
  combien il a bougé.
- **Creux** : le niveau des creux avant › après, puis de combien ils ont bougé. Les creux sont ce
  qui joue 6 dB ou plus sous le niveau moyen du passage. Un son sans creux marqués affiche un
  tiret.
- **Réduction** : la réduction de gain moyenne pendant que le compresseur travaille, la plus
  profonde, et la part du temps où il travaille.

Le chiffre en couleur est celui à regarder : **orange quand ça descend, vert quand ça monte**, gris
quand ça ne bouge pas. Ils sont mesurés de nouveau à l'instant où un réglage bouge.

Une compression au sens habituel descend les pics et laisse les creux tranquilles ; avec du gain de
sortie, ou avec **Creux**, les creux montent. Si les deux lignes sont orange d'à peu près la même
valeur, le compresseur ne fait que tout baisser.

Les pics sont la plus haute crête ; les creux sont un niveau moyen, relevé de 3 dB pour être
comparable au seuil. Comparer les écarts, pas les deux niveaux entre eux.

## Quand le seuil est trop bas

![L'avertissement dans l'onde quand le seuil est sous les creux](relief-low.fr.png)

Avec une attaque rapide, le compresseur vise les pics. Quand les creux descendent avec eux, une
ligne orange le dit en bas de l'onde :

- **« Seuil trop bas : les creux aussi sont baissés (-16,5 dB). Essayer vers -21,0 dB. »** Le seuil
  est sous les creux, donc tout est compressé et rien n'est égalisé. Le chiffre est ce que les
  creux perdent ; le seuil proposé les laisserait tranquilles.
- **« Le gain ne remonte pas dans les creux : raccourcir le relâchement ou le maintien. »** Le seuil
  est bon, mais il reste 3 dB ou plus de réduction dans les creux parce que le gain n'a pas le
  temps de remonter entre deux pics.

Avec une attaque lente, 15 ms ou plus, le compresseur vise le corps des notes : baisser les creux
est alors son rôle, et aucune des deux lignes ne s'affiche. Une chose reste aller trop loin :

- **« Seuil trop bas : le son est presque toujours au-dessus, la réduction ne revient jamais à
  zéro. Essayer vers -24,0 dB. »** Le son est au-dessus du seuil 90 % du temps ou plus. Le seuil
  proposé le laisse passer dessous un bon quart du temps.

Relief ne fait que le dire ; il ne touche jamais à un réglage de lui-même.

## Remonter les creux

**Creux** donne du gain à ce qui est sous le seuil : un demi-décibel par décibel sous le pied du
coude, jusqu'à la valeur du bouton. Le bruit de fond, 40 dB et plus sous le seuil, n'est pas
remonté. Le gain donné se voit en vert en bas de l'onde, et la courbe se relève sur sa gauche.

Le gain monte aussi lentement que le relâchement, et il est retiré à l'instant où un pic arrive :
un creux remonté ne pousse donc jamais un pic plus haut.

Pour grossir les passages faibles et réduire les pics en même temps : seuil dans le haut de l'onde
pour ne prendre que les pics, **Creux** entre 3 et 9 dB, puis lire **Pics** (orange) et **Creux**
(vert).

## Comparer à l'oreille

- **Bypass** laisse passer le son tel qu'il est entré. Les réglages restent en place, l'onde montre
  le son intact et « BYPASS » est écrit en haut. L'entrée et la sortie se font en fondu de 20 ms,
  sans clic. Le retard de 20 ms du plugin est gardé, donc rien ne saute dans le temps.

  ![Relief en bypass](relief-bypass.fr.png)

- **Écouter le retiré** fait entendre ce que le compresseur enlève au lieu de ce qu'il laisse : du
  silence quand il ne fait rien, des clics quand il ne prend que les débuts de notes.

Le niveau n'est pas égalisé entre le bypass et le son compressé, puisque rien n'est réglé
automatiquement. L'oreille préfère presque toujours le plus fort de deux sons : régler le **Gain**
de sortie pour que les deux sonnent au même volume avant de juger.

## Les vumètres

- **Entrée** et **Sortie** : la barre est le niveau moyen sur 300 ms, comme le lit un vumètre ; le
  trait blanc est la crête, tenue 1,5 s. Les chiffres donnent les deux, au demi-décibel.
- **Réduction** : la réduction la plus profonde, tenue 1,5 s, et celle de l'instant.

Les vumètres mesurent le son réellement traité, pas l'image.

## Le relâchement au tempo

**Relâchement au tempo** fait durer le relâchement une valeur de note au tempo du projet : 1/32,
1/16, 1/8, 1/4 ou 1/2. Le gain est revenu au repos quand arrive la note suivante, et respire avec le
morceau. **Libre** rend la main au bouton. Sans tempo donné par l'hôte, c'est le bouton qui compte.

## Aide-mémoire des gestes

| Geste | Effet |
|---|---|
| Glisser de haut en bas dans l'onde | Pose le seuil là où est le pointeur |
| Molette sur l'onde | Seuil, un demi-décibel par cran |
| Ctrl + molette sur l'onde | Taux |
| Glisser un bouton de haut en bas | Le règle |
| Maj + glisser | Réglage fin |
| Molette sur un bouton | Un pas |
| Double-clic sur un bouton | Valeur par défaut |
| Survoler un réglage | Son explication |

## Recettes

- **Une voix qui saute sur certains mots.** But **Régulariser**. Déplacer le seuil jusqu'à ce que
  la réduction ne travaille que sur les mots forts, 3 à 6 dB. Vérifier que **Creux** reste gris.
- **Une caisse claire sans claquant.** But **Punch**. Allonger l'attaque jusqu'à ce que la première
  pointe de chaque frappe traverse le bleu intacte, puis raccourcir le relâchement jusqu'à ce que le
  gain soit revenu avant la frappe suivante.
- **Trop de pièce sur la batterie.** But **Moins de pièce**, puis remonter le gain jusqu'à ce que
  **Pics** affiche ce qu'il affichait avant : les frappes sont où elles étaient, ce qui résonne
  après est plus bas.
- **Une basse aux notes inégales.** Style **Velours**, taux 3:1 à 4:1, attaque 20 ms, relâchement
  150 à 250 ms.
- **Un bus de mix à tenir ensemble.** But **Coller un bus**. Viser 1 à 3 dB de réduction ; essayer
  **Relâchement au tempo** à 1/4 ou 1/2.
- **Un son plus épais.** But **Épaissir**, puis remonter le gain jusqu'à ce que **Pics** affiche ce
  qu'il affichait avant.
- **Un instrument à reculer ou à avancer.** Buts **Éloigner** et **Rapprocher**.
- **Passages faibles plus forts, pics plus bas.** Voir [Remonter les creux](#remonter-les-creux).

## Questions fréquentes

**Pourquoi n'y a-t-il pas de gain automatique ?** C'est voulu. Un gain de sortie automatique rend le
son compressé plus fort, et plus fort paraît meilleur quels que soient les réglages. Les chiffres
avant › après sont là pour régler le gain à la main.

**L'onde affichée et les vumètres ne disent pas tout à fait la même chose.** L'onde est recalculée
à partir d'une trace de l'entrée à 4 000 points par seconde ; les vumètres mesurent la vraie sortie.
Ils s'accordent à un dixième de décibel environ en moyenne. Voir
[Limites connues](#limites-connues).

**L'image n'a pas changé quand j'ai bougé le filtre de détection.** Un changement du filtre de
détection ne vaut que pour le son à venir, pas pour l'onde déjà affichée.

**Le son est en retard quand je joue à travers le plugin.** Relief retarde toujours le son de
20 ms, la plus longue anticipation, pour que son retard ne change jamais pendant la lecture. L'hôte
le compense sur les pistes enregistrées ; sur un instrument joué en direct à travers le plugin, il
s'entend.

**Le pic après compression descend moins que ne dit la réduction.** Avec une attaque lente, le plus
haut pic de la sortie est le début de la frappe, qui passe avant que le gain soit descendu.

**Mon relâchement ne dure pas ce que dit le bouton.** Les temps ne sont exacts qu'en style **Net**.
Voir [Les trois styles](#les-trois-styles).

## Hôtes et systèmes compatibles

Relief est un plugin CLAP et VST3 pour Linux x86-64, avec X11 ou XWayland et OpenGL. **Il n'a été
essayé que dans Bitwig Studio, en CLAP.** Il devrait se charger dans tout hôte qui accepte l'un des
deux formats : Reaper, Ardour, Qtractor, Zrythm, Renoise, Tracktion Waveform. Voir le
[README](https://github.com/r3dlight/relief/blob/main/README.fr.md#compatibilité) pour le détail.

Le plugin ne demande rien de particulier à l'hôte. Il se sert du tempo, si l'hôte en donne un, pour
le relâchement au tempo, et il annonce son retard, toujours de 20 ms.

## Limites connues

- Il n'a été écouté que dans Bitwig Studio, sur de la voix, du piano et de la guitare, et c'était
  avant que les buts soient refaits sur la grille des pics et des creux : tels qu'ils sont, les
  buts n'ont été vérifiés que par la mesure, sur des notes, une batterie et une voix de synthèse.
  Prenez-les comme point de départ.
- L'anticipation est un simple retard du son : le gain commence à descendre avant le pic, mais rien
  ne garantit qu'il soit arrivé à temps. Ce n'est pas un limiteur de crête exact.
- Pas de suréchantillonnage : une attaque très courte avec beaucoup de réduction peut créer du
  repliement.
- Les crêtes sont celles des échantillons, pas les crêtes vraies entre échantillons.
- Les deux canaux reçoivent toujours le même gain ; pas de mode milieu/côté, pas d'entrée de
  détection externe.
- L'onde affichée suit le traitement réel à un dixième de décibel environ en moyenne. L'écart peut
  atteindre deux décibels pendant un instant au début d'une frappe avec une attaque de 1 ms ou plus,
  et de nombreux décibels sur un point isolé avec une attaque sous 1 ms.
- Le plus haut pic de sortie affiché dans **Pics** peut être faux de trois quarts de décibel au
  plus.
- Avec l'anticipation, le relâchement commence plus tard, de la durée de l'anticipation.
- **Creux** retire son gain dès qu'un pic passe le pied du coude. Sur un son dense dont les pics
  sont juste sous le coude, cela agit comme un limiteur : à écouter avant de s'y fier.
- La détection ne lit rien au-dessus de +18 dBFS.
- Le bypass n'égalise pas les niveaux.
- La fenêtre est redessinée en continu, et ne se redimensionne pas.
