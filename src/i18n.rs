//! Interface texts, in French and in English.
//!
//! To add a language: a variant in [`Lang`], its code in `ALL`, `code()` and `strings()`, then a
//! translated [`Strings`] constant. The compiler flags any missing text.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Fr, Lang::En];

    /// Code saved with the plugin state and shown on the language button.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::Fr => &FR,
            Lang::En => &EN,
        }
    }

    /// The next language, for the button that cycles through them.
    pub fn next(self) -> Lang {
        let index = Self::ALL.iter().position(|&lang| lang == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    /// Recognises a code or a locale (`fr`, `fr_FR.UTF-8`, `en-GB`…).
    pub fn from_locale(locale: &str) -> Option<Lang> {
        let prefix = locale.get(..2)?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|lang| lang.code() == prefix)
    }

    /// System language from `LC_ALL`, `LC_MESSAGES` then `LANG`; English by default.
    pub fn system() -> Lang {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty())
            .and_then(|value| Self::from_locale(&value))
            .unwrap_or(Lang::En)
    }

    /// The saved setting is empty until the user chooses: the system is followed.
    pub fn from_setting(setting: &str) -> Lang {
        Self::from_locale(setting).unwrap_or_else(Self::system)
    }
}

pub struct Strings {
    pub subtitle: &'static str,
    /// Clean, velvet and vintage, then what each does.
    pub styles: [&'static str; 3],
    pub style_tips: [&'static str; 3],
    /// What each row of goals aims at: the peaks, the valleys.
    pub goal_rows: [&'static str; 2],
    /// Names of [`crate::goals::GOALS`], in the same order, then what each is for.
    pub goals: [&'static str; crate::goals::COUNT],
    pub goal_tips: [&'static str; crate::goals::COUNT],
    /// Added to the tip of a goal while no sound has been measured.
    pub goal_no_sound: &'static str,
    pub zoom_tip: &'static str,
    pub scale_tip: &'static str,
    pub freeze: &'static str,
    pub freeze_tip: &'static str,
    /// Said in the scope; `{reduction}` and `{suggested}` are replaced by decibels.
    pub threshold_too_low: &'static str,
    pub gain_stays_down: &'static str,
    pub never_under: &'static str,
    pub language_tip: &'static str,
    pub threshold: &'static str,
    pub threshold_tip: &'static str,
    pub ratio: &'static str,
    pub ratio_tip: &'static str,
    pub knee: &'static str,
    pub knee_tip: &'static str,
    pub attack: &'static str,
    pub attack_tip: &'static str,
    pub release: &'static str,
    pub release_tip: &'static str,
    pub lift: &'static str,
    pub lift_tip: &'static str,
    pub makeup: &'static str,
    pub makeup_tip: &'static str,
    pub mix: &'static str,
    pub mix_tip: &'static str,
    pub hold: &'static str,
    pub hold_tip: &'static str,
    pub range: &'static str,
    pub range_tip: &'static str,
    pub lookahead: &'static str,
    pub lookahead_tip: &'static str,
    pub sidechain: &'static str,
    pub sidechain_tip: &'static str,
    /// Shown for the detector filter at the bottom of its scale.
    pub off: &'static str,
    pub sync: &'static str,
    pub sync_free: &'static str,
    pub sync_tip: &'static str,
    pub delta: &'static str,
    pub delta_tip: &'static str,
    pub input: &'static str,
    pub output: &'static str,
    pub reduction: &'static str,
    pub curve: &'static str,
    pub curve_tip: &'static str,
    pub peaks: &'static str,
    pub peaks_tip: &'static str,
    pub valleys: &'static str,
    pub valleys_tip: &'static str,
    pub bypass: &'static str,
    pub bypass_tip: &'static str,
    pub peak: &'static str,
    pub meters_tip: &'static str,
    pub mean: &'static str,
    pub deepest: &'static str,
    pub reduction_tip: &'static str,
    pub no_sound: &'static str,
    pub hints: &'static str,
}

const FR: Strings = Strings {
    subtitle: "compresseur à vue",
    styles: ["Net", "Velours", "Vintage"],
    style_tips: [
        "Net : lit les crêtes de l'entrée et fait exactement ce que disent les réglages. Précis, pour dompter des pics ou donner du punch.",
        "Velours : lit le niveau moyen. Après une réduction longue ou profonde, une partie est rendue lentement : le niveau ne pompe pas. Pour une voix, une basse.",
        "Vintage : écoute sa propre sortie, comme les compresseurs anciens. L'attaque est plus ronde, la réduction se limite d'elle-même. Pour coller un groupe ou un mix.",
    ],
    goal_rows: ["PICS", "CREUX"],
    goals: [
        "Dompter les pics",
        "Régulariser",
        "Épaissir",
        "Éloigner",
        "Limiter",
        "Punch",
        "Moins de pièce",
        "Rapprocher",
        "Groove",
        "Coller un bus",
    ],
    goal_tips: [
        "Ne rattrape que ce qui dépasse, tout de suite, et relâche aussitôt : de la marge sans toucher au reste. À l'écran : de courtes pointes de réduction au début des notes.",
        "Rattrape tout de suite les moments forts et rend le gain lentement : le niveau d'une prise reste où on le pose. Pour une voix, une basse.",
        "Aplatit fort le début des notes et relâche aussitôt ; le corps n'est pas touché. Remonter ensuite le gain jusqu'à retrouver les pics d'avant (ligne Pics) : c'est le corps qui a grossi.",
        "Arrondit le début des notes, comme le fait la distance : le son recule dans le mix.",
        "Rien ne dépasse le seuil ; l'anticipation voit venir les pics.",
        "L'attaque lente laisse passer le coup, puis le corps du son est tenu en bas longtemps. À l'écran : le début de chaque note reste haut, la réduction dure plus de la moitié de la note et revient avant la suivante.",
        "Comme Punch, plus fort et plus longtemps : ce qui résonne après le coup est baissé. Remonter ensuite le gain jusqu'à retrouver les pics d'avant.",
        "Comme Punch, en douceur : le début des notes ressort un peu, comme de près. Le son avance dans le mix.",
        "Le coup passe, le corps est baissé puis revient aussitôt : le niveau bouge avec le rythme. Essayer le relâchement au tempo.",
        "Taux bas, attaque lente, relâchement vif, quelques décibels : les pistes du groupe bougent ensemble. Les graves sont tenus hors de la détection.",
    ],
    goal_no_sound: "Faire jouer la piste d'abord : le seuil sera placé d'après le son mesuré.",
    zoom_tip: "Durée affichée",
    scale_tip: "Échelle de l'onde : en décibels, les sons faibles se voient ; linéaire, c'est l'onde telle que l'affiche un éditeur audio",
    freeze: "Figer",
    threshold_too_low: "Seuil trop bas : les creux aussi sont baissés ({reduction} dB). Essayer vers {suggested} dB.",
    gain_stays_down: "Le gain ne remonte pas dans les creux ({reduction} dB) : raccourcir le relâchement ou le maintien.",
    never_under: "Seuil trop bas : le son est presque toujours au-dessus, la réduction ne revient jamais à zéro. Essayer vers {suggested} dB.",
    freeze_tip: "Arrête le défilement : l'onde reste en place et se redessine à chaque réglage touché, pour comparer sur le même passage. Le son continue.",
    language_tip: "Langue de l'interface",
    threshold: "SEUIL",
    threshold_tip: "Niveau au-dessus duquel le son est abaissé. Se règle aussi en glissant dans l'onde.",
    ratio: "TAUX",
    ratio_tip: "De combien ce qui dépasse le seuil est réduit : à 4:1, 4 dB au-dessus du seuil en donnent 1",
    knee: "COUDE",
    knee_tip: "Largeur de la zone, autour du seuil, où la compression s'installe progressivement. La bande claire à l'écran.",
    attack: "ATTAQUE",
    attack_tip: "Temps que met le gain à descendre. Courte : les pics sont rattrapés. Longue : le début des notes passe.",
    release: "RELÂCHEMENT",
    release_tip: "Temps que met le gain à remonter. Court : dense, risque de pompage. Long : plus lisse. Peut se caler sur le tempo, dessous.",
    lift: "CREUX",
    lift_tip: "Remonte ce qui est sous le seuil, jusqu'à cette valeur : les creux se comblent sans toucher aux pics. Le bruit de fond, très en dessous, n'est pas remonté.",
    makeup: "GAIN",
    makeup_tip: "Remonte le niveau après la compression",
    mix: "MIX",
    mix_tip: "Part du son compressé ; en dessous de 100 %, le son d'origine est mélangé (compression parallèle)",
    hold: "MAINTIEN",
    hold_tip: "Temps pendant lequel le gain reste en bas avant de remonter",
    range: "PLAGE",
    range_tip: "Réduction maximale : le gain ne descend jamais plus bas",
    lookahead: "ANTICIPATION",
    lookahead_tip: "Le gain descend avant l'arrivée du pic. Le plugin retarde toujours le son de 20 ms, quel que soit ce réglage ; l'hôte le compense. Sans effet en style Vintage, qui écoute sa propre sortie.",
    sidechain: "FILTRE DÉT.",
    sidechain_tip: "Tient les graves hors de la détection : la grosse caisse ou la basse ne font plus baisser tout le reste",
    off: "coupé",
    sync: "RELÂCHEMENT AU TEMPO",
    sync_free: "Libre",
    sync_tip: "Le relâchement dure une note au tempo du projet : le gain est revenu quand arrive la suivante",
    delta: "Écouter le retiré",
    delta_tip: "Fait entendre ce que le compresseur enlève, au lieu de ce qu'il laisse",
    input: "Entrée",
    output: "Sortie",
    reduction: "Réduction",
    curve: "COURBE",
    curve_tip: "Niveau de sortie selon le niveau d'entrée ; le point suit le son",
    peaks: "Pics",
    peaks_tip: "Le plus haut pic du passage affiché, avant › après tous les réglages (gain de sortie compris), et de combien il monte ou descend",
    valleys: "Creux",
    valleys_tip: "Niveau des creux (ce qui joue 6 dB ou plus sous le niveau moyen du passage affiché), avant › après tous les réglages, et de combien ils montent ou descendent",
    bypass: "Bypass",
    bypass_tip: "Laisse passer le son tel qu'il est entré, pour comparer à l'oreille. Tous les réglages restent en place. Le retard de l'anticipation est gardé, pour que rien ne saute.",
    peak: "crête",
    meters_tip: "Crête : le plus haut échantillon, tenu 1,5 s. Moy. : niveau moyen sur 300 ms, comme un vumètre. Réduction : la plus forte tenue 1,5 s, puis celle de l'instant. Le trait blanc marque la valeur tenue.",
    mean: "moy.",
    deepest: "max",
    reduction_tip: "Réduction moyenne quand le compresseur travaille, réduction la plus forte, et part du temps où il travaille",
    no_sound: "en attente de son",
    hints: "Glisser dans l'onde : seuil   ·   Ctrl + molette : taux   ·   Glisser un bouton : régler   ·   Maj : réglage fin   ·   Double-clic : valeur par défaut",
};

const EN: Strings = Strings {
    subtitle: "compressor by sight",
    styles: ["Clean", "Velvet", "Vintage"],
    style_tips: [
        "Clean: reads the peaks of the input and does exactly what the controls say. Precise, to tame peaks or add punch.",
        "Velvet: reads the average level. After a long or deep reduction, part of it is given back slowly: the level does not pump. For a voice, a bass.",
        "Vintage: listens to its own output, as old compressors did. The attack is rounder, the reduction limits itself. To glue a group or a mix.",
    ],
    goal_rows: ["PEAKS", "VALLEYS"],
    goals: [
        "Tame the peaks",
        "Even out",
        "Thicken",
        "Farther",
        "Limit",
        "Punch",
        "Less room",
        "Closer",
        "Groove",
        "Glue a bus",
    ],
    goal_tips: [
        "Only catches what sticks out, at once, and lets go at once: headroom, the rest untouched. On screen: short spikes of reduction at the start of the notes.",
        "Catches the loud moments at once and gives the gain back slowly: the level of a take stays where it is put. For a voice, a bass.",
        "Flattens the start of the notes hard and lets go at once; the body is untouched. Then bring the gain up until the peaks are back where they were (Peaks line): it is the body that has grown.",
        "Rounds off the start of the notes, as distance does: the sound moves back in the mix.",
        "Nothing gets past the threshold; the look-ahead sees the peaks coming.",
        "The slow attack lets the hit through, then the body of the sound is held down for long. On screen: the start of each note stays high, the reduction lasts more than half the note and is back before the next.",
        "As Punch, harder and for longer: what rings after the hit is turned down. Then bring the gain up until the peaks are back where they were.",
        "As Punch, gently: the start of the notes stands out a little, as from near. The sound moves forward in the mix.",
        "The hit goes through, the body is pulled down and comes back at once: the level moves with the rhythm. Try the release at tempo.",
        "Low ratio, slow attack, quick release, a few decibels: the tracks of the group move together. The lows are kept out of the detector.",
    ],
    goal_no_sound: "Play the track first: the threshold will be placed from the sound measured.",
    zoom_tip: "Length shown",
    scale_tip: "Scale of the wave: in decibels, quiet sound shows; linear, it is the wave as an audio editor draws it",
    freeze: "Freeze",
    threshold_too_low: "Threshold too low: the valleys are turned down too ({reduction} dB). Try around {suggested} dB.",
    gain_stays_down: "The gain does not come back in the valleys ({reduction} dB): shorten the release or the hold.",
    never_under: "Threshold too low: the sound is nearly always above it, the reduction never comes back to zero. Try around {suggested} dB.",
    freeze_tip: "Stops the scrolling: the wave stays in place and is redrawn at every control touched, to compare on the same passage. The sound goes on.",
    language_tip: "Interface language",
    threshold: "THRESHOLD",
    threshold_tip: "Level above which the sound is turned down. Also set by dragging in the wave.",
    ratio: "RATIO",
    ratio_tip: "By how much what is over the threshold is reduced: at 4:1, 4 dB over the threshold come out as 1",
    knee: "KNEE",
    knee_tip: "Width of the zone, around the threshold, where compression sets in gradually. The light band on screen.",
    attack: "ATTACK",
    attack_tip: "Time the gain takes to go down. Short: peaks are caught. Long: the start of the notes gets through.",
    release: "RELEASE",
    release_tip: "Time the gain takes to come back. Short: dense, may pump. Long: smoother. Can follow the tempo, below.",
    lift: "VALLEYS",
    lift_tip: "Raises what is under the threshold, by up to this much: the valleys fill in without touching the peaks. The noise floor, far below, is not raised.",
    makeup: "GAIN",
    makeup_tip: "Brings the level back up after the compression",
    mix: "MIX",
    mix_tip: "Share of compressed sound; under 100 %, the untouched sound is blended in (parallel compression)",
    hold: "HOLD",
    hold_tip: "Time the gain stays down before it comes back",
    range: "RANGE",
    range_tip: "Most reduction allowed: the gain never goes lower",
    lookahead: "LOOK-AHEAD",
    lookahead_tip: "The gain goes down before the peak arrives. The plugin always delays the sound by 20 ms, whatever this control says; the host makes up for it. No effect in the Vintage style, which listens to its own output.",
    sidechain: "DET. FILTER",
    sidechain_tip: "Keeps the lows out of the detector: the kick or the bass no longer pull everything else down",
    off: "off",
    sync: "RELEASE AT THE TEMPO",
    sync_free: "Free",
    sync_tip: "The release lasts a note at the tempo of the project: the gain is back when the next one comes",
    delta: "Hear what's cut",
    delta_tip: "Plays what the compressor takes off, instead of what it leaves",
    input: "Input",
    output: "Output",
    reduction: "Reduction",
    curve: "CURVE",
    curve_tip: "Output level against input level; the dot follows the sound",
    peaks: "Peaks",
    peaks_tip: "The highest peak of the passage shown, before › after all the controls (output gain included), and how much it goes up or down",
    valleys: "Valleys",
    valleys_tip: "Level of the valleys (what plays 6 dB or more under the average level of the passage shown), before › after all the controls, and how much they go up or down",
    bypass: "Bypass",
    bypass_tip: "Lets the sound through as it came in, to compare by ear. All the controls stay as they are. The delay of the look-ahead is kept, so that nothing jumps.",
    peak: "peak",
    meters_tip: "Peak: the highest sample, held 1.5 s. Mean: average level over 300 ms, as a VU meter reads. Reduction: the deepest held 1.5 s, then the one right now. The white mark is the held value.",
    mean: "mean",
    deepest: "max",
    reduction_tip: "Mean reduction while the compressor works, deepest reduction, and share of the time it works",
    no_sound: "waiting for sound",
    hints: "Drag in the wave: threshold   ·   Ctrl + wheel: ratio   ·   Drag a knob: set   ·   Shift: fine   ·   Double-click: default",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locale_gives_its_language() {
        assert_eq!(Lang::from_locale("fr_FR.UTF-8"), Some(Lang::Fr));
        assert_eq!(Lang::from_locale("en-GB"), Some(Lang::En));
        assert_eq!(Lang::from_locale("de_DE"), None);
        assert_eq!(Lang::Fr.next(), Lang::En);
    }
}
