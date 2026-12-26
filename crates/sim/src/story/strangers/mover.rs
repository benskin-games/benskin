//! What someone who moves house says about their things, and someone who brings a pig home about the
//! animal. The rule is in [`moving`](crate::moving).

use super::{Speaker, Stranger};
use crate::story::{Joke, Line, Moment};

pub(super) const MOVER: Stranger = Stranger {
    who: Speaker::Mover,
    habit: "Looks back at the load more often than at the road.",
    jokes: &[
        Joke {
            moment: Moment::MovesHouse,
            versions: [
                Line {
                    fr: "Toute ma vie est sur ta moto. Roule doucement !",
                    en: "My whole life is on your bike. Ride gently!",
                    unsure: false,
                },
                Line {
                    fr: "J'ai promis au bailleur de partir. Démarre vite !",
                    en: "I told the landlord I am out. Start the bike!",
                    unsure: false,
                },
                Line {
                    fr: "Le camion était trop cher. Et toi, tu es courageux !",
                    en: "The truck was too expensive. And you are brave!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::LoadLeans,
            versions: [
                Line {
                    fr: "Ça penche ! Arrête-toi et serre la corde !",
                    en: "It is leaning! Stop and tie the rope!",
                    unsure: false,
                },
                Line {
                    fr: "Mes affaires dansent derrière. Serre un peu !",
                    en: "My things are dancing back here. Tie them!",
                    unsure: false,
                },
                Line {
                    fr: "La corde est fatiguée. Arrête-toi un instant !",
                    en: "The rope is tired. Stop for a moment!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::LoadFalls,
            versions: [
                Line {
                    fr: "C'est tombé ! Retourne le chercher !",
                    en: "It fell off! Go back and get it!",
                    unsure: false,
                },
                Line {
                    fr: "Hé ! Ma maison est sur la route. Demi-tour !",
                    en: "Hey! My house is on the road. Turn around!",
                    unsure: false,
                },
                Line {
                    fr: "On a semé quelque chose. Et ça ne poussera pas !",
                    en: "We planted something back there. It will not grow!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::LoadPickedUp,
            versions: [
                Line {
                    fr: "Voilà. Un peu de poussière, et c'est comme neuf.",
                    en: "There. A bit of dust, and it is like new.",
                    unsure: false,
                },
                Line {
                    fr: "Merci ! Cette fois, serre comme pour ta mère.",
                    en: "Thank you! Now tie it as if it were your mum's.",
                    unsure: false,
                },
                Line {
                    fr: "Il a déménagé tout seul. On le reprend !",
                    en: "It tried to move out alone. We take it back!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::BringsAnAnimal,
            versions: [
                Line {
                    fr: "Il est gentil. Il n'a mordu que le vendeur.",
                    en: "He is friendly. He only bit the man who sold him.",
                    unsure: false,
                },
                Line {
                    fr: "Attache-le bien. Il connaît déjà la route du marché !",
                    en: "Tie him well. He knows the way back to the market!",
                    unsure: false,
                },
                Line {
                    fr: "Ne lui parle pas de la fête. Il ne sait rien.",
                    en: "Do not tell him about the party. He knows nothing.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::AnimalStruggles,
            versions: [
                Line {
                    fr: "Il se débat ! Ralentis, ça le calme !",
                    en: "He is fighting! Slow down, it calms him!",
                    unsure: false,
                },
                Line {
                    fr: "Tiens bon ! Il veut conduire lui aussi !",
                    en: "Hold on! He wants to ride the bike as well!",
                    unsure: false,
                },
                Line {
                    fr: "Doucement ! Il n'aime pas ta façon de rouler.",
                    en: "Gently! He does not like the way you ride.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::AnimalFalls,
            versions: [
                Line {
                    fr: "Le porc est descendu ! Retourne le prendre !",
                    en: "The pig got off! Go back and get him!",
                    unsure: false,
                },
                Line {
                    fr: "Il part sans payer ! Fais demi-tour !",
                    en: "He is leaving and he did not pay! Turn around!",
                    unsure: false,
                },
                Line {
                    fr: "Mon porc ! La fête est sur la route !",
                    en: "My pig! The party is lying on the road!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::AnimalPickedUp,
            versions: [
                Line {
                    fr: "Le voilà. Il voulait juste se dégourdir les pattes.",
                    en: "Here he is. He just wanted to stretch his legs.",
                    unsure: false,
                },
                Line {
                    fr: "Remonte, monsieur. La promenade est finie.",
                    en: "Back on the bike, sir. The walk is over.",
                    unsure: false,
                },
                Line {
                    fr: "Il est plus lourd qu'avant, ou c'est moi ?",
                    en: "Is he heavier than before, or is it me?",
                    unsure: false,
                },
            ],
        },
    ],
};
