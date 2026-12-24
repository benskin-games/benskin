//! What an impostor says.

use super::{Speaker, Stranger};
use crate::{
    checkpoint::Officer,
    story::{Joke, Line, Moment},
};

pub(super) const IMPOSTOR: Stranger = Stranger {
    who: Speaker::Officer(Officer::Impostor),
    habit: "Gets the job wrong, and wants the wallet before the papers.",
    jokes: &[
        Joke {
            moment: Moment::Hail,
            versions: [
                Line {
                    fr: "Halte ! Contrôle de... de tout ce que tu as !",
                    en: "Halt! This is a check of... of all you have!",
                    unsure: false,
                },
                Line {
                    fr: "Stop ! Éteins le phare et approche vite.",
                    en: "Stop! Lights off, and get over here, quick.",
                    unsure: false,
                },
                Line {
                    fr: "Arrête-toi ! C'est l'uniforme qui parle.",
                    en: "Stop! It's the uniform talking, not me.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Papers,
            versions: [
                Line {
                    fr: "Pas le permis. Montre plutôt le portefeuille.",
                    en: "Not the licence. Let me see the wallet instead.",
                    unsure: false,
                },
                Line {
                    fr: "Ce papier est à l'envers. Ah non, c'est moi.",
                    en: "This paper is upside down. Ah no, I am.",
                    unsure: false,
                },
                Line {
                    fr: "La carte grise est blanche ? Donc elle est fausse.",
                    en: "It expires in the future? Very suspicious.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bargain,
            versions: [
                Line {
                    fr: "La recette ne se négocie pas. Elle se donne.",
                    en: "We don't bargain here. You give, I take.",
                    unsure: false,
                },
                Line {
                    fr: "Un reçu ? Mon carnet est au lavage.",
                    en: "A receipt? My receipt book is in the wash.",
                    unsure: false,
                },
                Line {
                    fr: "Combien ? Tout. C'est le tarif du jour.",
                    en: "How much? All of it. It's today's special.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Fled,
            versions: [
                Line {
                    fr: "Attends ! J'ai mis l'uniforme pour rien, alors ?",
                    en: "Wait! Did I get all dressed up for nothing?",
                    unsure: false,
                },
                Line {
                    fr: "Reviens ! Je dois rendre l'uniforme demain !",
                    en: "Come back! I have to return this uniform tomorrow!",
                    unsure: false,
                },
                Line {
                    fr: "Appelez la police ! La vraie, cette fois !",
                    en: "Call the police! The real ones, this time!",
                    unsure: false,
                },
            ],
        },
    ],
};
