//! What Sandra says.

use super::{Joke, Line, Moment, Passenger};

pub(super) const SANDRA: Passenger = Passenger {
    name: "Sandra",
    habit: "Says she is late even when she is early.",
    jokes: &[
        Joke {
            moment: Moment::Boarding,
            versions: [
                Line {
                    fr: "Vite, je suis déjà en retard !",
                    en: "Quick, I'm late already!",
                    unsure: false,
                },
                Line {
                    fr: "Vas-y, vas-y, je te raconte après !",
                    en: "Go, go, I'll tell you after!",
                    unsure: false,
                },
                Line {
                    fr: "L'heure, c'est une opinion.",
                    en: "Time is just an opinion.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Traffic,
            versions: [
                Line {
                    fr: "Même à l'arrêt, je suis déjà en retard !",
                    en: "Even stopped, I'm late already!",
                    unsure: false,
                },
                Line {
                    fr: "Mon boss m'attend depuis hier, hein !",
                    en: "My boss has waited since yesterday, hey!",
                    unsure: false,
                },
                Line {
                    fr: "Klaxonne, ça fait gagner du temps !",
                    en: "Honk, it saves time!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bump,
            versions: [
                Line {
                    fr: "Ce trou-là m'a fait perdre un message !",
                    en: "That hole made me miss a message!",
                    unsure: false,
                },
                Line {
                    fr: "Mon téléphone a sauté plus haut que moi.",
                    en: "My phone jumped higher than me.",
                    unsure: false,
                },
                Line {
                    fr: "Doucement, j'ai une réunion en ligne !",
                    en: "Careful, I have a meeting online!",
                    unsure: false,
                },
            ],
        },
    ],
};
