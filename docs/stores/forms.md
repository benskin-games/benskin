# Age, privacy and AI forms

Draft answers of 2026-12-24 for [#43](https://github.com/benskin-games/benskin/issues/43). A person
checks and signs each form. The answers describe `main` at commit `cfbc45f`.

## What the game contains

Use this table when a form asks a question that this page does not list.

| Subject | In the game |
|---|---|
| Bribery | Yes. A corrupt officer wants a bribe, and the player can pay it |
| Theft | Yes. A thief in uniform takes the cash. Clients flee without paying. A bandit who poses as a client takes the cash, and the picture goes black first |
| Violence | Slapstick. A hard crash throws the driver off the bike, and he gets up after two seconds. Other riders and clients fall too. A bike can knock over anyone on foot, children and mothers with a baby included, and hens and goats. They lie there for some seconds, get up and complain. Cars and other bikes can knock over the driver too. The player can kick an animal away, such as a dog that bites. It rolls over, lies there for some seconds, stands up and runs off. No blood, wound, death or weapon, and no reward for a crash or a kick. Whoever knocks over a person can fall too, breaks parts of the bike, and pays people on the spot or a higher price to the police |
| Alcohol | Bars stand along the street. Nobody drinks |
| Tobacco, drugs, sex, swearing, gambling | None |
| Player contact, accounts, shared content | None |
| Ads, real purchases, random paid items | None |
| AI content | Images, 3D models, textures, texts and most of the code. No AI runs in the game |

These issues change the table: bike theft
([#58](https://github.com/benskin-games/benskin/issues/58)) and photo sharing
([#38](https://github.com/benskin-games/benskin/issues/38)).

## Bribery and theft have no box of their own

Apple's list has no question on crime, bribery or theft. The questions of Google and Steam are visible
only with an account. So the notes for the reviewer say it on every store:

> Benskin is a comedy about moto-taxi drivers, inspired by Cameroon and set in invented towns. It shows police bribery and theft. An officer may ask for a bribe, which the player can pay or avoid. A thief in uniform may take the player's cash. Clients may leave without paying. A bandit who poses as a client may take the cash, and the scene ends before any violence. The officers belong to no real unit. A crash throws riders off their bikes, and a bike can knock over people in the street, children included, and animals. The player can kick away an animal that attacks. All of them get up, without blood or wounds. AI tools made the images, 3D models and texts, and most of the code. No AI runs in the game. It needs no account and no connection.

## Google Play

| Form | Answer | Why |
|---|---|---|
| Privacy policy | The address of the privacy page | Required even without data |
| Data safety: collects or shares data | No | The app has no network permission, so nothing leaves the phone |
| Ads | No | The code has none |
| Sign-in details | Everything is open without an account | |
| Target age | 18 and over only | The game is for adults: bribery, theft, and hits on people, children included. Groups under 13 bring the Families rules |
| Content rating | Answer from the table above | One form gives the ratings of all regions |
| Generative AI policy | Does not apply | It covers apps that create content with AI while they run |

## App Store

| Question | Answer |
|---|---|
| Data collection | No, we do not collect data from this app |
| Parental controls, age checks | None |
| Web access, shared content, social media, chat, location, ads | No |
| Profanity or crude humour | None |
| Horror or fear | None |
| Alcohol, tobacco or drug use or references | Infrequent: the street has bars |
| Medical, sexual or suggestive content | None |
| Cartoon or fantasy violence | Frequent: riders fall off their bikes, people, children included, and animals are knocked over, the player kicks animals away, and all get up |
| Realistic violence, weapons | None |
| Gambling, contests, loot boxes | None |

The game is for players of 18 and older. These answers alone give 13+ in Apple's table, so choose the higher age by
hand. Never soften an answer to get a lower age.

A person can hit children in the game since 2026-12-30. Two rules matter for the review:

- [Guideline 1.1.2](https://developer.apple.com/app-store/review/guidelines/) of Apple refuses realistic pictures of
  people who are killed, maimed, tortured or abused, and content that encourages violence. So nobody is wounded, everyone
  gets up, and no hit earns money or points. A reviewer can still object.
- [PEGI](https://www.pegi.info/what-do-the-labels-mean) names violence towards defenceless characters as a reason for its
  18 label.

## Steam

The [Steam page](steam.md) holds the AI statement and the mature content statement.

## Flathub

Flathub can refuse an app because of how much of it AI made, and it does not accept AI work in the packaging
file. Agents must not open the request. Expect a refusal, and do not count on this store.
See [#50](https://github.com/benskin-games/benskin/issues/50).

## Risks to know before you sign

- **Age in Europe.** PEGI says that games which show alcohol are 16 or 18. Its page does not say
  whether a bar in the background counts. The form gives the answer.
- **Uniforms close to real ones.** `benskin-assets` holds uniforms in the colours of the gendarmerie and of an intervention unit.
  They carry no name or crest. Keep it so: Apple refuses enemies that target only a real government or a real entity.
- **Your name is public.** Google shows the legal name, the country and an email address of a personal account.
- **Trader status in the EU.** Apple and Google ask whether you are a trader. Apple then shows a trader's
  address, phone and email. Only you can answer, with legal advice if you are unsure.

## What the game still needs

- **A link to the privacy page inside the game.** Google and Apple both require it. The settings
  page is the place for it.
- **The final Android name.** The app is still `games.benskin.placeholder`, "Benskin placeholder". The identifier
  can never change after the first upload, so it waits for
  [the name check](https://github.com/benskin-games/benskin/issues/10).

## The privacy page

The text is in `site/privacy.html`, in French and English. A merge puts it at
<https://benskin-games.github.io/benskin/privacy.html>.
Stephane Segning chose the publisher's name, Benskin Games, and the contact address on 2026-12-24. The name must match the store accounts.

What the code does today:

| Version | Leaves the device | Stays on the device |
|---|---|---|
| Android | Nothing: no network permission | Settings, and the streets found on the map |
| The download page | The request for the page, and one to GitHub for the newest version. GitHub logs the IP address | Nothing |
| Computer, from GitHub | A request to GitHub for updates, every six hours | Settings, and the streets found on the map |
| Steam and other stores | Nothing from the game. The updater is off | Settings, and the streets found on the map |

## Sources

Read on 2026-12-23.

- [Google data safety](https://support.google.com/googleplay/android-developer/answer/10787469)
- [Google user data policy](https://support.google.com/googleplay/android-developer/answer/10144311)
- [Google app content](https://support.google.com/googleplay/android-developer/answer/9859455)
- [Google target age](https://support.google.com/googleplay/android-developer/answer/9867159)
- [Google generative AI policy](https://support.google.com/googleplay/android-developer/answer/14094294)
- [Google developer details](https://support.google.com/googleplay/android-developer/answer/13628312)
- [Apple age ratings](https://developer.apple.com/help/app-store-connect/reference/app-information/age-ratings-values-and-definitions/)
- [Apple privacy answers](https://developer.apple.com/help/app-store-connect/manage-app-information/manage-app-privacy/)
- [Apple review guidelines](https://developer.apple.com/app-store/review/guidelines/)
- [Apple trader rules](https://developer.apple.com/help/app-store-connect/manage-compliance-information/manage-european-union-digital-services-act-trader-requirements/)
- [PEGI labels](https://pegi.info/what-do-the-labels-mean)
- [Flathub requirements](https://docs.flathub.org/docs/for-app-authors/requirements)
