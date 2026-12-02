use gridish::Resolution;
use pgrx::error;

pub fn parse_precision(precision: i32) -> Resolution {
    match precision {
        1 => Resolution::_1m,
        10 => Resolution::_10m,
        100 => Resolution::_100m,
        1000 => Resolution::_1km,
        2000 => Resolution::_2km,
        10000 => Resolution::_10km,
        100000 => Resolution::_100km,
        _ => error!("{} is not a supported precision.", precision),
    }
}
