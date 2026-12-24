//! What Mme Eboa says.

use super::{Joke, Line, Moment, Passenger};

pub(super) const MME_EBOA: Passenger = Passenger {
    name: "Mme Eboa",
    habit: "Her basket grows with every stop.",
    jokes: &[
        Joke {
            moment: Moment::Boarding,
            versions: [
                Line {
                    fr: "Tu as de la place pour mon panier ?",
                    en: "Do you have room for my basket?",
                    unsure: false,
                },
                Line {
                    fr: "Aide-moi à monter, mon fils, le marché m'attend.",
                    en: "Help me up, my son, the market waits for me.",
                    unsure: false,
                },
                Line {
                    fr: "Je porte trois paniers et une opinion.",
                    en: "I carry three baskets and one opinion.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Street,
            versions: [
                Line {
                    fr: "Tomates fraîches ! Même en kéké, je vends.",
                    en: "Fresh tomatoes! I sell even on a bike.",
                    unsure: true,
                },
                Line {
                    fr: "Le prix du piment a grimpé encore.",
                    en: "The price of pepper climbed again.",
                    unsure: false,
                },
                Line {
                    fr: "Regarde ces poissons, ils sont du matin.",
                    en: "Look at those fish, they're from this morning.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bump,
            versions: [
                Line {
                    fr: "Doucement hein, les œufs voyagent avec nous !",
                    en: "Easy now, the eggs are riding with us!",
                    unsure: false,
                },
                Line {
                    fr: "Un caillou de plus, un œuf de moins.",
                    en: "One more stone, one less egg.",
                    unsure: false,
                },
                Line {
                    fr: "Si ça casse, c'est toi qui achètes.",
                    en: "If it breaks, you're buying it.",
                    unsure: false,
                },
            ],
        },
    ],
};
