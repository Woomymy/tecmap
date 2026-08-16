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
