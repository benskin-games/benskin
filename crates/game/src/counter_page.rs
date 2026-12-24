//! What the player sees at the counter of the repair shop: the repair of the broken parts, one card
//! for each thing that it sells, and two ways to pay. It stops the ride. `counter.rs` takes the
//! money.

use benskin_sim::{
    parts::{Broken, Part},
    shop::Item,
    story::Language,
    wallet::Pays,
};
use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use crate::{
    bike::{Bike, Fitted},
    counter::{Goods, Order},
    money_plate::number,
    parts::Damage,
    purse::Purse,
    runaway::Prices,
    settings::{Spoken, beside},
    settings_page::{
        Page, Press, SMALL, TEXT_FONT, TITLE, TITLE_FONT, button_node, in_language, side,
    },
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const BODY: f32 = 24.0;
/// From one card to the next, and from one line to the next.
const APART: f32 = 8.0;
const EDGE: f32 = 3.0;
/// High enough for a thumb and two lines of words.
const BUTTON: f32 = 56.0;
/// The widest that the lines become on a large screen.
const WIDEST: f32 = 900.0;
/// The highest that the cards become, so that they stay cards.
const HIGHEST: f32 = 340.0;
/// A screen as narrow as a phone held upright has its cards below each other.
const NARROW: f32 = 500.0;
/// A lower screen has no room for pictures.
const LOW: f32 = 360.0;
/// How much of its colour something keeps when the player cannot choose or pay it.
const FADED: f32 = 0.35;

/// What the player chose at the counter, and which way to pay has the light edge.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chosen {
    /// What they look at.
    pub goods: Goods,
    /// What Enter pays with.
    pub pays: Pays,
}

impl Default for Chosen {
    fn default() -> Self {
        Self { goods: Goods::Repair, pays: Pays::Cash }
    }
}

/// What the bike is like, the money and the prices: all that the counter needs to know.
#[derive(SystemParam)]
struct Account<'w, 's> {
    bike: Query<'w, 's, (&'static Damage, &'static Fitted), With<Bike>>,
    purse: Res<'w, Purse>,
    prices: Res<'w, Prices>,
}

impl Account<'_, '_> {
    fn bike(&self) -> (Broken, Fitted) {
        self.bike.single().map_or_else(|_| default(), |(damage, fitted)| (damage.0, *fitted))
    }

    /// Whether the bike has it already, or needs no repair.
    fn is_done(&self, goods: Goods) -> bool {
        let (broken, fitted) = self.bike();
        match goods {
            Goods::Repair => broken.is_empty(),
            Goods::Object(item) => fitted.0.has(item),
        }
    }

    /// The whole price, in FCFA.
    fn price(&self, goods: Goods) -> i64 {
        let tariffs = &self.prices.0;
        match goods {
            Goods::Repair => self.bike().0.price(&tariffs.repairs),
            Goods::Object(item) => item.price(&tariffs.shop),
        }
    }

    /// What the player would pay now, or `None` when they cannot.
    fn price_now(&self, goods: Goods, pays: Pays) -> Option<i64> {
        let (broken, fitted) = self.bike();
        Order { goods, pays }.price_now(broken, fitted.0, self.purse.wallet(), &self.prices.0)
    }
}

/// The hands of the player at the counter.
#[derive(SystemParam)]
pub(crate) struct Till<'w, 's> {
    chosen: ResMut<'w, Chosen>,
    account: Account<'w, 's>,
    orders: MessageWriter<'w, Order>,
}

impl Till<'_, '_> {
    /// Starts with what the bike needs most.
    pub(crate) fn open(&mut self) {
        let wanted = |goods: &Goods| goods.is_for_sale() && !self.account.is_done(*goods);
        let goods = Goods::ALL.into_iter().find(wanted).unwrap_or(Goods::Object(Item::Umbrella));
        self.choose(goods);
    }

    /// Looks at `goods`, and marks the cash unless only the phone can pay for them.
    pub(crate) fn choose(&mut self, goods: Goods) {
        let can = |pays| self.account.price_now(goods, pays).is_some();
        let pays = if !can(Pays::Cash) && can(Pays::Phone) { Pays::Phone } else { Pays::Cash };
        self.chosen.set_if_neq(Chosen { goods, pays });
    }

    /// Goes to the next card, or to the one before it.
    pub(crate) fn turn(&mut self, forward: bool) {
        let is_shown = |goods: &Goods| *goods != Goods::Repair || !self.account.is_done(*goods);
        let shown: Vec<_> = Goods::ALL.into_iter().filter(is_shown).collect();
        self.choose(beside(&shown, self.chosen.goods, forward));
    }

    pub(crate) fn pay_the_other_way(&mut self) {
        self.chosen.pays = beside(&[Pays::Cash, Pays::Phone], self.chosen.pays, true);
    }

    pub(crate) fn pay_as_marked(&mut self) {
        self.pay(self.chosen.pays);
    }

    pub(crate) fn pay(&mut self, pays: Pays) {
        self.orders.write(Order { goods: self.chosen.goods, pays });
    }
}

/// The whole counter.
#[derive(Component)]
struct Screen;
/// The line of the repair, or the card of a thing.
#[derive(Component)]
struct Card(Goods);
/// The tick on something that the bike has.
#[derive(Component)]
struct Tick(Goods);
/// Where the picture of a thing stands.
#[derive(Component)]
struct Shelf;
/// What holds the cards.
#[derive(Component)]
struct Cards;

/// The words of the counter.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Title,
    Money,
    Name(Goods),
    Price(Goods),
    Effect(Item),
    Pay(Pays),
    Holds(Pays),
    Leave,
}

fn fcfa(amount: i64) -> String {
    format!("{}\u{a0}FCFA", number(amount))
}

fn part_name(part: Part, language: Language) -> &'static str {
    let (french, english) = match part {
        Part::Headlamp => ("phare", "headlamp"),
        Part::Wheel => ("roue", "wheel"),
        Part::Mudguard => ("garde-boue", "mudguard"),
        Part::Seat => ("selle", "seat"),
        Part::Mirror => ("rétroviseur", "mirror"),
    };
    in_language(language, french, english)
}

impl Says {
    fn words(self, language: Language, chosen: Chosen, account: &Account) -> String {
        let (french, english) = match self {
            Self::Title => ("Comptoir du garage", "Repair shop counter"),
            Self::Money => return fcfa(account.purse.wallet().total()),
            Self::Name(Goods::Repair) => {
                let parts: Vec<_> =
                    account.bike().0.parts().map(|part| part_name(part, language)).collect();
                let repair = in_language(language, "Réparer\u{a0}: ", "Repair: ");
                return repair.to_owned() + &parts.join(", ");
            }
            Self::Name(Goods::Object(item)) => match item {
                Item::Umbrella => ("Parapluie", "Umbrella"),
                Item::Padlock => ("Cadenas", "Padlock"),
                Item::Finish => ("Finition de luxe", "Luxury finish"),
            },
            Self::Price(goods) if account.is_done(goods) => ("Déjà acheté", "Already bought"),
            Self::Price(goods) if !goods.is_for_sale() => ("Bientôt", "Soon"),
            Self::Price(goods) => return fcfa(account.price(goods)),
            Self::Effect(Item::Umbrella) => {
                ("Abrite le client. Moins stable à vitesse.", "Shelters clients. Less stable fast.")
            }
            Self::Effect(Item::Padlock) => {
                ("Protégera la moto garée.", "Will protect the parked bike.")
            }
            Self::Effect(Item::Finish) => {
                ("Selle rouge et petites lampes.", "A red seat and small lights.")
            }
            Self::Pay(Pays::Phone) => ("Payer par téléphone", "Pay by phone"),
            Self::Pay(_) => ("Payer en espèces", "Pay in cash"),
            Self::Holds(pays) => {
                // Not enough for every broken part: the player reads what they would pay.
                let now = account.price_now(chosen.goods, pays);
                if let Some(now) = now.filter(|&now| now < account.price(chosen.goods)) {
                    let repairs = in_language(language, "Répare pour ", "Repairs for ");
                    return repairs.to_owned() + &fcfa(now);
                }
                let wallet = account.purse.wallet();
                let (held, french, english) = match pays {
                    Pays::Phone => (wallet.mobile, " au téléphone", " on the phone"),
                    _ => (wallet.cash, " en poche", " in pocket"),
                };
                return fcfa(held) + in_language(language, french, english);
            }
            Self::Leave => ("Partir", "Leave"),
        };
        in_language(language, french, english).into()
    }
}

/// Shows the counter of the repair shop.
pub struct CounterPagePlugin;

impl Plugin for CounterPagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (open_and_close, (fit, mark, write).run_if(any_with_component::<Screen>)).chain(),
        );
    }
}

fn open_and_close(
    commands: Commands,
    assets: Res<AssetServer>,
    page: Res<Page>,
    screens: Query<Entity, With<Screen>>,
) {
    match (page.shows_counter(), screens.single()) {
        (true, Err(_)) => build(commands, &assets),
        (false, Ok(screen)) => close(commands, screen),
        _ => {}
    }
}

fn close(mut commands: Commands, screen: Entity) {
    commands.entity(screen).despawn();
}

fn build(mut commands: Commands, assets: &AssetServer) {
    let words = |says, size, color| {
        let is_strong = size > SMALL || matches!(says, Says::Pay(_));
        let file = if is_strong { TITLE_FONT } else { TEXT_FONT };
        let font =
            TextFont { font: assets.load(file).into(), font_size: FontSize::Px(size), ..default() };
        (says, Text::default(), font, TextColor(color))
    };
    let line = || Node {
        width: percent(100),
        max_width: px(WIDEST),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(APART),
        ..default()
    };
    let framed = |node: Node| {
        let node =
            Node { border: UiRect::all(px(EDGE)), border_radius: BorderRadius::all(px(8)), ..node };
        (node, BorderColor::all(Color::NONE), BackgroundColor(CREAM.with_alpha(0.05)))
    };

    let screen = commands
        .spawn((
            Screen,
            Name::new("Counter"),
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(APART),
                ..default()
            },
            BackgroundColor(CHARCOAL),
            GlobalZIndex(1),
        ))
        .id();

    commands.spawn((ChildOf(screen), line())).with_children(|top| {
        top.spawn(words(Says::Title, TITLE, RIPE_PLANTAIN));
        let coin = Node { width: px(24), height: px(24), ..default() };
        let money = Node {
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: px(APART),
            ..default()
        };
        top.spawn((
            money,
            children![
                (coin, ImageNode::new(assets.load("icons/money.png"))),
                (words(Says::Money, BODY, CREAM), TextLayout::no_wrap()),
            ],
        ));
    });

    let repair =
        Node { min_height: px(BUTTON - APART), padding: UiRect::axes(px(10), px(0)), ..line() };
    commands.spawn((
        Card(Goods::Repair),
        Press::Choose(Goods::Repair),
        ChildOf(screen),
        framed(repair),
        children![
            (
                Node { flex_shrink: 1.0, min_width: px(0), ..default() },
                children![words(Says::Name(Goods::Repair), SMALL, CREAM)],
            ),
            (words(Says::Price(Goods::Repair), BODY, RIPE_PLANTAIN), TextLayout::no_wrap()),
        ],
    ));

    let cards = commands
        .spawn((
            Cards,
            ChildOf(screen),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_height: px(0),
                align_items: AlignItems::Stretch,
                row_gap: px(APART),
                ..line()
            },
        ))
        .id();
    for item in Item::ALL {
        build_card(&mut commands, assets, cards, item, &words, &framed);
    }

    commands
        .spawn((ChildOf(screen), Node { flex_wrap: FlexWrap::Wrap, row_gap: px(APART), ..line() }))
        .with_children(|bottom| {
            for pays in [Pays::Cash, Pays::Phone] {
                bottom.spawn((
                    Press::Pay(pays),
                    Node {
                        height: px(BUTTON),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(px(EDGE)),
                        padding: UiRect::axes(px(6), px(0)),
                        ..button_node(auto())
                    },
                    BorderColor::all(Color::NONE),
                    BackgroundColor(RIPE_PLANTAIN),
                    children![
                        (words(Says::Pay(pays), SMALL, CHARCOAL), TextLayout::no_wrap()),
                        (words(Says::Holds(pays), SMALL, CHARCOAL), TextLayout::no_wrap()),
                    ],
                ));
            }
            bottom.spawn((
                Press::Close,
                Node { height: px(BUTTON), ..button_node(px(104)) },
                BackgroundColor(CREAM.with_alpha(0.2)),
                children![words(Says::Leave, BODY, CREAM)],
            ));
        });
}

fn build_card<W: Bundle, F: Bundle>(
    commands: &mut Commands,
    assets: &AssetServer,
    cards: Entity,
    item: Item,
    words: &impl Fn(Says, f32, Color) -> W,
    framed: &impl Fn(Node) -> F,
) {
    let goods = Goods::Object(item);
    let picture = match item {
        Item::Umbrella => "icons/umbrella.png",
        Item::Padlock => "icons/padlock.png",
        Item::Finish => "icons/finish.png",
    };
    let card = Node {
        // The three cards share the room, whatever their words need.
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        min_height: px(0),
        max_height: px(HIGHEST),
        flex_direction: FlexDirection::Column,
        overflow: Overflow::clip(),
        ..default()
    };
    // The picture takes the height that the words leave.
    let shelf = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        overflow: Overflow::clip(),
        ..default()
    };
    // It takes no part in the layout, or the picture would ask for its own height.
    let frame = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let tick = Node {
        position_type: PositionType::Absolute,
        top: px(4),
        right: px(4),
        width: px(28),
        height: px(28),
        ..default()
    };
    let texts = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        padding: UiRect::axes(px(6), px(2)),
        ..default()
    };
    commands
        .spawn((Card(goods), Press::Choose(goods), ChildOf(cards), framed(card)))
        .with_children(|card| {
            card.spawn((
                Shelf,
                shelf,
                BackgroundColor(CREAM),
                children![(
                    frame,
                    children![(
                        ImageNode::new(assets.load(picture)),
                        Node { height: percent(100), ..default() },
                    )],
                )],
            ));
            card.spawn((
                texts,
                children![
                    words(Says::Name(goods), BODY, CREAM),
                    words(Says::Price(goods), SMALL, RIPE_PLANTAIN),
                    words(Says::Effect(item), SMALL, CREAM),
                ],
            ));
            card.spawn((
                Tick(goods),
                tick,
                ImageNode::new(assets.load("icons/check.png")),
                BackgroundColor(CHARCOAL),
                Visibility::Hidden,
            ));
        });
}

type IsShelf = (With<Shelf>, Without<Cards>, Without<Screen>);

/// Fills the screen, away from a notch, with the cards below each other on a narrow one.
fn fit(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    screen: Single<(&mut Node, Ref<Screen>)>,
    mut cards: Single<&mut Node, (With<Cards>, Without<Screen>)>,
    mut shelves: Query<&mut Node, IsShelf>,
) {
    let (mut node, new) = screen.into_inner();
    if window.is_changed() || new.is_added() {
        node.width = px(window.width());
        node.height = px(window.height());
        node.padding = UiRect::axes(px(side(window.width())), px(APART));
        let is_narrow = window.width() < NARROW;
        cards.flex_direction = if is_narrow { FlexDirection::Column } else { FlexDirection::Row };
        for mut shelf in &mut shelves {
            shelf.display = if window.height() < LOW { Display::None } else { Display::Flex };
        }
    }
}

/// Marks what the player chose, what the bike has and what the money can pay.
fn mark(
    chosen: Res<Chosen>,
    account: Account,
    mut cards: Query<(&Card, &mut BorderColor, &mut Node)>,
    mut buttons: Query<(&Press, &mut BorderColor, &mut BackgroundColor), Without<Card>>,
    mut ticks: Query<(&Tick, &mut Visibility)>,
    mut words: Query<(&Says, &mut TextColor)>,
) {
    for (card, mut border, mut node) in &mut cards {
        let color = if card.0 == chosen.goods { RIPE_PLANTAIN } else { CREAM.with_alpha(0.15) };
        border.set_if_neq(BorderColor::all(color));
        // A whole bike needs no line for its repair.
        let is_gone = card.0 == Goods::Repair && account.is_done(card.0);
        let display = if is_gone { Display::None } else { Display::Flex };
        if node.display != display {
            node.display = display;
        }
    }
    for (press, mut border, mut color) in &mut buttons {
        if let Press::Pay(pays) = *press {
            let can = account.price_now(chosen.goods, pays).is_some();
            let edge = if chosen.pays == pays { CREAM } else { Color::NONE };
            border.set_if_neq(BorderColor::all(edge));
            let shown = RIPE_PLANTAIN.with_alpha(if can { 1.0 } else { FADED });
            color.set_if_neq(BackgroundColor(shown));
        }
    }
    for (says, mut color) in &mut words {
        if let Says::Price(goods) = *says {
            let shown = if goods == chosen.goods { RIPE_PLANTAIN } else { CREAM.with_alpha(0.7) };
            color.set_if_neq(TextColor(shown));
        }
    }
    for (tick, mut visibility) in &mut ticks {
        let has = account.is_done(tick.0);
        visibility.set_if_neq(if has { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn write(
    spoken: Res<Spoken>,
    chosen: Res<Chosen>,
    account: Account,
    mut texts: Query<(&Says, &mut Text)>,
) {
    for (says, mut text) in &mut texts {
        let words = says.words(spoken.0, *chosen, &account);
        if text.0 != words {
            text.0 = words;
        }
    }
}
