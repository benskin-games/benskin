//! What the owner of a yard, a passage or a veranda shouts at a driver who rides through it. The
//! rule of their patience is in [`shortcut`](crate::shortcut).

use super::{Speaker, Stranger};
use crate::story::{Joke, Line, Moment};

pub(super) const OWNER: Stranger = Stranger {
    who: Speaker::Owner,
    habit: "Treats the yard like a palace, and the driver like a guest who never leaves.",
    jokes: &[
        Joke {
            moment: Moment::Trespasses,
            versions: [
                Line {
                    fr: "Hé ! C'est ma cour, pas la route nationale !",
                    en: "Hey! This is my yard, not the highway!",
                    unsure: false,
                },
                Line {
                    fr: "Le goudron est dehors, mon ami !",
                    en: "The road is out there, my friend!",
                    unsure: false,
                },
                Line {
                    fr: "Tu livres quoi ? Moi, je n'ai rien commandé !",
                    en: "What are you delivering? I never ordered a bike!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Trespasses,
            versions: [
                Line {
                    fr: "Essuie au moins tes pneus avant d'entrer !",
                    en: "At least wipe your tyres before you come in!",
                    unsure: false,
                },
                Line {
                    fr: "Même mes poules frappent avant d'entrer !",
                    en: "Even my hens knock before they come in!",
                    unsure: false,
                },
                Line {
                    fr: "Attends ! Je n'ai pas encore balayé pour toi !",
                    en: "Wait! I have not even swept the floor for you!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::KnocksOver,
            versions: [
                Line {
                    fr: "Ça, tu vas le payer. Et avec le sourire !",
                    en: "You will pay for that. And do it with a smile!",
                    unsure: false,
                },
                Line {
                    fr: "C'était mon cadeau de mariage ! Tu paies !",
                    en: "That was my wedding gift! You pay for it!",
                    unsure: false,
                },
                Line {
                    fr: "Ça a survécu à mes enfants, mais pas à toi !",
                    en: "It survived my children, but not you!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::KnocksOver,
            versions: [
                Line {
                    fr: "Qui casse achète ! Félicitations, c'est à toi.",
                    en: "You break it, you buy it! Enjoy it, it is yours.",
                    unsure: false,
                },
                Line {
                    fr: "Le voisin a tout vu. Il a même fait l'addition !",
                    en: "My neighbour saw it all. He even did the sums!",
                    unsure: false,
                },
                Line {
                    fr: "Tu paies d'abord, tu pleures après !",
                    en: "You pay first, and you cry after!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::LastWarning,
            versions: [
                Line {
                    fr: "Encore un passage, et la cour ferme !",
                    en: "One more ride through, and this yard is shut!",
                    unsure: false,
                },
                Line {
                    fr: "Je le dis une fois : la prochaine, je ferme !",
                    en: "I say it just once: next time, I close the way!",
                    unsure: false,
                },
                Line {
                    fr: "La prochaine fois, tu trouves ma cour fermée !",
                    en: "Next time, you find my yard closed!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::LastWarning,
            versions: [
                Line {
                    fr: "Tu passes plus que ma famille ! Bientôt, je ferme.",
                    en: "You visit more than my family! Soon I shut the yard.",
                    unsure: false,
                },
                Line {
                    fr: "Dernier passage ! Après, même toi, tu restes dehors.",
                    en: "Last time! After this, even you stay out.",
                    unsure: false,
                },
                Line {
                    fr: "Ma patience est finie. Encore une fois, je ferme !",
                    en: "My patience is over. Once more, and I close!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::WayClosed,
            versions: [
                Line {
                    fr: "C'est fermé ! Même le vent demande la permission.",
                    en: "Closed! Even the wind has to ask me first.",
                    unsure: false,
                },
                Line {
                    fr: "La route est belle aujourd'hui. Va la voir !",
                    en: "The road is lovely today. Go and see it!",
                    unsure: false,
                },
                Line {
                    fr: "Cherche un autre chemin. Ici, on se repose de toi.",
                    en: "Find another way. We rest from you in here.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::WayClosed,
            versions: [
                Line {
                    fr: "On ne passe plus. On admire de loin.",
                    en: "No way through. You may look at it from there.",
                    unsure: false,
                },
                Line {
                    fr: "Fermé ! Reviens quand j'aurai oublié ta moto.",
                    en: "Closed! Come back when I forget your bike.",
                    unsure: false,
                },
                Line {
                    fr: "Ma cour est en congé. Fais le tour !",
                    en: "My yard is on holiday. Go around it!",
                    unsure: false,
                },
            ],
        },
    ],
};
