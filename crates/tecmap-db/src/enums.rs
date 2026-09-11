use tecmap_macros::gtfs_enum;

#[gtfs_enum]
pub enum PickUpType {
    Scheduled,
    NoPickUp,
    PhoneAgency,
    CoordinateWithDriver,
}

#[gtfs_enum]
pub enum DropOffType {
    Scheduled,
    NoDropOff,
    PhoneAgency,
    CoordinateWithDriver,
}

#[gtfs_enum]
pub enum ExceptionType {
    Added = 1,
    Removed,
}

#[gtfs_enum]
pub enum DirectionType {
    Default,
    Opposite,
}

/// GTFS Location type (station, platform, ...)
#[gtfs_enum]
pub enum LocationType {
    StopOrPlatform,
    Station,
    EntranceExit,
    GenericNode,
    BoardingArea,
}

#[gtfs_enum]
/// GTFS Route type (metro, tram, bus)
pub enum RouteType {
    Tram,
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
