//! What Mami Ngo says.

use super::{Joke, Line, Moment, Passenger};

pub(super) const MAMI_NGO: Passenger = Passenger {
    name: "Mami Ngo",
    habit: "Greets strangers as if they were relatives.",
    jokes: &[
        Joke {
            moment: Moment::Boarding,
            versions: [
                Line {
                    fr: "Ah, c'est toi ! Ton père vendait du poisson ici.",
                    en: "Ah, it's you! Your father sold fish right here.",
                    unsure: false,
                },
                Line {
                    fr: "Aide-moi à monter, mon fils, on est de la famille noor.",
                    en: "Help me up, my son — we're family, you know!",
                    unsure: false,
                },
                Line {
                    fr: "Tu ne sais pas mais je t'ai vu naître hein !",
                    en: "You don't know it, but I saw you born, hey!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Traffic,
            versions: [
                Line {
                    fr: "Look, c'est la sœur de ta voisine, non ?",
                    en: "Look, that's your neighbor's sister, no?",
                    unsure: false,
                },
                Line {
                    fr: "Bonjour madame ! ... Tu ne la connais pas ?",
                    en: "Hello madam! ... You don't know her?",
                    unsure: false,
                },
                Line {
                    fr: "Tout Big Wata me doit un bonjour.",
                    en: "All of Big Wata owes me a hello.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bump,
            versions: [
                Line {
                    fr: "Doucement ! J'ai connu ton père avant ta moto.",
                    en: "Easy! I knew your father before this bike.",
                    unsure: false,
                },
                Line {
                    fr: "Ce trou-là, je le connais depuis longtemps.",
                    en: "That hole there and I go way back, I tell you.",
                    unsure: false,
                },
                Line {
                    fr: "Ma fille habite juste après ce trou.",
                    en: "My daughter lives just past that hole.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Paying,
            versions: [
                Line {
                    fr: "L'argent, c'est pour ta maman, pas pour toi.",
                    en: "This money is for your mother, not you.",
                    unsure: false,
                },
                Line {
                    fr: "Prends, et salue ta femme de ma part.",
                    en: "Take it, and greet your wife for me.",
                    unsure: false,
                },
                Line {
                    fr: "Je paie avec les nouvelles de la maison.",
                    en: "I pay you with news from home.",
                    unsure: false,
                },
            ],
        },
    ],
};
