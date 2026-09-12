pub type DbPool = diesel::r2d2::Pool<diesel::r2d2::ConnectionManager<diesel::PgConnection>>;

#[allow(clippy::all, clippy::pedantic, clippy::cargo, clippy::nursery)]
pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/transit_realtime.rs"));
}

pub trait EnumAsStr {
    fn to_str(self) -> &'static str;
}
