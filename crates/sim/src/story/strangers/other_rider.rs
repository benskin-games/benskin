//! What another moto-taxi rider says, to the driver or to the client whom both want.

use super::{Speaker, Stranger};
use crate::story::{Joke, Line, Moment};

pub(super) const OTHER_RIDER: Stranger = Stranger {
    who: Speaker::OtherRider,
    habit: "Remembers how the driver treats the others, and says it with a smile.",
    jokes: &[
        Joke {
            moment: Moment::TakesTheClient,
            versions: [
                Line {
                    fr: "Premier arrivé, premier payé. C'est la loi du carrefour.",
                    en: "First to stop, first to get paid. Crossroads law.",
                    unsure: false,
                },
                Line {
                    fr: "Tu freinais encore, moi je comptais déjà la monnaie.",
                    en: "You were still braking. I was counting the change.",
                    unsure: false,
                },
                Line {
                    fr: "Le client a levé la main, pas toi. Dors bien, mon frère.",
                    en: "He raised his hand, not you. Sleep well, my brother.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::TakesTheClient,
            versions: [
                Line {
                    fr: "Ne pleure pas, il y en a un autre au prochain manguier.",
                    en: "Don't cry, another one grows under the next mango tree.",
                    unsure: false,
                },
                Line {
                    fr: "Je te laisse le suivant. C'est mon côté généreux.",
                    en: "You can have the next one. That is my generous side.",
                    unsure: false,
                },
                Line {
                    fr: "Regarde bien : c'est comme ça qu'on se gare.",
                    en: "Watch closely: this is how you park.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Undercuts,
            versions: [
                Line {
                    fr: "Avec moi c'est moins cher, et la blague est gratuite.",
                    en: "I am cheaper, and the jokes are free.",
                    unsure: false,
                },
                Line {
                    fr: "Son prix a pris l'avion. Le mien marche à pied.",
                    en: "His price took a plane. Mine still walks.",
                    unsure: false,
                },
                Line {
                    fr: "Moi, je fais un prix d'ami. Soyons amis tout de suite.",
                    en: "I have a price for friends. Let's be friends right now.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Undercuts,
            versions: [
                Line {
                    fr: "Moins cher que lui ! Combien il demande, au fait ?",
                    en: "Cheaper than him! How much does he ask, by the way?",
                    unsure: false,
                },
                Line {
                    fr: "Montez chez moi : le siège est vieux, le prix aussi.",
                    en: "Hop on: the seat is old, and so is the price.",
                    unsure: false,
                },
                Line {
                    fr: "À ce prix, c'est presque vous qui me volez.",
                    en: "At this price, you are nearly robbing me.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Slanders,
            versions: [
                Line {
                    fr: "Ses freins sont morts. On les enterre samedi.",
                    en: "His brakes are dead. The funeral is on Saturday.",
                    unsure: false,
                },
                Line {
                    fr: "Lui, il freine avec ses sandales.",
                    en: "That one? He brakes with his sandals.",
                    unsure: false,
                },
                Line {
                    fr: "Sa moto s'arrête seulement quand elle est fatiguée.",
                    en: "His bike only stops when it feels tired.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Slanders,
            versions: [
                Line {
                    fr: "Avec lui, même les trous prennent peur.",
                    en: "With him, even the potholes get scared.",
                    unsure: false,
                },
                Line {
                    fr: "Sa moto tousse. Prenez au moins un foulard.",
                    en: "His bike has a cough. Take a scarf at least.",
                    unsure: false,
                },
                Line {
                    fr: "Il connaît la route. C'est la route qui l'évite.",
                    en: "He knows the road. It is the road that avoids him.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::QueueJumped,
            versions: [
                Line {
                    fr: "La queue commence derrière, là où il y a la poussière.",
                    en: "The queue starts back there, where the dust is.",
                    unsure: false,
                },
                Line {
                    fr: "On est en rang ici, même la chèvre a compris.",
                    en: "We stand in line here. Even the goat got it.",
                    unsure: false,
                },
                Line {
                    fr: "Tu es pressé ? Nous, on est ici pour le paysage.",
                    en: "In a hurry? We only came here for the view.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::QueueJumped,
            versions: [
                Line {
                    fr: "Mon frère, j'attends depuis que ce mur est neuf.",
                    en: "Brother, I was here when that wall was new.",
                    unsure: false,
                },
                Line {
                    fr: "Recule un peu. Ma patience est déjà au point mort.",
                    en: "Back up a bit. My patience is already in neutral.",
                    unsure: false,
                },
                Line {
                    fr: "Doubler en route, oui. Doubler dans la queue, non.",
                    en: "Overtake on the road, yes. In the queue, no.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::GreetsColleague,
            versions: [
                Line {
                    fr: "Voilà un vrai collègue ! La route te salue.",
                    en: "Now that is a colleague! The road says hello.",
                    unsure: false,
                },
                Line {
                    fr: "Toi, si tu tombes en panne, je pousse avec toi.",
                    en: "If you ever break down, I will push with you.",
                    unsure: false,
                },
                Line {
                    fr: "Chef ! Ta place à l'ombre est gardée.",
                    en: "Boss! We are keeping your spot in the shade.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::GreetsColleague,
            versions: [
                Line {
                    fr: "Klaxonne quand tu passes, ça fait plaisir.",
                    en: "Honk when you pass. It makes my day.",
                    unsure: false,
                },
                Line {
                    fr: "Le seul qui freine pour les autres. Respect.",
                    en: "The only one who brakes for others. Respect.",
                    unsure: false,
                },
                Line {
                    fr: "Ma mère demande de tes nouvelles. Moi aussi.",
                    en: "My mother asks how you are. So do I.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::InsultsRival,
            versions: [
                Line {
                    fr: "Tiens, le voleur de clients fait son marché.",
                    en: "Look, the client thief is out shopping.",
                    unsure: false,
                },
                Line {
                    fr: "Cachez vos clients, il arrive !",
                    en: "Hide your clients, here he comes!",
                    unsure: false,
                },
                Line {
                    fr: "Même ton rétroviseur a honte de te regarder.",
                    en: "Even your mirror is ashamed to look at you.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::InsultsRival,
            versions: [
                Line {
                    fr: "Roule, roule. La panne n'oublie personne.",
                    en: "Ride on, ride on. Breakdowns forget nobody.",
                    unsure: false,
                },
                Line {
                    fr: "Ta moto est propre. C'est bien la seule.",
                    en: "Your bike is clean. That makes one of you.",
                    unsure: false,
                },
                Line {
                    fr: "Le jour où tu pousses, moi je regarde assis.",
                    en: "The day you have to push, I will watch from a chair.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::WarnsOfCheck,
            versions: [
                Line {
                    fr: "Doucement devant ! Ça contrôle les papiers.",
                    en: "Easy up ahead! They are checking papers.",
                    unsure: false,
                },
                Line {
                    fr: "Contrôle devant. Range ta fierté, sors tes papiers.",
                    en: "Check ahead. Hide your pride, show your papers.",
                    unsure: false,
                },
                Line {
                    fr: "Il y a des uniformes devant. Regarde-les bien.",
                    en: "Uniforms ahead. Take a good look at them.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::WarnsOfCheck,
            versions: [
                Line {
                    fr: "Si tu connais un autre chemin, c'est le moment.",
                    en: "If you know another way, now is the time.",
                    unsure: false,
                },
                Line {
                    fr: "Devant, on siffle, et ce n'est pas un match.",
                    en: "Whistles ahead, and it is not a football match.",
                    unsure: false,
                },
                Line {
                    fr: "Prends ton air innocent, tu vas en avoir besoin.",
                    en: "Put on your innocent face. You will need it soon.",
                    unsure: false,
                },
            ],
        },
    ],
};
