#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Strictly read-only rekordbox XML collection inspection.
//!
//! Safety invariant: this crate never writes to, modifies, or repairs any rekordbox
//! database, XML export, cue point, beatgrid, or user library directory.

use djcs_domain::{DomainError, DomainResult};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MAX_REKORDBOX_XML_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RekordboxTrack {
    pub track_id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub bpm: Option<String>,
    pub duration_seconds: Option<u32>,
}

/// Parses read-only track metadata entries from an exported rekordbox XML string.
pub fn parse_rekordbox_xml_str(xml: &str) -> DomainResult<Vec<RekordboxTrack>> {
    if xml.len() as u64 > MAX_REKORDBOX_XML_BYTES {
        return Err(DomainError::payload_too_large(
            "Rekordbox XML exceeds 50 MB limit",
        ));
    }

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut seen_dj_playlists = false;
    let mut in_dj_playlists = false;
    let mut in_collection = false;
    let mut tracks = Vec::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let name = e.name();
                match name.as_ref() {
                    "DJ_PLAYLISTS" => {
                        seen_dj_playlists = true;
                        in_dj_playlists = true;
                    }
                    "COLLECTION" if in_dj_playlists => in_collection = true,
                    "TRACK" if in_collection => {
                        let mut track_id = None;
                        let mut title = None;
                        let mut artist = None;
                        let mut album = None;
                        let mut genre = None;
                        let mut bpm = None;
                        let mut duration_seconds = None;

                        for attr in e.attributes().flatten() {
                            let val = attr
                                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                                .map_err(|err| {
                                    DomainError::validation(format!(
                                        "Malformed XML attribute in rekordbox export: {err}"
                                    ))
                                })?
                                .into_owned();

                            match attr.key.as_ref() {
                                "TrackID" => track_id = Some(val),
                                "Name" => title = Some(val),
                                "Artist" if !val.trim().is_empty() => artist = Some(val),
                                "Album" if !val.trim().is_empty() => album = Some(val),
                                "Genre" if !val.trim().is_empty() => genre = Some(val),
                                "AverageBpm" if !val.trim().is_empty() => bpm = Some(val),
                                "TotalTime" => duration_seconds = val.trim().parse::<u32>().ok(),
                                _ => {}
                            }
                        }

                        if let (Some(id), Some(name_str)) = (track_id, title) {
                            let clean_title = name_str.trim();
                            if !clean_title.is_empty() {
                                tracks.push(RekordboxTrack {
                                    track_id: id,
                                    title: clean_title.to_string(),
                                    artist,
                                    album,
                                    genre,
                                    bpm,
                                    duration_seconds,
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                "COLLECTION" => in_collection = false,
                "DJ_PLAYLISTS" => in_dj_playlists = false,
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(DomainError::validation(format!(
                    "Invalid rekordbox XML syntax: {err}"
                )));
            }
            _ => {}
        }
        buf.clear();
    }

    if !seen_dj_playlists {
        return Err(DomainError::validation(
            "XML file is not a recognized rekordbox DJ_PLAYLISTS export",
        ));
    }

    Ok(tracks)
}

/// Strictly opens an existing user-exported rekordbox XML file read-only and parses its tracks.
pub fn read_rekordbox_xml_file(path: &Path) -> DomainResult<Vec<RekordboxTrack>> {
    use std::io::Read;
    let file = std::fs::File::open(path)
        .map_err(|_| DomainError::not_found("Rekordbox XML export file not found"))?;
    let mut content = String::new();
    file.take(MAX_REKORDBOX_XML_BYTES + 1)
        .read_to_string(&mut content)
        .map_err(|err| {
            DomainError::validation(format!("Failed to read rekordbox XML file: {err}"))
        })?;
    parse_rekordbox_xml_str(&content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::TempDir;

    #[test]
    fn parses_valid_rekordbox_xml_read_only() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<DJ_PLAYLISTS Version="1.0.0">
  <COLLECTION Entries="3">
    <TRACK TrackID="1" Name="Midnight Pulse &amp; Bass" Artist="Artist A" Album="EP 1" Genre="Techno" AverageBpm="128.00" TotalTime="245" />
    <TRACK TrackID="2" Name="Warehouse Acid" Artist="" TotalTime="310" />
    <TRACK TrackID="3" Name="   " Artist="Ignored Empty Name" />
  </COLLECTION>
</DJ_PLAYLISTS>"#;

        let tracks = parse_rekordbox_xml_str(xml).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "Midnight Pulse & Bass");
        assert_eq!(tracks[0].artist.as_deref(), Some("Artist A"));
        assert_eq!(tracks[0].album.as_deref(), Some("EP 1"));
        assert_eq!(tracks[0].genre.as_deref(), Some("Techno"));
        assert_eq!(tracks[0].bpm.as_deref(), Some("128.00"));
        assert_eq!(tracks[0].duration_seconds, Some(245));
        assert_eq!(tracks[1].artist, None);
    }

    #[test]
    fn parses_file_strictly_read_only_without_mutating_bytes() {
        let tmp = TempDir::new().unwrap();
        let xml_path = tmp.path().join("rekordbox.xml");
        let raw = r#"<?xml version="1.0" encoding="UTF-8"?>
<DJ_PLAYLISTS Version="1.0.0"><COLLECTION Entries="1"><TRACK TrackID="7" Name="Unicode Światło 🎧" Artist="DJ ąę" TotalTime="180"/></COLLECTION></DJ_PLAYLISTS>"#;
        std::fs::write(&xml_path, raw.as_bytes()).unwrap();

        let tracks = read_rekordbox_xml_file(&xml_path).unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Unicode Światło 🎧");
        assert_eq!(std::fs::read_to_string(&xml_path).unwrap(), raw);
        assert!(read_rekordbox_xml_file(&tmp.path().join("missing.xml")).is_err());
    }

    #[test]
    fn rejects_non_rekordbox_or_malformed_xml() {
        assert!(parse_rekordbox_xml_str("<svg></svg>").is_err());
        assert!(parse_rekordbox_xml_str("<svg><!-- <DJ_PLAYLISTS --></svg>").is_err());
        assert!(parse_rekordbox_xml_str("<DJ_PLAYLISTS><broken").is_err());
        assert_eq!(
            parse_rekordbox_xml_str("<DJ_PLAYLISTS><COLLECTION/></DJ_PLAYLISTS>")
                .unwrap()
                .len(),
            0
        );
    }

    proptest! {
        #[test]
        fn parser_never_panics_on_arbitrary_untrusted_xml_like_strings(raw in "\\PC{0,512}") {
            let _ = parse_rekordbox_xml_str(&raw);
        }
    }
}
