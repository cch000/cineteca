use std::{
    error::Error,
    num::NonZero,
    path::{Path, PathBuf},
    time::SystemTime,
};

use serde::{Deserialize, Serialize};

const MIN_LENGTH: u64 = 3600 + 1200;
const EXTENSIONS: [&str; 4] = ["mkv", "mp4", "avi", "mov"];

#[derive(Serialize, Deserialize, Eq, PartialEq, Clone, Hash)]
pub struct MovieName(String);

impl TryFrom<&Path> for MovieName {
    type Error = Box<dyn Error>;

    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        let name = path
            .file_name()
            .ok_or("Path does not have a valid filename")?
            .to_string_lossy()
            .into_owned();

        let year = |word: &str| {
            if word.starts_with('(') && word.len() == 6 {
                &word[1..5]
            } else {
                word
            }
            .parse()
            .map(|x: u32| x > 1900 && x < 2100)
            .is_ok()
        };

        let contains_year = name.split_whitespace().any(year) || name.split('.').any(year);

        if !contains_year {
            return Err("Movie does not contain a year".into());
        }
        Ok(Self(name))
    }
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Clone, Hash)]
pub struct MoviePath(PathBuf);

impl TryFrom<&Path> for MoviePath {
    type Error = Box<dyn Error>;

    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        Ok(Self(
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| EXTENSIONS.contains(&ext))
                .then(|| path.to_path_buf())
                .ok_or("Invalid or missing file extension")?,
        ))
    }
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Clone, Hash)]
struct MovieLength(NonZero<u64>);

impl TryFrom<&Path> for MovieLength {
    type Error = Box<dyn Error>;
    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        let len: u64 = ffmpeg_next::format::input(&path)?
            .duration()
            .cast_unsigned()
            / u64::from(ffmpeg_next::ffi::AV_TIME_BASE.cast_unsigned());

        let valid_len = (len > MIN_LENGTH)
            .then_some(NonZero::<u64>::new(len).ok_or("Length cannot be zero")?)
            .ok_or("Length below minimum")?;

        Ok(Self(valid_len))
    }
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Clone, Hash)]
pub struct Movie {
    name: MovieName,
    path: MoviePath,
    length: MovieLength,
    since_watched: Option<SystemTime>,
}

impl Movie {
    #[must_use]
    pub const fn path(&self) -> &PathBuf {
        &self.path.0
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name.0
    }

    #[must_use]
    pub const fn watched(&self) -> Option<SystemTime> {
        self.since_watched
    }

    #[must_use]
    pub fn pretty_length(&self) -> String {
        let minutes = self.length.0.get() / 60 % 60 + 1;
        let hours = self.length.0.get() / 3600;

        match minutes {
            0 => format!("{hours}h"),
            1..60 => format!("{hours}h {minutes}m"),
            60 => format!("{}h", hours + 1),
            _ => String::new(),
        }
    }

    #[must_use]
    pub fn pretty_watched(&self) -> String {
        self.since_watched.map_or_else(
            || "Not yet".to_string(),
            |time| {
                let hours_since = SystemTime::now()
                    .duration_since(time)
                    .expect("Error calculating duration")
                    .as_secs()
                    / 3600;

                match hours_since {
                    0 => "<1h ago".to_string(),
                    1 => "1h ago".to_string(),
                    2..24 => format!("{hours_since}h ago"),
                    24.. => format!("{}d ago", hours_since / 24),
                }
            },
        )
    }

    pub fn toggle_watched(&mut self) {
        match self.since_watched {
            Some(_) => self.since_watched = None,
            None => self.since_watched = Some(SystemTime::now()),
        }
    }

    pub fn mark_watched(&mut self) {
        self.since_watched = Some(SystemTime::now());
    }

    pub const fn restore_watched(&mut self, time: SystemTime) {
        self.since_watched = Some(time);
    }
}

impl TryFrom<&Path> for Movie {
    type Error = Box<dyn Error>;

    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        Ok(Self {
            name: MovieName::try_from(path)?,
            path: MoviePath::try_from(path)?,
            length: MovieLength::try_from(path)?,
            since_watched: None,
        })
    }
}
