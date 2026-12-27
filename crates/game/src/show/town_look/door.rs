//! Where people go into each model.

use benskin_sim::map::BuildingKind;

use super::{Look, hill};

impl Look {
    /// The way through its door: how far each corner is to the right of the middle of the front, and
    /// how far behind the front, in metres. At the last corner nobody sees a person any more. Empty
    /// when nobody can go inside.
    pub(crate) fn door(self) -> &'static [(f32, f32)] {
        let Self::Building(kind, edition) = self else { return &[] };
        // Most doors are behind a veranda, and hide someone 2.5 m behind the front.
        match (kind, edition) {
            (BuildingKind::House, 0) => &[(0.6, 2.5)],
            (BuildingKind::House, 1) => &[(-0.4, 2.5)],
            (BuildingKind::House, 2) => &[(0.0, 2.5)],
            (BuildingKind::House, 3) => &[(-1.65, 2.5)],
            (BuildingKind::House, _) => &[(-1.95, 2.5)],
            // Through the gate and the yard, into the house.
            (BuildingKind::Villa, _) => &[(0.0, 6.5)],
            // Around the crate of fruit. The other shops sell over a counter, or a bench stands in
            // front of their door.
            (BuildingKind::Shop, 0) => &[(1.15, 1.08), (1.8, 1.08), (1.8, 2.5)],
            // Between the counter and the fridge.
            (BuildingKind::Bar, _) => &[(0.4, 4.2)],
            (BuildingKind::LaneHouse, _) => &[(0.45, 2.5)],
            (BuildingKind::PassageHouse, _) => &[(3.15, 2.5)],
            (BuildingKind::BalconyHouse, _) => &[(1.0, 3.0)],
            (BuildingKind::TwoStorey, 0) => &[(1.0, 2.5)],
            (BuildingKind::TwoStorey, 1) => &[(-0.85, 2.5)],
            (BuildingKind::TwoStorey, _) => &[(-1.6, 2.5)],
            (BuildingKind::GlassOffice, _) => &[(0.0, 2.5)],
            // One of the two rooms in the middle: no tap and no washing in front of it.
            (BuildingKind::Rooms, 0) => &[(0.75, 2.6)],
            (BuildingKind::Rooms, _) => &[(1.21, 2.6)],
            // Under the gallery, and through the open door.
            (BuildingKind::CustomsHouse, _) => &[(-1.5, 6.0)],
            // Between the tables, and beside the counter.
            (BuildingKind::DockerBar, _) => &[(1.05, 4.2)],
            // Through the curtain.
            (BuildingKind::BoardHouse, _) => &[(-2.7, 2.5)],
            (BuildingKind::BlockHouse, _) => &[(0.3, 2.5)],
            (BuildingKind::FishersBar, _) => &[(-0.5, 3.2)],
            (BuildingKind::MinistryTower, _) => &[(0.0, 5.0)],
            // The first one has high stairs, and nobody climbs them.
            (BuildingKind::MinistrySlab, 1..) => &[(0.0, 7.8)],
            // Through the gate and the yard.
            (BuildingKind::MinistryOffice, _) => &[(0.0, 10.4)],
            (BuildingKind::CouncilHall, _) => &[(0.0, 6.8)],
            (BuildingKind::EarthHouse, 0) => &[(-0.5, 2.5)],
            (BuildingKind::EarthHouse, _) => &[(0.78, 2.5)],
            // Under the arches.
            (BuildingKind::TradingHouse, _) => &[(0.0, 3.8)],
            // Under the canopy, and through the wide doors that stand open.
            (BuildingKind::Hospital, _) => &[(0.0, 9.0)],
            (BuildingKind::Emergency, _) => &[(-0.55, 10.0)],
            (BuildingKind::HillHouse, _) => hill::door(edition),
            // Through the open gate, past the heap of scrap, into the hut at the back.
            (BuildingKind::Scrapyard, _) => &[(-0.9, 4.7), (-3.3, 5.3), (-3.3, 6.8)],
            // Into the office before the hall.
            (BuildingKind::PowerStation, _) => &[(0.0, 3.5)],
            // Between the two wings of the high door.
            (BuildingKind::Depot, _) => &[(0.0, 4.2)],
            (BuildingKind::BottlingWorks, _) => &[(1.76, 5.4)],
            (BuildingKind::Factory, _) => &[(4.63, 4.0)],
            // Behind the galleries.
            (BuildingKind::Faculty, _) => &[(3.92, 4.6)],
            (BuildingKind::LectureHall, 0) => &[(-0.6, 4.2)],
            (BuildingKind::LectureHall, _) => &[(0.0, 5.2)],
            (BuildingKind::StudentRooms, _) => &[(-1.4, 4.2)],
            // Through the doors below the glass.
            (BuildingKind::Cathedral, _) => &[(2.6, 9.0)],
            // Through the porch.
            (BuildingKind::RoundChurch, _) => &[(1.95, 7.2)],
            (BuildingKind::TownHall, _) => &[(0.0, 4.2)],
            // The middle one of its three ways in.
            (BuildingKind::CoveredMarket, _) => &[(-1.72, 3.2)],
            (
                BuildingKind::Shop
                // Closed shutters all along its front.
                | BuildingKind::TallBuilding
                // Its steel door is closed.
                | BuildingKind::Bank
                | BuildingKind::Callbox
                | BuildingKind::Stall
                | BuildingKind::Kitchen
                | BuildingKind::Unfinished
                | BuildingKind::Goods
                | BuildingKind::Terrace
                | BuildingKind::Display
                | BuildingKind::PoliceHut
                | BuildingKind::Monument
                | BuildingKind::Veranda
                | BuildingKind::YardWall
                | BuildingKind::StiltHouse
                | BuildingKind::MarketHall
                | BuildingKind::StationGate
                | BuildingKind::WaterTower
                | BuildingKind::ChiefHall
                | BuildingKind::TransformerYard
                | BuildingKind::FuelTanks
                // Its door is up on the dock.
                | BuildingKind::Warehouse
                | BuildingKind::HillMast
                | BuildingKind::HillShed
                | BuildingKind::FishShelter
                | BuildingKind::Smokehouse
                | BuildingKind::Lighthouse
                | BuildingKind::NoticeBoard
                | BuildingKind::CopyShop
                | BuildingKind::MushroomRoofs
                | BuildingKind::CampusGate
                | BuildingKind::MinistrySlab
                | BuildingKind::CarvedPoles
                | BuildingKind::RailwayStation
                | BuildingKind::GoodsShed
                | BuildingKind::MarketGate
                | BuildingKind::LeleMonument
                | BuildingKind::ParadeStand
                | BuildingKind::OldWagon
                | BuildingKind::StadiumStand
                | BuildingKind::StadiumTerrace
                | BuildingKind::StadiumGate
                | BuildingKind::StadiumWall
                | BuildingKind::Floodlight
                | BuildingKind::Goal
                | BuildingKind::MarketShed
                | BuildingKind::QuarryFace
                | BuildingKind::QuarryCorner
                | BuildingKind::StoneCrusher
                | BuildingKind::StoneScreen
                | BuildingKind::Conveyor
                | BuildingKind::Weighbridge
                | BuildingKind::StoneBreakers
                | BuildingKind::GravelHeap
                | BuildingKind::SandHeap
                | BuildingKind::Boulders
                | BuildingKind::Digger
                | BuildingKind::WheelLoader
                | BuildingKind::Ward
                | BuildingKind::Walkway
                | BuildingKind::HospitalGate
                | BuildingKind::Pharmacy
                | BuildingKind::Lycee
                | BuildingKind::Classrooms
                | BuildingKind::LyceeGate
                | BuildingKind::FlagMast
                | BuildingKind::SchoolBell
                | BuildingKind::Stretcher
                | BuildingKind::WreckCar
                | BuildingKind::WreckHatchback
                | BuildingKind::WreckMinibus
                | BuildingKind::WreckStack
                | BuildingKind::EngineRow
                | BuildingKind::PanelRack
                | BuildingKind::ScrapHeap
                | BuildingKind::ScrapFence
                | BuildingKind::ScrapGate
                | BuildingKind::PartsShop
                | BuildingKind::MechanicShed
                | BuildingKind::RepairShop
                | BuildingKind::QuayCrane
                | BuildingKind::YardCrane
                | BuildingKind::Containers
                | BuildingKind::OpenContainer
                | BuildingKind::Logs
                | BuildingKind::PortGate
                | BuildingKind::PortGoods
                | BuildingKind::BeachTerrace
                | BuildingKind::PortTruck
                | BuildingKind::ContainerLifter
                | BuildingKind::Forklift
                | BuildingKind::RiderMonument
                | BuildingKind::DrumMonument
                | BuildingKind::ZebuStatue
                | BuildingKind::CattlePen
                | BuildingKind::CattleShed
                | BuildingKind::CattleRamp
                | BuildingKind::CocoaDryer
                | BuildingKind::BananaShed
                | BuildingKind::FisherStatue
                | BuildingKind::RailwayStatue
                | BuildingKind::TraderStatue
                | BuildingKind::RunnerStatue
                | BuildingKind::OldBaobab
                | BuildingKind::KapokTree
                | BuildingKind::CocoaTree
                | BuildingKind::BananaTree
                | BuildingKind::OpenHut
                | BuildingKind::Mosque
                | BuildingKind::MosqueGate
                | BuildingKind::MosqueWash
                | BuildingKind::OldMosque
                | BuildingKind::SoyaGrill
                | BuildingKind::Butcher
                | BuildingKind::Tailor
                | BuildingKind::Embroiderer,
                _,
            ) => &[],
        }
    }
}
