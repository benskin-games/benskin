//! What a client who leaves without paying says.

use super::{Speaker, Stranger};
use crate::story::{Joke, Line, Moment};

pub(super) const RUNAWAY: Stranger = Stranger {
    who: Speaker::Runaway,
    habit: "Talks about everything except the fare.",
    jokes: &[
        Joke {
            moment: Moment::LooksAround,
            versions: [
                Line {
                    fr: "Dis, cette ruelle-là, elle sort où ?",
                    en: "Say, that alley there, where does it go?",
                    unsure: false,
                },
                Line {
                    fr: "Tu cours vite, toi ? Je demande comme ça.",
                    en: "Are you a fast runner? No reason, I'm just curious.",
                    unsure: false,
                },
                Line {
                    fr: "J'attache bien mes lacets. Comme ça, pour rien.",
                    en: "I'm tying my laces. It means nothing at all.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Jumps,
            versions: [
                Line {
                    fr: "Merci pour le njoh ! Tu conduis très bien !",
                    en: "Thanks for the free ride! You drive so well!",
                    unsure: true,
                },
                Line {
                    fr: "Je reviens ! Garde-moi la place !",
                    en: "I'll be right back! Keep my seat warm!",
                    unsure: false,
                },
                Line {
                    fr: "Mets ça sur le compte de mon oncle !",
                    en: "Put it on my uncle's account! He'll be delighted!",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Chased,
            versions: [
                Line {
                    fr: "Pourquoi tu me suis ? Je fais mon sport !",
                    en: "Why follow me? I'm out for a jog!",
                    unsure: false,
                },
                Line {
                    fr: "Laisse-moi ! Ton prochain client t'attend !",
                    en: "Let me go! Your next client is waiting!",
                    unsure: false,
                },
                Line {
                    fr: "Je wanda ! Tout ce sport pour une petite course ?",
                    en: "All this running, and just for one fare?",
                    unsure: true,
                },
            ],
        },
        Joke {
            moment: Moment::Caught,
            versions: [
                Line {
                    fr: "Ah, te voilà ! Je te cherchais pour payer.",
                    en: "There you are! I looked everywhere to pay you.",
                    unsure: false,
                },
                Line {
                    fr: "J'ai payé en sueur, non ? Bon, voilà l'argent.",
                    en: "I paid you in sweat, no? Fine, here is the money.",
                    unsure: false,
                },
                Line {
                    fr: "D'accord, tu gagnes. La revanche demain ?",
                    en: "Okay, you win. Same time tomorrow?",
                    unsure: false,
                },
            ],
        },
    ],
};
