use tecmap_macros::gtfs_enum;

#[gtfs_enum]
pub enum TripScheduleRelationship {
    Scheduled,
    #[deprecated]
    #[schema(deprecated)]
    Added,
    Unscheduled,
    Canceled,
    Replacement = 5,
    Duplicated,
    Deleted,
    New,
}

impl From<tecmap_common::proto::trip_descriptor::ScheduleRelationship> for TripScheduleRelationship {
    fn from(value: tecmap_common::proto::trip_descriptor::ScheduleRelationship) -> Self {
        use tecmap_common::proto::trip_descriptor::ScheduleRelationship::*;
        match value {
            Scheduled => TripScheduleRelationship::Scheduled,
            #[allow(deprecated)]
            Added => TripScheduleRelationship::Added,
            Unscheduled => TripScheduleRelationship::Unscheduled,
            Canceled => TripScheduleRelationship::Canceled,
            Replacement => TripScheduleRelationship::Replacement,
            Duplicated => TripScheduleRelationship::Duplicated,
            Deleted => TripScheduleRelationship::Deleted,
            New => TripScheduleRelationship::New
        }
    }
}

#[gtfs_enum]
pub enum StopScheduleRelationship {
    Scheduled,
    Skipped,
    NoData,
    Unscheduled,
}

impl From<tecmap_common::proto::trip_update::stop_time_update::ScheduleRelationship> for StopScheduleRelationship {
    fn from(value: tecmap_common::proto::trip_update::stop_time_update::ScheduleRelationship) -> Self {
        use tecmap_common::proto::trip_update::stop_time_update::ScheduleRelationship::*;
        match value {
            Scheduled => StopScheduleRelationship::Scheduled,
            Skipped => StopScheduleRelationship::Skipped,
            NoData => StopScheduleRelationship::NoData,
            Unscheduled => StopScheduleRelationship::Unscheduled
        }
    }
}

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
