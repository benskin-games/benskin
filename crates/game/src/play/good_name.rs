//! What clients see and hear before they get on: how clean the bike is, and how the driver rode with
//! the last ones. The rule is in `benskin_sim::standards`.

use benskin_sim::{
    comfort::Mood,
    standards::{Bonus, Quarter, Record},
    tariffs::Income,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::Bike,
    seeds::{Behaviour, Seeds},
    soiled::Soiled,
    weather::DaysBefore,
};

/// What the last clients say about the driver.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Driving(pub Record);

impl Driving {
    /// A client gets off, and tells others how it was.
    pub(crate) fn ends(&mut self, mood: Mood) {
        self.0.ends(mood);
    }
}

/// Everything that a client of a rich quarter looks at.
#[derive(SystemParam)]
pub(crate) struct Looks<'w, 's> {
    driving: Option<Res<'w, Driving>>,
    bike: Query<'w, 's, &'static Soiled, With<Bike>>,
    seeds: Option<Res<'w, Seeds>>,
    days: Option<Res<'w, DaysBefore>>,
}

impl Looks<'_, '_> {
    /// What a client of this quarter adds now.
    pub(crate) fn bonus(&self, quarter: Option<Quarter>, hour: f32, income: &Income) -> Bonus {
        let Some(quarter) = quarter else { return Bonus::default() };
        let seeds = self.seeds.as_deref().copied().unwrap_or_default();
        let day = self.days.as_deref().map_or(0, |days| days.0);
        let busy = quarter.busy(seeds.of(Behaviour::BusyQuarters), day);
        let mud = self.bike.iter().next().map_or(0.0, |mud| mud.0.amount());
        let record = self.driving.as_deref().map(|it| it.0).unwrap_or_default();
        Bonus::of(quarter, quarter.demand(hour, busy), mud, record, income)
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{dirt::Dirt, soil::Soil, standards::Lacks, tariffs::Tariffs};
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// What a client in front of an office adds at ten in the morning.
    fn adds(mud: f32, moods: &[Mood]) -> Bonus {
        let mut world = World::new();
        let mut driving = Driving::default();
        moods.iter().for_each(|&mood| driving.ends(mood));
        world.insert_resource(driving);
        world.spawn((Bike, Soiled(Dirt::of(Soil::RedClay, mud))));
        let look = |looks: Looks| {
            looks.bonus(Some(Quarter::Offices), 10.0, &Tariffs::shipped().unwrap().income)
        };
        world.run_system_once(look).unwrap()
    }

    #[test]
    fn mud_on_the_bike_and_unhappy_clients_take_the_bonus_away() {
        let clean = adds(0.0, &[Mood::Calm; 5]);
        assert!(clean.share > 0.0 && clean.lacks.is_none(), "{clean:?}");
        assert!(adds(0.0, &[]).share < clean.share);
        let dirty = adds(0.8, &[Mood::Calm; 5]);
        assert_eq!((dirty.share, dirty.lacks), (0.0, Some(Lacks::CleanBike)));
        let feared = adds(0.0, &[Mood::WantsOff; 6]);
        assert_eq!((feared.share, feared.lacks), (0.0, Some(Lacks::GoodRecord)));
    }

    #[test]
    fn elsewhere_nobody_looks() {
        let mut world = World::new();
        let look = |looks: Looks| looks.bonus(None, 10.0, &Tariffs::shipped().unwrap().income);
        assert_eq!(world.run_system_once(look).unwrap(), Bonus::default());
    }
}
