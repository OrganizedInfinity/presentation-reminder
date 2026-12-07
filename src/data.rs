use crate::config::Config;
use crate::db::Pool;

pub struct Data {
    pub pool: Pool,
    pub config: Config,
}
