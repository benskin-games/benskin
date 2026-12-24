//! What a bandit who poses as a client says.

use super::{Speaker, Stranger};
use crate::story::{Joke, Line, Moment};

pub(super) const BANDIT: Stranger = Stranger {
    who: Speaker::Bandit,
    habit: "Cannot say where the ride goes, and never argues about the price.",
    jokes: &[
        Joke {
            moment: Moment::Destination,
            versions: [
                Line {
                    fr: "Dépose-moi là-bas. Après le là-bas, un peu plus loin.",
                    en: "Just over there. Then a bit more over there.",
                    unsure: false,
                },
                Line {
                    fr: "Roule seulement. Je te dirai quand on y est.",
                    en: "Just ride. I'll tell you when we get there.",
                    unsure: false,
                },
                Line {
                    fr: "Le nom du quartier ? Il va me revenir.",
                    en: "The name of the place? It will come back to me.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Fare,
            versions: [
                Line {
                    fr: "Ton prix est mon prix. Démarre seulement.",
                    en: "Your price is my price. Just start the bike.",
                    unsure: false,
                },
                Line {
                    fr: "Trop cher ? Non, non. J'aurais même dit plus.",
                    en: "Too much? No, no. I would have said more.",
                    unsure: false,
                },
                Line {
                    fr: "Entre frères, on ne discute pas. On y va.",
                    en: "Brothers never bargain. Let's go.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::SecondBike,
            versions: [
                Line {
                    fr: "La moto derrière ? Moi, je ne vois rien.",
                    en: "What bike behind us? I see no bike.",
                    unsure: false,
                },
                Line {
                    fr: "C'est mon cousin. Il ne connaît pas la route.",
                    en: "That is my cousin. He always gets lost.",
                    unsure: false,
                },
                Line {
                    fr: "Ne te retourne pas, c'est mauvais pour le cou.",
                    en: "Don't look back, it's bad for the neck.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Rerouted,
            versions: [
                Line {
                    fr: "Pas par là ! Il y a trop de... de lampadaires.",
                    en: "Not that way! There are too many... street lamps.",
                    unsure: false,
                },
                Line {
                    fr: "Tout ce monde ! Laisse-moi ici, ça va aller.",
                    en: "So many people! Drop me here, I'm fine.",
                    unsure: false,
                },
                Line {
                    fr: "La lumière me fatigue les yeux. Je descends.",
                    en: "The light is too much for my eyes. I get off here.",
                    unsure: false,
                },
            ],
        },
    ],
};
