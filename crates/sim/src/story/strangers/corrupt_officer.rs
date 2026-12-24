//! What a corrupt officer says.

use super::{Speaker, Stranger};
use crate::{
    checkpoint::Officer,
    story::{Joke, Line, Moment},
};

pub(super) const CORRUPT_OFFICER: Stranger = Stranger {
    who: Speaker::Officer(Officer::Corrupt),
    habit: "Always finds a fault, and never says the word money.",
    jokes: &[
        Joke {
            moment: Moment::Hail,
            versions: [
                Line {
                    fr: "Champion ! Viens, on va causer un peu.",
                    en: "Champion! Come here, let's have a little chat.",
                    unsure: false,
                },
                Line {
                    fr: "Viens sous mon parasol. On n'est pas pressés.",
                    en: "Come under my parasol. There is no rush at all.",
                    unsure: false,
                },
                Line {
                    fr: "Toi, je t'attendais. Enfin, toi ou un autre.",
                    en: "I was waiting for you. Well, for anyone.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Papers,
            versions: [
                Line {
                    fr: "Tout est en règle ? C'est ça qui m'inquiète.",
                    en: "All in order? That is what worries me.",
                    unsure: false,
                },
                Line {
                    fr: "Ton rétroviseur m'a mal regardé. C'est grave.",
                    en: "Your mirror gave me a bad look. This is serious.",
                    unsure: false,
                },
                Line {
                    fr: "Ton dossier est complet, mais il est un peu mince.",
                    en: "Your file is complete. It just feels a bit thin.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bargain,
            versions: [
                Line {
                    fr: "Tu vois ? Quand on se parle, la route s'ouvre.",
                    en: "You see? We talk, and the road opens.",
                    unsure: false,
                },
                Line {
                    fr: "Moi, demander ? Jamais. Mais mon carnet est ouvert.",
                    en: "Me, ask? Never. But my notebook is open.",
                    unsure: false,
                },
                Line {
                    fr: "Mets le gombo dans la sauce et roule, champion.",
                    en: "Add a little something to the soup, and off you go.",
                    unsure: true,
                },
            ],
        },
        Joke {
            moment: Moment::Fled,
            versions: [
                Line {
                    fr: "Reviens ! On était presque amis !",
                    en: "Come back! We were nearly friends!",
                    unsure: false,
                },
                Line {
                    fr: "Et mon café ? Il part avec mon café !",
                    en: "My coffee! He is riding off with my coffee!",
                    unsure: false,
                },
                Line {
                    fr: "Fuis ! Demain, je suis encore au même endroit.",
                    en: "Run! Tomorrow I sit in the very same spot.",
                    unsure: false,
                },
            ],
        },
    ],
};
