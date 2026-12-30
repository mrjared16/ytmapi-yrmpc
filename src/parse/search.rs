use super::{DISPLAY_POLICY, ParseFrom, ProcessedResult};
use crate::common::{
    AlbumID, AlbumType, ArtistChannelID, ContinuationParams, EpisodeID, Explicit, PlaylistID,
    PodcastID, SearchSuggestion, SuggestionType, TextRun, Thumbnail, UserChannelID, VideoID,
    YoutubeID,
};
use crate::continuations::ParseFromContinuable;
use crate::nav_consts::{
    BADGE_LABEL, CONTINUATION_PARAMS, LIVE_BADGE_LABEL, MRLIR, MUSIC_CARD_SHELF, MUSIC_SHELF,
    MUSIC_SHELF_CONTINUATION, NAVIGATION_BROWSE, NAVIGATION_BROWSE_ID, NAVIGATION_VIDEO_ID,
    ON_TAP_VIDEO_ID, PAGE_TYPE, PLAY_BUTTON, PLAYLIST_ITEM_VIDEO_ID, SECTION_LIST, SUBTITLE2,
    TAB_CONTENT, THUMBNAILS, TITLE_NAV_VIDEO_ID, TITLE_TEXT, WATCH_VIDEO_ID,
};
use crate::parse::{EpisodeDate, ParsedSongAlbum, ParsedSongArtist};
use crate::query::search::UnfilteredSearchType;
use crate::query::search::filteredsearch::{
    AlbumsFilter, ArtistsFilter, CommunityPlaylistsFilter, EpisodesFilter, FeaturedPlaylistsFilter,
    FilteredSearch, FilteredSearchType, PlaylistsFilter, PodcastsFilter, ProfilesFilter,
    SongsFilter, VideosFilter,
};
use crate::query::*;
use crate::youtube_enums::{PlaylistEndpointParams, YoutubeMusicPageType};
use crate::{Error, Result};
use const_format::concatcp;
use itertools::Itertools;
use json_crawler::{JsonCrawler, JsonCrawlerBorrowed, JsonCrawlerOwned};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResults {
    pub top_results: Vec<TopResult>,
    pub artists: Vec<SearchResultArtist>,
    pub albums: Vec<SearchResultAlbum>,
    pub featured_playlists: Vec<SearchResultFeaturedPlaylist>,
    pub community_playlists: Vec<BasicSearchResultCommunityPlaylist>,
    pub songs: Vec<SearchResultSong>,
    pub videos: Vec<SearchResultVideo>,
    pub podcasts: Vec<SearchResultPodcast>,
    pub episodes: Vec<SearchResultEpisode>,
    pub profiles: Vec<SearchResultProfile>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// Each Top Result has it's own type.
pub enum TopResultType {
    Artist,
    Playlist,
    Song,
    Video,
    Station,
    Podcast,
    /// Unknown type - preserves the original string for debugging/logging
    Unknown(String),
    #[serde(untagged)]
    Album(AlbumType),
}

impl TopResultType {
    fn from_subtitle(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "song" => TopResultType::Song,
            "video" => TopResultType::Video,
            "artist" => TopResultType::Artist,
            "playlist" => TopResultType::Playlist,
            "station" => TopResultType::Station,
            "podcast" => TopResultType::Podcast,
            "album" => TopResultType::Album(AlbumType::Album),
            "single" => TopResultType::Album(AlbumType::Single),
            "ep" => TopResultType::Album(AlbumType::EP),
            _ => TopResultType::Unknown(s.to_string()),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Helper enum for parsing different search result types.
enum SearchResultType {
    #[serde(alias = "Top result")]
    TopResult,
    Artists,
    Albums,
    #[serde(alias = "Featured playlists")]
    FeaturedPlaylists,
    #[serde(alias = "Community playlists")]
    CommunityPlaylists,
    Songs,
    Videos,
    Podcasts,
    Episodes,
    Profiles,
    #[serde(alias = "More results")]
    MoreResults,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// Dynamically defined top result.
/// Some fields are optional as they are not defined for all result types.
// In future, may be possible to make this type safe.
// TODO: Add endpoint id.
pub struct TopResult {
    pub result_name: String,
    /// Both Videos and Songs can have this left out.
    pub result_type: Option<TopResultType>,
    pub thumbnails: Vec<Thumbnail>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration: Option<String>,
    pub year: Option<String>,
    pub subscribers: Option<String>,
    pub plays: Option<String>,
    /// Podcast publisher.
    pub publisher: Option<String>,
    /// Generic tagline that can appear on top results
    pub byline: Option<String>,
    pub browse_id: Option<String>,
    pub video_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// An artist search result.
pub struct SearchResultArtist {
    pub artist: String,
    /// An artist with no subscribers won't contain this field.
    pub subscribers: Option<String>,
    pub browse_id: ArtistChannelID<'static>,
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// A podcast search result.
pub struct SearchResultPodcast {
    pub title: String,
    pub publisher: String,
    pub podcast_id: PodcastID<'static>,
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// A podcast episode search result.
pub struct SearchResultEpisode {
    pub title: String,
    pub date: EpisodeDate,
    pub channel_name: String,
    pub episode_id: EpisodeID<'static>,
    // Potentially can include link to channel.
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
/// A video search result. May be a video or a video episode of a podcast.
pub enum SearchResultVideo {
    #[non_exhaustive]
    Video {
        title: String,
        /// Note: Either Youtube channel name, or artist name.
        // Potentially can include link to channel.
        channel_name: String,
        video_id: VideoID<'static>,
        views: String,
        length: String,
        thumbnails: Vec<Thumbnail>,
    },
    #[non_exhaustive]
    VideoEpisode {
        // Potentially asame as SearchResultEpisode
        title: String,
        date: EpisodeDate,
        channel_name: String,
        episode_id: EpisodeID<'static>,
        // Potentially can include link to channel.
        thumbnails: Vec<Thumbnail>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// A profile search result.
pub struct SearchResultProfile {
    pub title: String,
    pub username: String,
    pub profile_id: UserChannelID<'static>,
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// An album search result.
pub struct SearchResultAlbum {
    pub title: String,
    pub artist: String,
    pub year: String,
    pub explicit: Explicit,
    pub album_id: AlbumID<'static>,
    pub album_type: AlbumType,
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResultSong {
    // Potentially can include links to artist and album.
    pub title: String,
    pub artist: String,
    // Album field can be optional - see https://github.com/nick42d/youtui/issues/174
    pub album: Option<ParsedSongAlbum>,
    pub duration: String,
    pub plays: String,
    pub explicit: Explicit,
    pub video_id: VideoID<'static>,
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
// A playlist search result may be a featured or community playlist or even a
// podcast.
pub enum SearchResultPlaylist {
    Featured(SearchResultFeaturedPlaylist),
    Community(SearchResultCommunityPlaylist),
    Podcast(SearchResultPodcast),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
// When doing a basic search, community playlists might actually be podcasts.
pub enum BasicSearchResultCommunityPlaylist {
    Podcast(SearchResultPodcast),
    Playlist(SearchResultCommunityPlaylist),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// A community playlist search result.
pub struct SearchResultCommunityPlaylist {
    pub title: String,
    pub author: String,
    pub views: String,
    pub playlist_id: PlaylistID<'static>,
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
/// A featured playlist search result.
pub struct SearchResultFeaturedPlaylist {
    pub title: String,
    pub author: String,
    pub songs: String,
    pub playlist_id: PlaylistID<'static>,
    pub thumbnails: Vec<Thumbnail>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SearchRowSource {
    MusicShelfRow,
    CardPrimary,
    CardChild,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SearchTextRun {
    text: String,
    browse_id: Option<String>,
    video_id: Option<String>,
    page_type: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct SearchTextSegment {
    text: String,
    browse_ids: Vec<String>,
    /// Runs belonging to this bullet segment, preserving unlinked credit text
    /// and every endpoint reference.
    runs: Vec<SearchTextRun>,
}

impl SearchTextSegment {
    fn trimmed_text(&self) -> String {
        self.text.trim().to_string()
    }

    fn first_browse_id_with_prefix(&self, prefixes: &[&str]) -> Option<String> {
        self.browse_ids
            .iter()
            .find(|id| prefixes.is_empty() || prefixes.iter().any(|prefix| id.starts_with(prefix)))
            .cloned()
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct SearchTextLine {
    text: String,
    runs: Vec<SearchTextRun>,
    bullet_segments: Vec<SearchTextSegment>,
}

impl SearchTextLine {
    fn first_segment_text(&self) -> Option<String> {
        self.bullet_segments
            .first()
            .map(SearchTextSegment::trimmed_text)
    }

    fn raw_segment_text(&self, idx: usize) -> Option<String> {
        self.bullet_segments
            .get(idx)
            .map(|segment| segment.text.clone())
    }

    fn first_browse_id_with_prefix(&self, prefixes: &[&str]) -> Option<String> {
        self.bullet_segments
            .iter()
            .find_map(|segment| segment.first_browse_id_with_prefix(prefixes))
            .or_else(|| {
                self.runs.iter().find_map(|run| {
                    run.browse_id.as_ref().and_then(|browse_id| {
                        (prefixes.is_empty()
                            || prefixes.iter().any(|prefix| browse_id.starts_with(prefix)))
                        .then(|| browse_id.clone())
                    })
                })
            })
    }

    fn detail_segments<'a>(&'a self, labels: &[&str]) -> Vec<&'a SearchTextSegment> {
        self.bullet_segments
            .iter()
            .filter(|segment| {
                let text = segment.trimmed_text();
                !text.is_empty() && !labels.iter().any(|label| text.eq_ignore_ascii_case(label))
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
struct SearchRow {
    source: SearchRowSource,
    title: Option<SearchTextLine>,
    /// Responsive row flex columns indexed by their original column position.
    /// Missing or unparseable columns are retained as `None` so callers can
    /// refer to the original layout.
    columns: Vec<Option<SearchTextLine>>,
    thumbnails: Vec<Thumbnail>,
    explicit: bool,
    live: bool,
    display_policy: Option<String>,
    root_browse_id: Option<String>,
    root_page_type: Option<YoutubeMusicPageType>,
    video_id: Option<String>,
    music_video_type: Option<String>,
}

impl SearchRow {
    fn title_text(&self) -> String {
        self.title
            .as_ref()
            .map(|line| line.text.trim().to_string())
            .unwrap_or_default()
    }

    /// First non-empty flex column after the surface title slot, preserving the
    /// historical compacted metadata view used by non-song result kinds.
    fn first_metadata_line(&self) -> Option<&SearchTextLine> {
        self.columns.iter().skip(1).flatten().next()
    }

    /// `idx`th non-empty flex column after the surface title slot.
    fn metadata_line(&self, idx: usize) -> Option<&SearchTextLine> {
        self.columns.iter().skip(1).flatten().nth(idx)
    }

    fn is_greyed_out(&self) -> bool {
        self.display_policy.as_deref() == Some("MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT")
    }

    fn browse_id_with_prefix(&self, prefixes: &[&str]) -> Option<String> {
        self.root_browse_id
            .as_ref()
            .and_then(|browse_id| {
                (prefixes.is_empty() || prefixes.iter().any(|prefix| browse_id.starts_with(prefix)))
                    .then(|| browse_id.clone())
            })
            .or_else(|| {
                self.title
                    .as_ref()
                    .and_then(|line| line.first_browse_id_with_prefix(prefixes))
            })
            .or_else(|| {
                self.columns
                    .iter()
                    .flatten()
                    .find_map(|line| line.first_browse_id_with_prefix(prefixes))
            })
    }
}

fn split_bullet_segments(runs: Vec<SearchTextRun>) -> SearchTextLine {
    let text = runs.iter().map(|run| run.text.as_str()).collect::<String>();
    let mut bullet_segments = Vec::new();
    let mut current = SearchTextSegment::default();

    for run in &runs {
        if run.text == " • " {
            if !current.text.trim().is_empty() {
                bullet_segments.push(current);
                current = SearchTextSegment::default();
            }
            continue;
        }

        current.text.push_str(&run.text);
        if let Some(browse_id) = &run.browse_id {
            current.browse_ids.push(browse_id.clone());
        }
        current.runs.push(run.clone());
    }

    if !current.text.trim().is_empty() {
        bullet_segments.push(current);
    }

    SearchTextLine {
        text,
        runs,
        bullet_segments,
    }
}

fn parse_text_line(
    item: &mut impl JsonCrawler,
    pointer: impl AsRef<str>,
) -> Result<SearchTextLine> {
    let mut runs = item.borrow_pointer(format!("{}/runs", pointer.as_ref()))?;
    let runs = runs
        .try_iter_mut()?
        .filter_map(|run| {
            let text = run.borrow_value_pointer::<String>("/text").ok()?;
            Some(SearchTextRun {
                browse_id: run
                    .borrow_value_pointer::<String>(NAVIGATION_BROWSE_ID)
                    .ok(),
                page_type: run
                    .borrow_value_pointer::<String>(concatcp!(NAVIGATION_BROWSE, PAGE_TYPE))
                    .ok(),
                video_id: run
                    .borrow_value_pointer::<String>(NAVIGATION_VIDEO_ID)
                    .ok(),
                text,
            })
        })
        .collect();
    Ok(split_bullet_segments(runs))
}

/// Parse every flex column of a responsive row, including empty/unparseable
/// slots, keyed by original column index.
pub(super) fn parse_responsive_columns(
    mrlir: &mut impl JsonCrawler,
) -> Vec<Option<SearchTextLine>> {
    let Ok(mut flex_columns) = mrlir.borrow_pointer("/flexColumns") else {
        return Vec::new();
    };
    let Ok(columns) = flex_columns.try_iter_mut() else {
        return Vec::new();
    };
    columns
        .map(|mut column| {
            parse_text_line(
                &mut column,
                "/musicResponsiveListItemFlexColumnRenderer/text",
            )
            .ok()
        })
        .collect()
}

fn parse_music_video_type(item: &mut impl JsonCrawler) -> Option<String> {
    item.borrow_value_pointer::<String>(BASIC_ROW_VIDEO_TYPE_OVERLAY)
        .ok()
        .or_else(|| {
            item.borrow_value_pointer::<String>(BASIC_ROW_VIDEO_TYPE_TITLE)
                .ok()
        })
}

fn parse_renderer_music_video_type(item: &mut impl JsonCrawler) -> Option<String> {
    item.borrow_value_pointer::<String>("/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType")
        .ok()
        .or_else(|| item.borrow_value_pointer::<String>("/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/navigationEndpoint/watchEndpoint/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType").ok())
}

fn parse_music_shelf_row(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
    source: SearchRowSource,
) -> Result<SearchRow> {
    let mut mrlir = music_shelf_contents.navigate_pointer(MRLIR)?;
    let columns = parse_responsive_columns(&mut mrlir);
    let title = columns.first().and_then(|line| line.clone());
    let display_policy = mrlir.take_value_pointer(DISPLAY_POLICY).ok();
    let music_video_type = parse_renderer_music_video_type(&mut mrlir);
    let root_page_type = mrlir
        .borrow_value_pointer(concatcp!(NAVIGATION_BROWSE, PAGE_TYPE))
        .ok();
    let root_browse_id = mrlir.take_value_pointer(NAVIGATION_BROWSE_ID).ok();
    let video_id = mrlir
        .take_value_pointer(PLAYLIST_ITEM_VIDEO_ID)
        .ok()
        .or_else(|| mrlir.take_value_pointer(TITLE_NAV_VIDEO_ID).ok())
        .or_else(|| mrlir.take_value_pointer(ON_TAP_VIDEO_ID).ok())
        .or_else(|| mrlir.take_value_pointer(NAVIGATION_VIDEO_ID).ok())
        .or_else(|| {
            mrlir
                .take_value_pointer(concatcp!(PLAY_BUTTON, WATCH_VIDEO_ID))
                .ok()
        });
    let thumbnails = mrlir
        .take_value_pointer(THUMBNAILS)
        .ok()
        .unwrap_or_default();
    Ok(SearchRow {
        source,
        title,
        columns,
        thumbnails,
        explicit: mrlir.path_exists(BADGE_LABEL),
        live: mrlir.path_exists(LIVE_BADGE_LABEL),
        display_policy,
        root_browse_id,
        root_page_type,
        video_id,
        music_video_type,
    })
}

fn parse_card_primary_row(mut card: JsonCrawlerBorrowed<'_>) -> Result<SearchRow> {
    let title = parse_text_line(&mut card, "/title").ok();
    let subtitle = parse_text_line(&mut card, "/subtitle").ok();
    let subtitle2 = parse_text_line(&mut card, SUBTITLE2).ok();
    // The card primary surface has no flex columns; keep the subtitle slots in
    // their historical metadata positions after the title slot.
    let columns = vec![None, subtitle, subtitle2];
    let root_page_type = card
        .borrow_value_pointer(concatcp!(NAVIGATION_BROWSE, PAGE_TYPE))
        .ok();
    let root_browse_id = card.take_value_pointer(NAVIGATION_BROWSE_ID).ok();
    let video_id = card
        .take_value_pointer(ON_TAP_VIDEO_ID)
        .ok()
        .or_else(|| card.take_value_pointer(TITLE_NAV_VIDEO_ID).ok())
        .or_else(|| card.take_value_pointer(PLAYLIST_ITEM_VIDEO_ID).ok())
        .or_else(|| card.take_value_pointer(NAVIGATION_VIDEO_ID).ok())
        .or_else(|| {
            card.take_value_pointer(concatcp!(PLAY_BUTTON, WATCH_VIDEO_ID))
                .ok()
        });
    let thumbnails = card.take_value_pointer(THUMBNAILS).ok().unwrap_or_default();
    let music_video_type = card
        .borrow_value_pointer::<String>(
            "/onTap/watchEndpoint/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType",
        )
        .ok();

    Ok(SearchRow {
        source: SearchRowSource::CardPrimary,
        title,
        columns,
        thumbnails,
        explicit: false,
        live: false,
        display_policy: None,
        root_browse_id,
        root_page_type,
        video_id,
        music_video_type,
    })
}

fn is_duration_text(text: &str) -> bool {
    let parts = text.trim().split(':').collect_vec();
    (2..=3).contains(&parts.len())
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
}

fn is_views_like_text(text: &str) -> bool {
    text.trim().to_ascii_lowercase().contains("views")
}

fn is_episode_date_like(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    if lower.contains("ago") {
        return true;
    }
    const MONTHS: &[&str] = &[
        "jan", "january", "feb", "february", "mar", "march", "apr", "april", "may", "jun",
        "june", "jul", "july", "aug", "august", "sep", "sept", "september", "oct", "october",
        "nov", "november", "dec", "december",
    ];
    let tokens = lower
        .split_whitespace()
        .map(|token| token.trim_matches(','))
        .filter(|token| !token.is_empty())
        .collect_vec();
    let is_month = |token: &str| MONTHS.contains(&token);
    let is_number = |token: &str| token.chars().all(|ch| ch.is_ascii_digit());
    match tokens.as_slice() {
        [month, day, ..] if is_month(month) && is_number(day) => true,
        [day, month, ..] if is_number(day) && is_month(month) => true,
        _ => false,
    }
}

fn segment_is_episode_date(segment: &SearchTextSegment) -> bool {
    // A linked UC channel is a destination, not an unlinked date label.
    segment.browse_ids.is_empty() && is_episode_date_like(&segment.text)
}

fn video_views_and_length(details: &[String]) -> (String, String) {
    let length = details
        .iter()
        .rev()
        .find(|text| is_duration_text(text))
        .cloned()
        .unwrap_or_default();
    let views = details
        .iter()
        .find(|text| {
            let lower = text.trim().to_ascii_lowercase();
            lower.contains("views") || lower.contains("plays")
        })
        .cloned()
        .unwrap_or_default();
    (views, length)
}

fn is_song_metadata_label(text: &str) -> bool {
    matches!(text.trim(), "Song")
}

fn parse_album_type_label(text: &str) -> Option<AlbumType> {
    match text.trim().to_lowercase().as_str() {
        "album" => Some(AlbumType::Album),
        "single" => Some(AlbumType::Single),
        "ep" => Some(AlbumType::EP),
        _ => None,
    }
}

fn join_artist_segments(segments: &[&SearchTextSegment]) -> String {
    segments
        .iter()
        .map(|segment| segment.trimmed_text())
        .filter(|text| !text.is_empty())
        .join(" & ")
}

fn parse_song_metadata_line(
    line: Option<&SearchTextLine>,
) -> (String, Option<ParsedSongAlbum>, String) {
    let Some(line) = line else {
        return (String::new(), None, String::new());
    };

    let filtered_segments = line
        .bullet_segments
        .iter()
        .filter(|segment| !is_song_metadata_label(&segment.text))
        .collect_vec();

    let duration_idx = filtered_segments
        .iter()
        .rposition(|segment| is_duration_text(&segment.text));
    let duration = duration_idx
        .and_then(|idx| filtered_segments.get(idx))
        .map(|segment| segment.trimmed_text())
        .unwrap_or_default();

    let metadata_segments = filtered_segments
        .into_iter()
        .enumerate()
        .filter_map(|(idx, segment)| (Some(idx) != duration_idx).then_some(segment))
        .collect_vec();

    let album_idx = metadata_segments
        .iter()
        .rposition(|segment| segment_first_album_id(segment).is_some());

    let album = album_idx
        .filter(|idx| *idx > 0)
        .and_then(|idx| metadata_segments.get(idx))
        .and_then(|segment| {
            segment_first_album_id(segment).map(|browse_id| ParsedSongAlbum {
                    name: segment.trimmed_text(),
                    id: AlbumID::from_raw(browse_id),
                })
        });

    let artist_segments = album_idx
        .filter(|idx| *idx > 0)
        .map(|idx| &metadata_segments[..idx])
        .unwrap_or(&metadata_segments[..]);
    let artist = join_artist_segments(artist_segments);

    (artist, album, duration)
}

/// Which responsive surface a song row was parsed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SongRowSurface {
    Search,
    Playlist,
}

/// Metadata derived from a responsive song row with scoped reference evidence.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct ScopedSongMetadata {
    pub title: String,
    pub artist_display: String,
    pub artists: Vec<ParsedSongArtist>,
    pub album: Option<ParsedSongAlbum>,
    pub album_conflict: bool,
    pub duration: String,
}

struct ScopedColumn<'a> {
    original_idx: usize,
    line: &'a SearchTextLine,
    /// Detail segments with the "Song" label and duration removed.
    segments: Vec<&'a SearchTextSegment>,
    /// Positions in `segments` that carry an album browse ID.
    album_positions: Vec<usize>,
}

fn scoped_columns<'a>(
    columns: &'a [Option<SearchTextLine>],
    title_idx: usize,
) -> Vec<ScopedColumn<'a>> {
    columns
        .iter()
        .enumerate()
        .filter(|(idx, _)| *idx != title_idx)
        .filter_map(|(original_idx, line)| {
            let line = line.as_ref()?;
            let segments = line
                .bullet_segments
                .iter()
                .filter(|segment| {
                    !is_song_metadata_label(&segment.text)
                        && !segment_is_unlinked_duration(segment)
                        && !segment.trimmed_text().is_empty()
                })
                .collect_vec();
            let album_positions = segments
                .iter()
                .enumerate()
                .filter_map(|(idx, segment)| {
                    segment_first_album_id(segment).map(|_| idx)
                })
                .collect();
            Some(ScopedColumn {
                original_idx,
                line,
                segments,
                album_positions,
            })
        })
        .collect()
}

impl<'a> ScopedColumn<'a> {
    fn first_segment_has_album_ref(&self) -> bool {
        self.segments
            .first()
            .is_some_and(|segment| segment_first_album_id(segment).is_some())
    }

    /// Artist-credit segments: everything before the album separator, mirroring
    /// the historical byline rule.
    fn artist_segments(&self) -> &[&'a SearchTextSegment] {
        let cut = self
            .album_positions
            .iter()
            .copied()
            .filter(|idx| *idx > 0)
            .max();
        cut.map(|idx| &self.segments[..idx])
            .unwrap_or(&self.segments[..])
    }

    fn has_unlinked_duration(&self) -> bool {
        self.line
            .bullet_segments
            .iter()
            .any(segment_is_unlinked_duration)
    }
}

fn segment_is_unlinked_duration(segment: &SearchTextSegment) -> bool {
    // Linked labels are references, so their text is not duration evidence even
    // when it matches the duration syntax (e.g. an album titled "4:44").
    segment.browse_ids.is_empty() && is_duration_text(&segment.text)
}

fn segment_album_ids(segment: &SearchTextSegment) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for run in &segment.runs {
        if let Some(browse_id) = run.browse_id.as_ref().filter(|id| {
            match run.page_type.as_deref() {
                Some("MUSIC_PAGE_TYPE_ALBUM") => true,
                Some(_) => false,
                None => id.starts_with("MPRE"),
            }
        }) {
            if !ids.iter().any(|id| id == browse_id) {
                ids.push(browse_id.clone());
            }
        }
    }
    ids
}

fn segment_first_album_id(segment: &SearchTextSegment) -> Option<String> {
    segment_album_ids(segment).into_iter().next()
}

fn column_has_artist_credit(column: &ScopedColumn<'_>) -> bool {
    // Album-leading columns can carry an associated artist link after the
    // album; that must not promote the album column to the row artist.
    if column.first_segment_has_album_ref() {
        return false;
    }
    column.artist_segments().iter().any(|segment| {
        segment.runs.iter().any(|run| {
            run.browse_id
                .as_deref()
                .is_some_and(|browse_id| browse_id.starts_with("UC"))
        }) || (segment.browse_ids.is_empty() && segment_is_artist_text_evidence(segment))
    })
}

fn segment_is_artist_text_evidence(segment: &SearchTextSegment) -> bool {
    let text = segment.trimmed_text();
    !text.is_empty()
        && !is_duration_text(&text)
        && !is_plays_like_metadata(&text)
        && segment.browse_ids.is_empty()
}

fn is_plays_like_metadata(text: &str) -> bool {
    let lower = text.trim().to_ascii_lowercase();
    lower.contains("views")
        || lower.contains("monthly audience")
        || lower.contains("subscribers")
        || lower.contains("plays")
}

fn column_is_credit_fallback(column: &ScopedColumn<'_>) -> bool {
    !column.segments.is_empty()
        && !column.first_segment_has_album_ref()
        && column
            .segments
            .iter()
            .any(|segment| !is_plays_like_metadata(&segment.trimmed_text()))
}

/// A search byline whose first segment links to an album endpoint is still the
/// display credit when it is the original byline slot, carries a packed
/// duration, and no other column provides artist evidence. This is the scoped
/// "Beatles" exception; it is not applied to every first populated column.
fn column_is_search_display_credit(
    column: &ScopedColumn<'_>,
    columns: &[ScopedColumn<'_>],
) -> bool {
    column.original_idx == 1
        && column.first_segment_has_album_ref()
        && column.has_unlinked_duration()
        && !columns.iter().any(column_has_artist_credit)
}

fn scoped_artist_column(
    surface: SongRowSurface,
    columns: &[ScopedColumn<'_>],
) -> Option<usize> {
    if let Some(idx) = columns
        .iter()
        .find(|column| column_has_artist_credit(column))
        .map(|column| column.original_idx)
    {
        return Some(idx);
    }
    match surface {
        SongRowSurface::Search => columns
            .iter()
            .find(|column| column_is_search_display_credit(column, columns))
            .or_else(|| columns.iter().find(|column| column_is_credit_fallback(column)))
            .map(|column| column.original_idx),
        // Playlist columns are role-split, so an album-only column must not
        // become the artist display fallback.
        SongRowSurface::Playlist => columns
            .iter()
            .find(|column| column_is_credit_fallback(column))
            .map(|column| column.original_idx),
    }
}

fn scoped_artist_display(column: &ScopedColumn<'_>) -> String {
    join_artist_segments(column.artist_segments())
}

fn is_artist_separator_text(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return true;
    }
    if trimmed
        .chars()
        .all(|ch| ch.is_ascii_punctuation() || ch.is_whitespace())
    {
        return true;
    }
    matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "and" | "x" | "feat." | "feat" | "ft." | "ft" | "with" | "vs." | "vs"
    )
}

fn scoped_artist_refs(column: &ScopedColumn<'_>) -> Vec<ParsedSongArtist> {
    let mut artists: Vec<ParsedSongArtist> = Vec::new();
    for segment in column.artist_segments() {
        for run in &segment.runs {
            let name = run.text.trim();
            if name.is_empty() {
                continue;
            }
            match run.browse_id.as_deref() {
                Some(browse_id) if browse_id.starts_with("UC") => {
                    if artists
                        .iter()
                        .any(|artist| artist.id.as_ref().is_some_and(|id| id.get_raw() == browse_id))
                    {
                        continue;
                    }
                    artists.push(ParsedSongArtist {
                        name: name.to_string(),
                        id: Some(ArtistChannelID::from_raw(browse_id.to_string())),
                    });
                }
                // Album and other endpoint refs are not artist references.
                Some(_) => {}
                None => {
                    if is_artist_separator_text(name) {
                        continue;
                    }
                    artists.push(ParsedSongArtist {
                        name: name.to_string(),
                        id: None,
                    });
                }
            }
        }
    }
    artists
}

fn scoped_duration(columns: &[ScopedColumn<'_>]) -> String {
    columns
        .iter()
        .flat_map(|column| column.line.bullet_segments.iter())
        .rfind(|segment| segment_is_unlinked_duration(segment))
        .map(SearchTextSegment::trimmed_text)
        .unwrap_or_default()
}

/// Choose the unique full flex column that carries the primary video endpoint,
/// retaining any unlinked suffix. Fall back to the original surface title slot.
fn scoped_song_title(
    columns: &[Option<SearchTextLine>],
    video_id: Option<&str>,
) -> (String, usize) {
    if let Some(video_id) = video_id {
        let mut matches = columns.iter().enumerate().filter(|(_, line)| {
            line.as_ref().is_some_and(|line| {
                line.runs
                    .iter()
                    .any(|run| run.video_id.as_deref() == Some(video_id))
            })
        });
        let first = matches.next();
        let second = matches.next();
        if let (Some((idx, line)), None) = (first, second) {
            let title = line
                .as_ref()
                .map(|line| line.text.trim().to_string())
                .unwrap_or_default();
            return (title, idx);
        }
        // Multiple columns claim the primary video endpoint. Neither candidate
        // is safe linked proof, so fall through to the conservative surface
        // title slot rather than guessing a column.
    }
    let title = columns
        .first()
        .and_then(|line| line.as_ref())
        .map(|line| line.text.trim().to_string())
        .unwrap_or_default();
    (title, 0)
}

/// Extract song metadata from responsive flex columns using scoped artist and
/// album references, retaining their original column positions.
pub(super) fn parse_scoped_song_metadata(
    columns: &[Option<SearchTextLine>],
    video_id: Option<&str>,
    surface: SongRowSurface,
) -> ScopedSongMetadata {
    let (title, title_idx) = scoped_song_title(columns, video_id);
    let columns = scoped_columns(columns, title_idx);
    let display_idx = scoped_artist_column(surface, &columns);

    let mut album_candidates: Vec<ParsedSongAlbum> = Vec::new();
    for column in &columns {
        // Only the scoped historical byline exception may keep a first-segment
        // album link as display credit. The exception is not tied to every
        // first populated column or to the chosen display column.
        let byline_credit =
            surface == SongRowSurface::Search && column_is_search_display_credit(column, &columns);
        for (position, segment) in column.segments.iter().enumerate() {
            if position == 0 && byline_credit {
                continue;
            }
            for album_id in segment_album_ids(segment) {
                if album_candidates
                    .iter()
                    .any(|album| album.id.get_raw() == album_id)
                {
                    continue;
                }
                album_candidates.push(ParsedSongAlbum {
                    name: segment.trimmed_text(),
                    id: AlbumID::from_raw(album_id),
                });
            }
        }
    }

    let album_conflict = album_candidates.len() > 1;
    let album = if album_candidates.len() == 1 {
        album_candidates.into_iter().next()
    } else {
        None
    };

    let display_column =
        display_idx.and_then(|idx| columns.iter().find(|column| column.original_idx == idx));
    let artist_display = display_column
        .map(scoped_artist_display)
        .unwrap_or_default();
    let mut artists = display_column.map(scoped_artist_refs).unwrap_or_default();
    if artists.is_empty() && !artist_display.is_empty() {
        artists.push(ParsedSongArtist {
            name: artist_display.clone(),
            id: None,
        });
    }

    ScopedSongMetadata {
        title,
        artist_display,
        artists,
        album,
        album_conflict,
        duration: scoped_duration(&columns),
    }
}

fn parse_untyped_top_result_metadata_line(
    line: Option<&SearchTextLine>,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    let Some(line) = line else {
        return (None, None, None, None);
    };

    let segments = line.bullet_segments.iter().collect_vec();
    let duration_idx = segments
        .iter()
        .rposition(|segment| is_duration_text(&segment.text));
    let duration = duration_idx
        .and_then(|idx| segments.get(idx))
        .map(|segment| segment.trimmed_text())
        .filter(|text| !text.is_empty());

    let metadata_segments = segments
        .into_iter()
        .enumerate()
        .filter_map(|(idx, segment)| (Some(idx) != duration_idx).then_some(segment))
        .collect_vec();

    if metadata_segments.is_empty() {
        return (None, None, duration, None);
    }

    let album_idx = metadata_segments
        .iter()
        .rposition(|segment| segment.first_browse_id_with_prefix(&["MP"]).is_some());

    if let Some(idx) = album_idx.filter(|idx| *idx > 0) {
        let artist = join_artist_segments(&metadata_segments[..idx]);
        let album = metadata_segments[idx].trimmed_text();
        return (
            (!artist.is_empty()).then_some(artist),
            (!album.is_empty()).then_some(album),
            duration,
            None,
        );
    }

    let artist = metadata_segments
        .first()
        .map(|segment| segment.trimmed_text())
        .filter(|text| !text.is_empty());
    let secondary = metadata_segments
        .get(1)
        .map(|segment| segment.trimmed_text())
        .filter(|text| !text.is_empty());

    let is_plays_like = |text: &str| {
        let lower = text.trim().to_ascii_lowercase();
        lower.contains("views")
            || lower.contains("monthly audience")
            || lower.contains("subscribers")
            || lower.contains("plays")
    };

    let (album, plays) = match secondary {
        Some(text) if is_plays_like(&text) => (None, Some(text)),
        Some(text) => (Some(text), None),
        None => (None, None),
    };

    (artist, album, duration, plays)
}

fn detail_values(line: Option<&SearchTextLine>, labels: &[&str]) -> Vec<String> {
    line.map(|line| {
        line.detail_segments(labels)
            .into_iter()
            .map(SearchTextSegment::trimmed_text)
            .filter(|text| !text.is_empty())
            .collect_vec()
    })
    .unwrap_or_default()
}

fn parse_album_metadata_line(line: Option<&SearchTextLine>) -> (AlbumType, String, String) {
    let Some(line) = line else {
        return (
            AlbumType::Album,
            "Unknown Artist".to_string(),
            "Unknown Year".to_string(),
        );
    };

    let album_type = line
        .first_segment_text()
        .and_then(|text| parse_album_type_label(&text))
        .unwrap_or(AlbumType::Album);
    let detail_segments = line.detail_segments(&["Album", "Single", "EP"]);
    let artist = detail_segments
        .first()
        .map(|segment| segment.trimmed_text())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "Unknown Artist".to_string());
    let year = detail_segments
        .get(1)
        .map(|segment| segment.trimmed_text())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "Unknown Year".to_string());
    (album_type, artist, year)
}

fn parse_top_result_type(row: &SearchRow) -> Option<TopResultType> {
    let first = row
        .first_metadata_line()
        .and_then(SearchTextLine::first_segment_text)?;
    let parsed = TopResultType::from_subtitle(&first);
    match (&row.source, parsed) {
        // A card subtitle without an explicit kind label starts with the
        // artist/credit, not a result kind. Do not turn that credit into a
        // synthetic Unknown(kind).
        (SearchRowSource::CardPrimary, TopResultType::Unknown(_)) => None,
        (SearchRowSource::CardPrimary, parsed) => Some(parsed),
        (_, TopResultType::Unknown(_)) => None,
        (_, parsed) => Some(parsed),
    }
}

fn parse_top_result_from_row(row: SearchRow) -> TopResult {
    if row.source == SearchRowSource::CardPrimary {
        let result_type = parse_top_result_type(&row);
        let browse_id = match result_type.as_ref() {
            Some(TopResultType::Artist) => row
                .root_browse_id
                .clone()
                .or_else(|| row.browse_id_with_prefix(&["UC"])),
            Some(TopResultType::Album(_)) => row
                .root_browse_id
                .clone()
                .or_else(|| row.browse_id_with_prefix(&["MP"])),
            Some(TopResultType::Playlist | TopResultType::Station) => row
                .root_browse_id
                .clone()
                .or_else(|| row.browse_id_with_prefix(&["VL", "PL", "RD"])),
            Some(TopResultType::Unknown(_)) if row.video_id.is_none() => row
                .root_browse_id
                .clone()
                .or_else(|| row.browse_id_with_prefix(&["VL", "PL", "RD"])),
            None if row.video_id.is_none() => row
                .root_browse_id
                .clone()
                .or_else(|| row.browse_id_with_prefix(&["VL", "PL", "RD"])),
            _ => row.root_browse_id.clone(),
        };
        let primary_line = row.first_metadata_line();
        let (artist, album, duration, plays, subscribers) = match result_type.as_ref() {
            Some(TopResultType::Artist) => (
                None,
                None,
                None,
                None,
                detail_values(primary_line, &["Artist"])
                    .into_iter()
                    .next()
                    .or_else(|| row.metadata_line(1).map(|line| line.text.trim().to_string())),
            ),
            Some(TopResultType::Album(_)) => {
                let (_, artist, _) = parse_album_metadata_line(primary_line);
                (
                    (artist != "Unknown Artist").then_some(artist),
                    None,
                    None,
                    None,
                    None,
                )
            }
            Some(TopResultType::Song) => {
                let (artist, album, duration) = parse_song_metadata_line(primary_line);
                (
                    (!artist.is_empty()).then_some(artist),
                    album.map(|album| album.name),
                    (!duration.is_empty()).then_some(duration),
                    None,
                    None,
                )
            }
            Some(TopResultType::Video) => {
                let details = detail_values(primary_line, &["Video"]);
                (
                    details.first().cloned(),
                    None,
                    details
                        .get(2)
                        .cloned()
                        .or_else(|| details.get(1).cloned()),
                    details
                        .get(1)
                        .cloned()
                        .filter(|text| is_views_like_text(text)),
                    None,
                )
            }
            Some(TopResultType::Playlist) => (
                detail_values(primary_line, &["Playlist"])
                    .into_iter()
                    .next(),
                None,
                None,
                None,
                None,
            ),
            Some(TopResultType::Station) => (
                None,
                None,
                None,
                None,
                detail_values(primary_line, &["Station"])
                    .into_iter()
                    .next(),
            ),
            Some(TopResultType::Podcast) | Some(TopResultType::Unknown(_)) | None => {
                let (artist, album, duration, plays) =
                    parse_untyped_top_result_metadata_line(primary_line);
                (artist, album, duration, plays, None)
            }
        };

        // Preserve a display byline for untyped/radio cards without using it
        // as the result kind. For playable cards the byline is the displayed
        // credit; for non-playable cards retain the original subtitle display.
        let byline = if result_type.is_none() {
            if row.video_id.is_some() {
                artist.clone()
            } else {
                row.first_metadata_line()
                    .map(|line| line.text.trim().to_string())
            }
        } else {
            None
        };

        return TopResult {
            result_name: row.title_text(),
            result_type,
            thumbnails: row.thumbnails,
            artist,
            album,
            duration,
            year: None,
            subscribers,
            plays,
            publisher: None,
            byline,
            browse_id,
            video_id: row.video_id,
        };
    }

    let result_name = row.title_text();
    let result_type = parse_top_result_type(&row);
    let mut subscribers = None;
    let mut publisher = None;
    let mut artist = None;
    let mut album = None;
    let mut duration = None;
    let mut year = None;
    let mut plays = None;
    let byline = None;

    match result_type.as_ref() {
        Some(TopResultType::Artist) => {
            subscribers = detail_values(row.first_metadata_line(), &["Artist"])
                .into_iter()
                .next();
        }
        Some(TopResultType::Album(_)) => {
            let (_, parsed_artist, parsed_year) =
                parse_album_metadata_line(row.first_metadata_line());
            artist = Some(parsed_artist);
            year = Some(parsed_year);
        }
        Some(TopResultType::Playlist) => {
            artist = detail_values(row.first_metadata_line(), &["Playlist"])
                .into_iter()
                .next();
        }
        Some(TopResultType::Song) => {
            let (parsed_artist, parsed_album, parsed_duration) =
                parse_song_metadata_line(row.first_metadata_line());
            artist = (!parsed_artist.is_empty()).then_some(parsed_artist);
            album = parsed_album.map(|album| album.name);
            duration = (!parsed_duration.is_empty()).then_some(parsed_duration);
            plays = row
                .metadata_line(1)
                .map(|line| line.text.trim().to_string());
        }
        Some(TopResultType::Video) => {
            let details = detail_values(row.first_metadata_line(), &["Video"]);
            artist = details.first().cloned();
            duration = details.get(2).cloned().or_else(|| details.get(1).cloned());
            plays = details
                .get(1)
                .cloned()
                .filter(|text| text.contains("views"));
        }
        Some(TopResultType::Station) => {
            subscribers = detail_values(row.first_metadata_line(), &["Station"])
                .into_iter()
                .next();
        }
        Some(TopResultType::Podcast) => {
            publisher = detail_values(row.first_metadata_line(), &["Podcast"])
                .into_iter()
                .next();
        }
        Some(TopResultType::Unknown(_)) | None => {
            let (parsed_artist, parsed_album, parsed_duration, parsed_plays) =
                parse_untyped_top_result_metadata_line(row.first_metadata_line());
            artist = parsed_artist.or_else(|| {
                row.first_metadata_line()
                    .and_then(|line| line.first_segment_text())
            });
            album = parsed_album;
            duration = parsed_duration;
            plays = parsed_plays.or_else(|| {
                row.metadata_line(1)
                    .map(|line| line.text.trim().to_string())
            });
        }
    }

    let browse_id = match result_type.as_ref() {
        Some(TopResultType::Artist) => row.browse_id_with_prefix(&["UC"]),
        Some(TopResultType::Album(_)) => row.browse_id_with_prefix(&["MP"]),
        Some(TopResultType::Playlist) | Some(TopResultType::Station) => {
            row.browse_id_with_prefix(&["VL", "PL", "RD"])
        }
        _ => row.root_browse_id.clone(),
    };

    TopResult {
        result_name,
        result_type,
        thumbnails: row.thumbnails,
        artist,
        album,
        duration,
        year,
        subscribers,
        plays,
        publisher,
        byline,
        browse_id,
        video_id: row.video_id,
    }
}

fn parse_artist_result_from_row(row: SearchRow) -> Result<SearchResultArtist> {
    let browse_id = row
        .browse_id_with_prefix(&["UC"])
        .map(ArtistChannelID::from_raw)
        .ok_or_else(|| {
            Error::other_code(0, "Artist search result missing browse id".to_string())
        })?;
    let subscribers = detail_values(row.first_metadata_line(), &["Artist"])
        .into_iter()
        .next();
    Ok(SearchResultArtist {
        artist: row.title_text(),
        subscribers,
        browse_id,
        thumbnails: row.thumbnails,
    })
}

fn parse_profile_result_from_row(row: SearchRow) -> Result<SearchResultProfile> {
    let profile_id = row.browse_id_with_prefix(&[]).ok_or_else(|| {
        Error::other_code(0, "Profile search result missing browse id".to_string())
    })?;
    Ok(SearchResultProfile {
        title: row.title_text(),
        username: detail_values(row.first_metadata_line(), &["Profile"])
            .into_iter()
            .next()
            .unwrap_or_default(),
        profile_id: UserChannelID::from_raw(profile_id),
        thumbnails: row.thumbnails,
    })
}

fn parse_album_result_from_row(row: SearchRow) -> Result<SearchResultAlbum> {
    let album_id = row
        .browse_id_with_prefix(&["MP"])
        .map(AlbumID::from_raw)
        .ok_or_else(|| Error::other_code(0, "Album search result missing browse id".to_string()))?;
    let (album_type, artist, year) = parse_album_metadata_line(row.first_metadata_line());
    Ok(SearchResultAlbum {
        title: row.title_text(),
        artist,
        year,
        explicit: if row.explicit {
            Explicit::IsExplicit
        } else {
            Explicit::NotExplicit
        },
        album_id,
        album_type,
        thumbnails: row.thumbnails,
    })
}

fn parse_song_result_from_row(row: SearchRow) -> Result<Option<SearchResultSong>> {
    if row.is_greyed_out() {
        return Ok(None);
    }
    let video_id = row
        .video_id
        .clone()
        .ok_or_else(|| Error::other_code(0, "Song search result missing video id".to_string()))?;
    let scoped = parse_scoped_song_metadata(
        &row.columns,
        Some(video_id.as_str()),
        SongRowSurface::Search,
    );
    Ok(Some(SearchResultSong {
        title: scoped.title,
        artist: scoped.artist_display,
        album: scoped.album,
        duration: scoped.duration,
        plays: row
            .metadata_line(1)
            .map(|line| line.text.trim().to_string())
            .unwrap_or_default(),
        explicit: if row.explicit {
            Explicit::IsExplicit
        } else {
            Explicit::NotExplicit
        },
        video_id: VideoID::from_raw(video_id),
        thumbnails: row.thumbnails,
    }))
}

fn parse_video_result_from_row(row: SearchRow) -> Result<Option<SearchResultVideo>> {
    if row.display_policy.as_deref() == Some("MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT") {
        return Ok(None);
    }

    let title = row.title_text();
    let details = detail_values(row.first_metadata_line(), &["Video", "Episode"]);
    let first_segment = row
        .first_metadata_line()
        .and_then(SearchTextLine::first_segment_text)
        .unwrap_or_default();
    let first_segment_raw = row
        .first_metadata_line()
        .and_then(|line| line.bullet_segments.first())
        .map(|segment| segment.text.clone())
        .unwrap_or_default();
    let first_segment_is_date = row
        .first_metadata_line()
        .and_then(|line| line.bullet_segments.first())
        .is_some_and(segment_is_episode_date);
    let video_id = row
        .video_id
        .clone()
        .ok_or_else(|| Error::other_code(0, "Video search result missing video id".to_string()))?;

    let is_episode_label = first_segment == "Episode";
    let is_video_label = first_segment == "Video";
    let is_podcast_episode =
        row.music_video_type.as_deref() == Some("MUSIC_VIDEO_TYPE_PODCAST_EPISODE");
    let is_episode = is_episode_label
        || is_podcast_episode
        || row.root_page_type == Some(YoutubeMusicPageType::Podcast)
        || (first_segment_is_date && details.get(1).is_some());

    if is_episode {
        let date = if row.live {
            EpisodeDate::Live
        } else {
            let date_text = if is_episode_label || first_segment_is_date {
                if first_segment_is_date {
                    first_segment.clone()
                } else {
                    details.first().cloned().unwrap_or_default()
                }
            } else {
                details
                    .first()
                    .filter(|text| is_episode_date_like(text))
                    .cloned()
                    .unwrap_or_default()
            };
            EpisodeDate::Recorded { date: date_text }
        };
        let channel_name = if is_episode_label || first_segment_is_date {
            details.get(1).cloned().unwrap_or_default()
        } else {
            details.first().cloned().unwrap_or_default()
        };
        return Ok(Some(SearchResultVideo::VideoEpisode {
            title,
            date,
            channel_name,
            episode_id: EpisodeID::from_raw(video_id),
            thumbnails: row.thumbnails,
        }));
    }

    let (views, length) = video_views_and_length(&details);
    let channel_name = if is_video_label {
        details.first().cloned().unwrap_or_default()
    } else {
        first_segment_raw.trim().to_string()
    };
    Ok(Some(SearchResultVideo::Video {
        title,
        channel_name,
        views,
        length,
        video_id: VideoID::from_raw(video_id),
        thumbnails: row.thumbnails,
    }))
}

fn parse_podcast_result_from_row(row: SearchRow) -> Result<SearchResultPodcast> {
    let podcast_id = row.browse_id_with_prefix(&[]).ok_or_else(|| {
        Error::other_code(0, "Podcast search result missing browse id".to_string())
    })?;
    Ok(SearchResultPodcast {
        title: row.title_text(),
        publisher: row
            .first_metadata_line()
            .and_then(|line| line.raw_segment_text(0))
            .unwrap_or_default(),
        podcast_id: PodcastID::from_raw(podcast_id),
        thumbnails: row.thumbnails,
    })
}

fn parse_episode_result_from_row(row: SearchRow) -> Result<SearchResultEpisode> {
    let first_line = row.first_metadata_line();
    let episode_id = row.video_id.clone().ok_or_else(|| {
        Error::other_code(0, "Episode search result missing video id".to_string())
    })?;
    let date = if row.live {
        EpisodeDate::Live
    } else {
        EpisodeDate::Recorded {
            date: first_line
                .and_then(|line| line.raw_segment_text(0))
                .map(|text| text.trim().to_string())
                .unwrap_or_default(),
        }
    };
    let channel_name = if row.live {
        first_line
            .and_then(|line| line.raw_segment_text(0))
            .map(|text| text.trim().to_string())
            .unwrap_or_default()
    } else {
        first_line
            .and_then(|line| line.raw_segment_text(1))
            .map(|text| text.trim().to_string())
            .unwrap_or_default()
    };

    Ok(SearchResultEpisode {
        title: row.title_text(),
        date,
        channel_name,
        episode_id: EpisodeID::from_raw(episode_id),
        thumbnails: row.thumbnails,
    })
}

fn parse_featured_playlist_result_from_row(row: SearchRow) -> Result<SearchResultFeaturedPlaylist> {
    let playlist_id = row
        .browse_id_with_prefix(&["VL", "PL", "RD"])
        .map(PlaylistID::from_raw)
        .ok_or_else(|| {
            Error::other_code(
                0,
                "Featured playlist search result missing browse id".to_string(),
            )
        })?;
    let details = detail_values(row.first_metadata_line(), &["Playlist"]);
    Ok(SearchResultFeaturedPlaylist {
        title: row.title_text(),
        author: details.first().cloned().unwrap_or_default(),
        songs: details.get(1).cloned().unwrap_or_default(),
        playlist_id,
        thumbnails: row.thumbnails,
    })
}

fn parse_community_playlist_result_from_row(
    row: SearchRow,
) -> Result<SearchResultCommunityPlaylist> {
    let playlist_id = row
        .browse_id_with_prefix(&["VL", "PL", "RD"])
        .map(PlaylistID::from_raw)
        .ok_or_else(|| {
            Error::other_code(
                0,
                "Community playlist search result missing browse id".to_string(),
            )
        })?;
    let details = detail_values(row.first_metadata_line(), &["Playlist"]);
    Ok(SearchResultCommunityPlaylist {
        title: row.title_text(),
        author: details.first().cloned().unwrap_or_default(),
        views: details.get(1).cloned().unwrap_or_default(),
        playlist_id,
        thumbnails: row.thumbnails,
    })
}

// Basic search responses currently wrap each responsive row in its own
// itemSectionRenderer instead of a titled musicShelfRenderer. These adapters
// intentionally inspect only the known section-list/wrapper levels; they do not
// recursively search for a first matching renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BasicWrappedRowKind {
    Song,
    Video,
    Episode,
    Artist,
    Album,
    PlaylistOrPodcast,
    Podcast,
    Profile,
    Unknown,
}

const BASIC_ROW_VIDEO_TYPE_OVERLAY: &str = "/musicResponsiveListItemRenderer/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType";
const BASIC_ROW_VIDEO_TYPE_TITLE: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/navigationEndpoint/watchEndpoint/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType";
const BASIC_ROW_ROOT_PAGE_TYPE: &str = "/musicResponsiveListItemRenderer/navigationEndpoint/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType";
const BASIC_ROW_ROOT_BROWSE_ID: &str =
    "/musicResponsiveListItemRenderer/navigationEndpoint/browseEndpoint/browseId";

fn basic_wrapped_row_kind(item: &mut impl JsonCrawler) -> BasicWrappedRowKind {
    // Destination pageType wins over display-only musicVideoType. Album rows
    // in older responses carry MUSIC_VIDEO_TYPE_ATV but are not playable songs.
    if let Ok(page_type) = item.borrow_value_pointer::<String>(BASIC_ROW_ROOT_PAGE_TYPE) {
        match page_type.as_str() {
            "MUSIC_PAGE_TYPE_ARTIST" => return BasicWrappedRowKind::Artist,
            "MUSIC_PAGE_TYPE_ALBUM" => return BasicWrappedRowKind::Album,
            "MUSIC_PAGE_TYPE_PLAYLIST" | "MUSIC_PAGE_TYPE_PODCAST" => {
                return BasicWrappedRowKind::PlaylistOrPodcast;
            }
            "MUSIC_PAGE_TYPE_PODCAST_SHOW_DETAIL_PAGE" => return BasicWrappedRowKind::Podcast,
            "MUSIC_PAGE_TYPE_USER_CHANNEL" => return BasicWrappedRowKind::Profile,
            _ => {}
        }
    }

    if let Some(music_video_type) = parse_music_video_type(item) {
        return match music_video_type.as_str() {
            "MUSIC_VIDEO_TYPE_ATV" => BasicWrappedRowKind::Song,
            "MUSIC_VIDEO_TYPE_OMV" | "MUSIC_VIDEO_TYPE_UGC" => BasicWrappedRowKind::Video,
            "MUSIC_VIDEO_TYPE_PODCAST_EPISODE" => BasicWrappedRowKind::Episode,
            _ => BasicWrappedRowKind::Unknown,
        };
    }

    match item
        .borrow_value_pointer::<String>(BASIC_ROW_ROOT_BROWSE_ID)
        .ok()
        .as_deref()
    {
        Some(id) if id.starts_with("MPRE") => BasicWrappedRowKind::Album,
        Some(id) if id.starts_with("UC") => BasicWrappedRowKind::Artist,
        Some(id) if id.starts_with("VL") || id.starts_with("PL") || id.starts_with("RD") => {
            BasicWrappedRowKind::PlaylistOrPodcast
        }
        _ if item.path_exists("/musicResponsiveListItemRenderer/playlistItemData/videoId") => {
            BasicWrappedRowKind::Song
        }
        _ => BasicWrappedRowKind::Unknown,
    }
}

fn top_result_from_song(song: SearchResultSong) -> TopResult {
    TopResult {
        result_name: song.title,
        result_type: Some(TopResultType::Song),
        thumbnails: song.thumbnails,
        artist: Some(song.artist),
        album: song.album.map(|album| album.name),
        duration: (!song.duration.is_empty()).then_some(song.duration),
        year: None,
        subscribers: None,
        plays: (!song.plays.is_empty()).then_some(song.plays),
        publisher: None,
        byline: None,
        browse_id: None,
        video_id: Some(song.video_id.get_raw().to_string()),
    }
}

fn top_result_from_video(video: SearchResultVideo) -> TopResult {
    match video {
        SearchResultVideo::Video {
            title,
            channel_name,
            video_id,
            views,
            length,
            thumbnails,
        } => TopResult {
            result_name: title,
            result_type: Some(TopResultType::Video),
            thumbnails,
            artist: Some(channel_name),
            album: None,
            duration: (!length.is_empty()).then_some(length),
            year: None,
            subscribers: None,
            plays: (!views.is_empty()).then_some(views),
            publisher: None,
            byline: None,
            browse_id: None,
            video_id: Some(video_id.get_raw().to_string()),
        },
        SearchResultVideo::VideoEpisode {
            title,
            channel_name,
            episode_id,
            thumbnails,
            ..
        } => TopResult {
            result_name: title,
            result_type: Some(TopResultType::Video),
            thumbnails,
            artist: Some(channel_name),
            album: None,
            duration: None,
            year: None,
            subscribers: None,
            plays: None,
            publisher: None,
            byline: None,
            browse_id: None,
            video_id: Some(episode_id.get_raw().to_string()),
        },
    }
}

fn parse_card_child_top_result(mut child: JsonCrawlerBorrowed<'_>) -> Result<Option<TopResult>> {
    match basic_wrapped_row_kind(&mut child) {
        BasicWrappedRowKind::Song => Ok(
            parse_song_search_result_from_music_shelf_contents(child)?.map(top_result_from_song),
        ),
        BasicWrappedRowKind::Video | BasicWrappedRowKind::Episode => Ok(
            parse_video_search_result_from_music_shelf_contents(child)?.map(top_result_from_video),
        ),
        _ => parse_top_result_from_music_shelf_contents(child),
    }
}

#[derive(Default)]
struct BasicSearchResultsBuilder {
    top_results: Vec<TopResult>,
    artists: Vec<SearchResultArtist>,
    albums: Vec<SearchResultAlbum>,
    featured_playlists: Vec<SearchResultFeaturedPlaylist>,
    community_playlists: Vec<BasicSearchResultCommunityPlaylist>,
    songs: Vec<SearchResultSong>,
    videos: Vec<SearchResultVideo>,
    podcasts: Vec<SearchResultPodcast>,
    episodes: Vec<SearchResultEpisode>,
    profiles: Vec<SearchResultProfile>,
}

impl BasicSearchResultsBuilder {
    fn finish(self) -> SearchResults {
        SearchResults {
            top_results: self.top_results,
            artists: self.artists,
            albums: self.albums,
            featured_playlists: self.featured_playlists,
            community_playlists: self.community_playlists,
            songs: self.songs,
            videos: self.videos,
            podcasts: self.podcasts,
            episodes: self.episodes,
            profiles: self.profiles,
        }
    }

    fn append_card_shelf(&mut self, mut card: JsonCrawlerBorrowed<'_>) -> Result<()> {
        let primary = parse_top_result_from_row(parse_card_primary_row(
            card.borrow_pointer("")?,
        )?);
        self.top_results.push(primary);

        // Card children are ordinary responsive rows on the card surface.
        // Keep their historical top_results slot, but derive metadata through
        // the scoped song/video extractors so artist, duration, views and IDs
        // are preserved.
        if let Ok(mut contents) = card.navigate_pointer("/contents") {
            for child in contents.try_iter_mut()? {
                if child.path_exists(MRLIR) {
                    if let Some(result) = parse_card_child_top_result(child)? {
                        self.top_results.push(result);
                    }
                }
            }
        }
        Ok(())
    }

    fn append_wrapped_row(&mut self, mut item: JsonCrawlerBorrowed<'_>) -> Result<()> {
        match basic_wrapped_row_kind(&mut item) {
            BasicWrappedRowKind::Song => {
                if let Some(song) =
                    parse_song_search_result_from_music_shelf_contents(item)?
                {
                    self.songs.push(song);
                }
            }
            BasicWrappedRowKind::Video => {
                if let Some(video) =
                    parse_video_search_result_from_music_shelf_contents(item)?
                {
                    self.videos.push(video);
                }
            }
            BasicWrappedRowKind::Episode => self
                .episodes
                .push(parse_episode_search_result_from_music_shelf_contents(item)?),
            BasicWrappedRowKind::Artist => self
                .artists
                .push(parse_artist_search_result_from_music_shelf_contents(item)?),
            BasicWrappedRowKind::Album => self
                .albums
                .push(parse_album_search_result_from_music_shelf_contents(item)?),
            BasicWrappedRowKind::PlaylistOrPodcast => self
                .community_playlists
                .push(parse_community_playlist_basic_search_result_from_music_shelf_contents(item)?),
            BasicWrappedRowKind::Podcast => self
                .podcasts
                .push(parse_podcast_search_result_from_music_shelf_contents(item)?),
            BasicWrappedRowKind::Profile => self
                .profiles
                .push(parse_profile_search_result_from_music_shelf_contents(item)?),
            BasicWrappedRowKind::Unknown => {
                #[cfg(feature = "debug-logging")]
                eprintln!("WARNING: unmapped basic search result row skipped");
            }
        }
        Ok(())
    }

    fn append_shelf(&mut self, mut category: JsonCrawlerBorrowed<'_>) -> Result<()> {
        match category.take_value_pointer::<SearchResultType>(TITLE_TEXT)? {
            SearchResultType::TopResult => {
                self.top_results.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .filter_map(|r| parse_top_result_from_music_shelf_contents(r).transpose())
                        .collect::<Result<Vec<TopResult>>>()?,
                );
            }
            SearchResultType::Artists => {
                self.artists.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .map(|r| parse_artist_search_result_from_music_shelf_contents(r))
                        .collect::<Result<Vec<SearchResultArtist>>>()?,
                );
            }
            SearchResultType::Albums => {
                self.albums.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .map(|r| parse_album_search_result_from_music_shelf_contents(r))
                        .collect::<Result<Vec<SearchResultAlbum>>>()?,
                );
            }
            SearchResultType::FeaturedPlaylists => {
                self.featured_playlists.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .map(|r| parse_featured_playlist_search_result_from_music_shelf_contents(r))
                        .collect::<Result<Vec<SearchResultFeaturedPlaylist>>>()?,
                );
            }
            SearchResultType::CommunityPlaylists => {
                self.community_playlists.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .map(|r| {
                            parse_community_playlist_basic_search_result_from_music_shelf_contents(
                                r,
                            )
                        })
                        .collect::<Result<Vec<BasicSearchResultCommunityPlaylist>>>()?,
                );
            }
            SearchResultType::Songs => {
                self.songs.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .filter_map(|r| {
                            parse_song_search_result_from_music_shelf_contents(r).transpose()
                        })
                        .collect::<Result<Vec<SearchResultSong>>>()?,
                );
            }
            SearchResultType::Videos => {
                self.videos.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .filter_map(|r| {
                            parse_video_search_result_from_music_shelf_contents(r).transpose()
                        })
                        .collect::<Result<Vec<SearchResultVideo>>>()?,
                );
            }
            SearchResultType::Podcasts => {
                self.podcasts.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .map(|r| parse_podcast_search_result_from_music_shelf_contents(r))
                        .collect::<Result<Vec<SearchResultPodcast>>>()?,
                );
            }
            SearchResultType::Episodes => {
                self.episodes.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .map(|r| parse_episode_search_result_from_music_shelf_contents(r))
                        .collect::<Result<Vec<SearchResultEpisode>>>()?,
                );
            }
            SearchResultType::Profiles => {
                self.profiles.extend(
                    category
                        .navigate_pointer("/contents")?
                        .try_iter_mut()?
                        .map(|r| parse_profile_search_result_from_music_shelf_contents(r))
                        .collect::<Result<Vec<SearchResultProfile>>>()?,
                );
            }
            SearchResultType::Unknown => {
                // Silently skip unknown section types (e.g. "Listen again",
                // future YTM additions).
            }
            SearchResultType::MoreResults => {
                if let Ok(mut contents) = category.navigate_pointer("/contents") {
                    for item in contents.try_iter_mut()? {
                        self.append_wrapped_row(item)?;
                    }
                }
            }
        }
        Ok(())
    }
}

fn parse_basic_search_result_from_section_list_contents(
    section_list_contents: BasicSearchSectionListContents,
) -> Result<SearchResults> {
    let mut builder = BasicSearchResultsBuilder::default();

    for item in section_list_contents.0.try_into_iter()? {
        if item.path_exists(MUSIC_CARD_SHELF) {
            let mut card = item.navigate_pointer(MUSIC_CARD_SHELF)?;
            builder.append_card_shelf(card.borrow_pointer("")?)?;
        } else if item.path_exists(MUSIC_SHELF) {
            let mut shelf = item.navigate_pointer(MUSIC_SHELF)?;
            builder.append_shelf(shelf.borrow_pointer("")?)?;
        } else if let Ok(mut contents) = item.navigate_pointer("/itemSectionRenderer/contents") {
            for child in contents.try_iter_mut()? {
                if child.path_exists(MUSIC_CARD_SHELF) {
                    let mut card = child.navigate_pointer(MUSIC_CARD_SHELF)?;
                    builder.append_card_shelf(card.borrow_pointer("")?)?;
                } else if child.path_exists(MUSIC_SHELF) {
                    let mut shelf = child.navigate_pointer(MUSIC_SHELF)?;
                    builder.append_shelf(shelf.borrow_pointer("")?)?;
                } else if child.path_exists(MRLIR) {
                    builder.append_wrapped_row(child)?;
                }
            }
        }
    }

    Ok(builder.finish())
}

// TODO: Tests
fn parse_top_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<Option<TopResult>> {
    // This is the "More from YouTube" seperator
    if music_shelf_contents.path_exists("/messageRenderer") {
        return Ok(None);
    };
    let row = parse_music_shelf_row(music_shelf_contents, SearchRowSource::CardChild)?;
    // Unavailable rows have no usable identity; skip them before title parsing.
    if row.is_greyed_out() {
        return Ok(None);
    }
    Ok(Some(parse_top_result_from_row(row)))
}
// TODO: Type safety
// TODO: Tests
fn parse_artist_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultArtist> {
    parse_artist_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}

// TODO: Type safety
// TODO: Tests
fn parse_profile_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultProfile> {
    parse_profile_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}

// TODO: Type safety
// TODO: Tests
fn parse_album_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultAlbum> {
    parse_album_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}
fn parse_song_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<Option<SearchResultSong>> {
    parse_song_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}
// TODO: Type safety
// TODO: Tests
fn parse_video_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<Option<SearchResultVideo>> {
    parse_video_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}
// TODO: Type safety
// TODO: Tests
fn parse_podcast_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultPodcast> {
    parse_podcast_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}
// TODO: Type safety
// TODO: Tests
fn parse_episode_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultEpisode> {
    parse_episode_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}
// TODO: Type safety
// TODO: Tests
fn parse_featured_playlist_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultFeaturedPlaylist> {
    parse_featured_playlist_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}
fn parse_community_playlist_basic_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<BasicSearchResultCommunityPlaylist> {
    let result_type: YoutubeMusicPageType = music_shelf_contents
        .borrow_value_pointer(concatcp!(MRLIR, NAVIGATION_BROWSE, PAGE_TYPE))?;
    let result = match result_type {
        YoutubeMusicPageType::Podcast => BasicSearchResultCommunityPlaylist::Podcast(
            parse_podcast_search_result_from_music_shelf_contents(music_shelf_contents)?,
        ),
        YoutubeMusicPageType::Playlist => BasicSearchResultCommunityPlaylist::Playlist(
            parse_community_playlist_search_result_from_music_shelf_contents(music_shelf_contents)?,
        ),
    };
    Ok(result)
}
fn parse_community_playlist_search_result_from_music_shelf_contents(
    music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultCommunityPlaylist> {
    parse_community_playlist_result_from_row(parse_music_shelf_row(
        music_shelf_contents,
        SearchRowSource::MusicShelfRow,
    )?)
}

fn parse_playlist_search_result_from_music_shelf_contents(
    mut music_shelf_contents: JsonCrawlerBorrowed<'_>,
) -> Result<SearchResultPlaylist> {
    let result_type: YoutubeMusicPageType = music_shelf_contents
        .borrow_value_pointer(concatcp!(MRLIR, NAVIGATION_BROWSE, PAGE_TYPE))?;

    // Search result for this query can be Podcast or Playlist.
    match result_type {
        YoutubeMusicPageType::Podcast => {
            let res = parse_podcast_search_result_from_music_shelf_contents(music_shelf_contents)?;
            Ok(SearchResultPlaylist::Podcast(res))
        }
        YoutubeMusicPageType::Playlist => {
            // The playlist search contains a mix of Community and Featured playlists.
            let playlist_params: PlaylistEndpointParams =
                music_shelf_contents.take_value_pointer(concatcp!(
                    MRLIR,
                    PLAY_BUTTON,
                    "/playNavigationEndpoint/watchPlaylistEndpoint/params"
                ))?;
            let playlist = match playlist_params {
                PlaylistEndpointParams::Featured => {
                    let res = parse_featured_playlist_search_result_from_music_shelf_contents(
                        music_shelf_contents,
                    )?;
                    SearchResultPlaylist::Featured(res)
                }
                PlaylistEndpointParams::Community => {
                    let res = parse_community_playlist_search_result_from_music_shelf_contents(
                        music_shelf_contents,
                    )?;
                    SearchResultPlaylist::Community(res)
                }
            };
            Ok(playlist)
        }
    }
}

struct FilteredSearchSectionContents(JsonCrawlerOwned);
struct FilteredSearchMusicShelfContents {
    containers: Vec<JsonCrawlerOwned>,
    continuation: Option<ContinuationParams<'static>>,
}
struct BasicSearchSectionListContents(JsonCrawlerOwned);

const ITEM_SECTION_CONTENTS: &str = "/itemSectionRenderer/contents";

fn is_ambiguous_filtered_owners() -> Error {
    Error::other_code(
        0,
        "Ambiguous filtered search result containers: multiple result owners cannot be paired with one continuation token".to_owned(),
    )
}

fn container_has_responsive_rows(container: &mut impl JsonCrawler) -> Result<bool> {
    for item in container.try_iter_mut()? {
        if item.path_exists(MRLIR) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn container_has_search_results(container: &mut impl JsonCrawler) -> Result<bool> {
    for item in container.try_iter_mut()? {
        if item.path_exists(MRLIR) || item.path_exists(MUSIC_SHELF) || item.path_exists(MUSIC_CARD_SHELF)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Returns true only when no known result container exists. Suggestions and
/// message renderers do not make a response empty when a shelf/row is present.
fn search_section_list_has_results(section_list: &mut JsonCrawlerOwned) -> Result<bool> {
    for item in section_list.try_iter_mut()? {
        if item.path_exists(MUSIC_CARD_SHELF) || item.path_exists(MUSIC_SHELF) {
            return Ok(true);
        }
        if let Ok(mut contents) = item.navigate_pointer(ITEM_SECTION_CONTENTS) {
            if container_has_search_results(&mut contents)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

// In this case, we've searched and had no results found.
// Suggestions without a result container are still genuine no-results.
fn take_optional_continuation(
    shelf: &mut impl JsonCrawler,
) -> Result<Option<ContinuationParams<'static>>> {
    if shelf.path_exists(CONTINUATION_PARAMS) {
        Ok(Some(shelf.take_value_pointer(CONTINUATION_PARAMS)?))
    } else {
        Ok(None)
    }
}

fn get_filtered_search_continuation_music_shelf_contents_and_params(
    crawler: JsonCrawlerOwned,
) -> Result<(
    FilteredSearchMusicShelfContents,
    Option<ContinuationParams<'static>>,
)> {
    let mut music_shelf = crawler.navigate_pointer(MUSIC_SHELF_CONTINUATION)?;
    let continuation_params = take_optional_continuation(&mut music_shelf)?;
    let contents = music_shelf.navigate_pointer("/contents")?;
    Ok((
        FilteredSearchMusicShelfContents {
            containers: vec![contents],
            continuation: continuation_params.clone(),
        },
        continuation_params,
    ))
}
fn section_list_contents_is_empty(
    section_contents: &mut BasicSearchSectionListContents,
) -> Result<bool> {
    Ok(!search_section_list_has_results(&mut section_contents.0)?)
}
impl<'a, S: UnfilteredSearchType> TryFrom<ProcessedResult<'a, SearchQuery<'a, S>>>
    for BasicSearchSectionListContents
{
    type Error = Error;
    fn try_from(value: ProcessedResult<SearchQuery<'a, S>>) -> Result<Self> {
        let json_crawler: JsonCrawlerOwned = value.into();
        let section_list_contents = json_crawler.navigate_pointer(concatcp!(
            "/contents/tabbedSearchResultsRenderer",
            TAB_CONTENT,
            SECTION_LIST
        ))?;
        Ok(BasicSearchSectionListContents(section_list_contents))
    }
}
impl<'a, F: FilteredSearchType> TryFrom<ProcessedResult<'a, SearchQuery<'a, FilteredSearch<F>>>>
    for FilteredSearchSectionContents
{
    type Error = Error;
    fn try_from(value: ProcessedResult<SearchQuery<'a, FilteredSearch<F>>>) -> Result<Self> {
        let json_crawler: JsonCrawlerOwned = value.into();
        let section_contents = json_crawler.navigate_pointer(concatcp!(
            "/contents/tabbedSearchResultsRenderer",
            TAB_CONTENT,
            SECTION_LIST,
        ))?;
        Ok(FilteredSearchSectionContents(section_contents))
    }
}
impl TryFrom<FilteredSearchSectionContents> for FilteredSearchMusicShelfContents {
    type Error = Error;
    fn try_from(
        value: FilteredSearchSectionContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        let mut shelf_owners = Vec::new();
        let mut row_containers = Vec::new();
        for item in value.0.try_into_iter()? {
            if item.path_exists(MUSIC_SHELF) {
                let mut shelf = item.navigate_pointer(MUSIC_SHELF)?;
                let continuation = take_optional_continuation(&mut shelf)?;
                let mut contents = shelf.navigate_pointer("/contents")?;
                if container_has_responsive_rows(&mut contents)? {
                    shelf_owners.push((contents, continuation));
                }
                continue;
            }
            if !item.path_exists(ITEM_SECTION_CONTENTS) {
                continue;
            }
            let mut contents = item.navigate_pointer(ITEM_SECTION_CONTENTS)?;
            let mut nested_shelf_indices = Vec::new();
            let mut has_direct_rows = false;
            for (index, child) in contents.try_iter_mut()?.enumerate() {
                if child.path_exists(MUSIC_SHELF) {
                    nested_shelf_indices.push(index);
                } else if child.path_exists(MRLIR) {
                    has_direct_rows = true;
                }
            }

            if nested_shelf_indices.len() > 1
                || (!nested_shelf_indices.is_empty() && has_direct_rows)
            {
                return Err(is_ambiguous_filtered_owners());
            }
            if let Some(index) = nested_shelf_indices.first().copied() {
                let mut shelf = contents.navigate_pointer(format!("/{index}{MUSIC_SHELF}"))?;
                let continuation = take_optional_continuation(&mut shelf)?;
                let mut shelf_contents = shelf.navigate_pointer("/contents")?;
                if container_has_responsive_rows(&mut shelf_contents)? {
                    shelf_owners.push((shelf_contents, continuation));
                }
            } else if has_direct_rows {
                row_containers.push(contents);
            }
        }

        if shelf_owners.len() > 1 || (!shelf_owners.is_empty() && !row_containers.is_empty()) {
            return Err(is_ambiguous_filtered_owners());
        }
        if let Some((contents, continuation)) = shelf_owners.pop() {
            return Ok(FilteredSearchMusicShelfContents {
                containers: vec![contents],
                continuation,
            });
        }
        Ok(FilteredSearchMusicShelfContents {
            containers: row_containers,
            continuation: None,
        })
    }
}

impl FilteredSearchMusicShelfContents {
    fn try_map_rows<T>(
        &mut self,
        mut parse: impl FnMut(JsonCrawlerBorrowed<'_>) -> Result<T>,
    ) -> Result<Vec<T>> {
        let mut results = Vec::new();
        for container in &mut self.containers {
            for item in container.try_iter_mut()? {
                if item.path_exists(MRLIR) {
                    results.push(parse(item)?);
                }
            }
        }
        Ok(results)
    }

    fn try_filter_map_rows<T>(
        &mut self,
        mut parse: impl FnMut(JsonCrawlerBorrowed<'_>) -> Result<Option<T>>,
    ) -> Result<Vec<T>> {
        let mut results = Vec::new();
        for container in &mut self.containers {
            for item in container.try_iter_mut()? {
                if item.path_exists(MRLIR) {
                    if let Some(result) = parse(item)? {
                        results.push(result);
                    }
                }
            }
        }
        Ok(results)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultAlbum> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_album_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultProfile> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_profile_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultArtist> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_artist_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultSong> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_filter_map_rows(parse_song_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultVideo> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_filter_map_rows(parse_video_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultEpisode> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_episode_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultPodcast> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_podcast_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultPlaylist> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_playlist_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultCommunityPlaylist> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_community_playlist_search_result_from_music_shelf_contents)
    }
}
impl TryFrom<FilteredSearchMusicShelfContents> for Vec<SearchResultFeaturedPlaylist> {
    type Error = Error;
    fn try_from(
        mut value: FilteredSearchMusicShelfContents,
    ) -> std::prelude::v1::Result<Self, Self::Error> {
        // TODO: Make this a From method.
        value.try_map_rows(parse_featured_playlist_search_result_from_music_shelf_contents)
    }
}
impl<'a, S: UnfilteredSearchType> ParseFrom<SearchQuery<'a, S>> for SearchResults {
    fn parse_from(p: ProcessedResult<SearchQuery<'a, S>>) -> crate::Result<Self> {
        let mut section_list_contents = BasicSearchSectionListContents::try_from(p)?;
        if section_list_contents_is_empty(&mut section_list_contents)? {
            return Ok(Self::default());
        }
        parse_basic_search_result_from_section_list_contents(section_list_contents)
    }
}

impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<ArtistsFilter>>>
    for Vec<SearchResultArtist>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<ArtistsFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<ArtistsFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<ProfilesFilter>>>
    for Vec<SearchResultProfile>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<ProfilesFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<ProfilesFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<AlbumsFilter>>>
    for Vec<SearchResultAlbum>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<AlbumsFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<AlbumsFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<SongsFilter>>>
    for Vec<SearchResultSong>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<SongsFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<SongsFilter>>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<VideosFilter>>>
    for Vec<SearchResultVideo>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<VideosFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<VideosFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<EpisodesFilter>>>
    for Vec<SearchResultEpisode>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<EpisodesFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<EpisodesFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<PodcastsFilter>>>
    for Vec<SearchResultPodcast>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<PodcastsFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<PodcastsFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<CommunityPlaylistsFilter>>>
    for Vec<SearchResultPlaylist>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<CommunityPlaylistsFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<CommunityPlaylistsFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<FeaturedPlaylistsFilter>>>
    for Vec<SearchResultFeaturedPlaylist>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<FeaturedPlaylistsFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<FeaturedPlaylistsFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}
impl<'a> ParseFromContinuable<SearchQuery<'a, FilteredSearch<PlaylistsFilter>>>
    for Vec<SearchResultPlaylist>
{
    fn parse_from_continuable(
        p: ProcessedResult<SearchQuery<'a, FilteredSearch<PlaylistsFilter>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let contents = FilteredSearchMusicShelfContents::try_from(
            FilteredSearchSectionContents::try_from(p)?,
        )?;
        let continuation_params = contents.continuation.clone();
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<
            GetContinuationsQuery<'_, SearchQuery<'a, FilteredSearch<PlaylistsFilter>>>,
        >,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let crawler: JsonCrawlerOwned = p.into();
        let (contents, continuation_params) =
            get_filtered_search_continuation_music_shelf_contents_and_params(crawler)?;
        let results = contents.try_into()?;
        Ok((results, continuation_params))
    }
}

impl<'a> ParseFrom<GetSearchSuggestionsQuery<'a>> for Vec<SearchSuggestion> {
    fn parse_from(p: ProcessedResult<GetSearchSuggestionsQuery<'a>>) -> crate::Result<Self> {
        let json_crawler: JsonCrawlerOwned = p.into();
        let mut suggestions = json_crawler
            .navigate_pointer("/contents/0/searchSuggestionsSectionRenderer/contents")?;
        let mut results = Vec::new();
        for mut s in suggestions.try_iter_mut()? {
            let mut runs = Vec::new();
            if let Ok(mut search_suggestion) =
                s.borrow_pointer("/searchSuggestionRenderer/suggestion/runs")
            {
                for mut r in search_suggestion.try_iter_mut()? {
                    if let Ok(true) = r.take_value_pointer("/bold") {
                        runs.push(r.take_value_pointer("/text").map(TextRun::Bold)?)
                    } else {
                        runs.push(r.take_value_pointer("/text").map(TextRun::Normal)?)
                    }
                }
                results.push(SearchSuggestion::new(SuggestionType::Prediction, runs))
            } else {
                for mut r in s
                    .borrow_pointer("/historySuggestionRenderer/suggestion/runs")?
                    .try_iter_mut()?
                {
                    if let Ok(true) = r.take_value_pointer("/bold") {
                        runs.push(r.take_value_pointer("/text").map(TextRun::Bold)?)
                    } else {
                        runs.push(r.take_value_pointer("/text").map(TextRun::Normal)?)
                    }
                }
                results.push(SearchSuggestion::new(SuggestionType::History, runs))
            }
        }
        Ok(results)
    }
}
