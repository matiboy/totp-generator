use std::{
    time::{Duration, SystemTime},
};

use crate::config::{
    configuration::{CountdownStyle, NumberStyle},
    secrets::ConfigFile,
};

pub struct State {
    pub lock_password: Option<String>,
    pub unlocked_since: Option<SystemTime>,
    pub lock_after: Option<Duration>,
    pub secrets_cf: ConfigFile,
    pub buffer: String,
    pub number_style: NumberStyle,
    pub countdown_style: CountdownStyle,
}

impl State {
    pub fn default(
        secrets_cf: ConfigFile,
        lock_password: Option<String>,
        lock_after_seconds: u16,
        number_style: NumberStyle,
        countdown_style: CountdownStyle,
    ) -> State {
        State {
            secrets_cf,
            lock_password,
            countdown_style,
            unlocked_since: Some(SystemTime::now()),
            lock_after: if lock_after_seconds > 0 {
                Some(Duration::from_secs(lock_after_seconds.into()))
            } else {
                None
            },
            buffer: "".to_owned(),
            number_style,
        }
    }
}
