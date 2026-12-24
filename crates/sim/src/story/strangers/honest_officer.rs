//! What an honest officer says.

use super::{Speaker, Stranger};
use crate::{
    checkpoint::Officer,
    story::{Joke, Line, Moment},
};

pub(super) const HONEST_OFFICER: Stranger = Stranger {
    who: Speaker::Officer(Officer::Honest),
    habit: "Asks for each paper by name, and never for money.",
    jokes: &[
        Joke {
            moment: Moment::Hail,
            versions: [
                Line {
                    fr: "Coupez le moteur, s'il vous plaît. Merci bien.",
                    en: "Engine off, please. My ears thank you.",
                    unsure: false,
                },
                Line {
                    fr: "Garez-vous au bord. Ce ne sera pas long.",
                    en: "Pull over, please. It won't take long, I promise.",
                    unsure: false,
                },
                Line {
                    fr: "On s'arrête, chef. Les freins marchent ? Bon début.",
                    en: "Stop there, boss. The brakes work? A good start.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Papers,
            versions: [
                Line {
                    fr: "Permis, carte grise, assurance. Dans cet ordre.",
                    en: "Licence, registration, insurance. In that order.",
                    unsure: false,
                },
                Line {
                    fr: "Je lis tout, même le verso. Patience.",
                    en: "I read it all, even the back. Bear with me.",
                    unsure: false,
                },
                Line {
                    fr: "La photo du permis, c'est vous ? Courage.",
                    en: "Is that you in the photo? You have my sympathy.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bargain,
            versions: [
                Line {
                    fr: "Rangez l'argent. Je cherche un permis, pas un pourboire.",
                    en: "Put that away. I asked for papers, not a tip.",
                    unsure: false,
                },
                Line {
                    fr: "Ça, c'est un billet. J'ai demandé l'assurance.",
                    en: "That is a banknote. I asked for the insurance.",
                    unsure: false,
                },
                Line {
                    fr: "Plus vous discutez, plus j'écris.",
                    en: "The more you talk, the more I write.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Fled,
            versions: [
                Line {
                    fr: "Il fuit avec sa plaque bien visible. Merci !",
                    en: "He runs, and he shows me his plate. How kind!",
                    unsure: false,
                },
                Line {
                    fr: "Courez, courez. L'amende marche, mais elle arrive.",
                    en: "Go on, run. The fine walks, but it gets there.",
                    unsure: false,
                },
                Line {
                    fr: "J'ai noté le numéro. On se revoit bientôt !",
                    en: "I have your number. See you very soon!",
                    unsure: false,
                },
            ],
        },
    ],
};
