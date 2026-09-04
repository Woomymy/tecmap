#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
/// GTFS Location type (station, platform, ...)
pub enum LocationType {
    StopOrPlatform = 0,
    Station = 1,
    EntranceExit = 2,
    GenericNode = 3,
    BoardingArea = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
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
