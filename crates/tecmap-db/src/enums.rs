use tecmap_macros::gtfs_enum;

/// GTFS Location type (station, platform, ...)
#[gtfs_enum]
pub enum LocationType {
    StopOrPlatform = 0,
    Station = 1,
    EntranceExit = 2,
    GenericNode = 3,
    BoardingArea = 4,
}

#[gtfs_enum]
/// GTFS Route type (metro, tram, bus)
pub enum RouteType {
    Tram = 0,
    Metro,
    Rail,
    Bus,
    Boat,
    CableTram,
    CableCar,
    Funicular,
    TrolleyBus = 11,
    Monorail,
}
