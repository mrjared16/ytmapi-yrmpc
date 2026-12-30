use super::{
    DESCRIPTION_SHELF_RUNS, EpisodeDate, EpisodeDuration, ParseFrom, ParsedSongAlbum,
    ParsedUploadArtist, ParsedUploadSongAlbum, ProcessedResult, TITLE_TEXT, TWO_COLUMN,
    fixed_column_item_pointer, flex_column_item_pointer, parse_flex_column_item,
    parse_library_management_items_from_menu, parse_upload_song_album, parse_upload_song_artists,
};
use crate::common::{
    ApiOutcome, ArtistChannelID, ContinuationParams, EpisodeID, Explicit, LibraryManager,
    LikeStatus, PlaylistID, SetVideoID, Thumbnail, UploadEntityID, VideoID, YoutubeID,
};
use crate::continuations::ParseFromContinuable;
use crate::nav_consts::{
    APPEND_CONTINUATION_ITEMS, BADGE_LABEL, CONTENT, CONTINUATION_RENDERER_COMMAND,
    DELETION_ENTITY_ID, DISPLAY_POLICY, FACEPILE_AVATAR_URL, FACEPILE_TEXT, LIVE_BADGE_LABEL,
    MENU_ITEMS, MENU_LIKE_STATUS, MRLIR, MUSIC_PLAYLIST_SHELF, NAVIGATION_BROWSE_ID,
    NAVIGATION_PLAYLIST_ID, NAVIGATION_VIDEO_ID, NAVIGATION_VIDEO_TYPE, PLAY_BUTTON,
    PLAYLIST_PANEL_CONTINUATION, PPR, RADIO_CONTINUATION_PARAMS, RESPONSIVE_HEADER, RUN_TEXT,
    SECOND_SUBTITLE_RUNS, SECONDARY_SECTION_LIST_RENDERER, SECTION_LIST_ITEM, TAB_CONTENT,
    TEXT_RUN, TEXT_RUN_TEXT, THUMBNAIL, THUMBNAILS, WATCH_NEXT_CONTENT, WATCH_VIDEO_ID,
};
use crate::query::playlist::{
    CreatePlaylistType, GetPlaylistDetailsQuery, GetWatchPlaylistQueryID, PrivacyStatus,
    SpecialisedQuery,
};
use crate::query::{
    AddPlaylistItemsQuery, CreatePlaylistQuery, DeletePlaylistQuery, EditPlaylistQuery,
    GetPlaylistTracksQuery, GetWatchPlaylistQuery, RemovePlaylistItemsQuery,
};
use crate::youtube_enums::YoutubeMusicVideoType;
use crate::{Error, Result};
use const_format::concatcp;
use json_crawler::{JsonCrawler, JsonCrawlerIterator, JsonCrawlerOwned};
use serde::{Deserialize, Serialize};

#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
#[non_exhaustive]
pub struct GetPlaylistDetails {
    pub id: PlaylistID<'static>,
    // NOTE: Only present on personal (library) playlists??
    // NOTE: May not be present on old version of API also.
    pub privacy: Option<PrivacyStatus>,
    pub title: String,
    pub description: Option<String>,
    pub author: String,
    pub author_avatar_url: Option<String>,
    pub year: String,
    pub duration: String,
    pub track_count_text: String,
    // NOTE: Seem to be unable to distinguish when views is optional.
    pub views: Option<String>,
    pub thumbnails: Vec<Thumbnail>,
}
#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
/// Provides a SetVideoID and VideoID for each video added to the playlist.
// Intentionally not marked non_exhaustive - not expecting this to change.
pub struct AddPlaylistItem {
    pub video_id: VideoID<'static>,
    pub set_video_id: SetVideoID<'static>,
}
#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
#[non_exhaustive]
pub struct WatchPlaylistTrack {
    pub title: String,
    pub author: String,
    pub duration: String,
    pub thumbnails: Vec<Thumbnail>,
    pub video_id: VideoID<'static>,
}

#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
#[non_exhaustive]
// Could this alternatively be Result<Song>?
// May need to be enum to track 'Not Available' case.
pub struct PlaylistSong {
    pub video_id: VideoID<'static>,
    pub track_no: usize,
    pub album: ParsedSongAlbum,
    pub duration: String,
    /// Some songs may not have library management features. There could be
    /// various resons for this.
    pub library_management: Option<LibraryManager>,
    pub title: String,
    pub artists: Vec<super::ParsedSongArtist>,
    // TODO: Song like feedback tokens.
    pub like_status: LikeStatus,
    pub thumbnails: Vec<Thumbnail>,
    pub explicit: Explicit,
    pub is_available: bool,
    /// Id of the playlist that will get created when pressing 'Start Radio'.
    pub playlist_id: PlaylistID<'static>,
}

#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
pub enum PlaylistItem {
    Song(PlaylistSong),
    Video(PlaylistVideo),
    Episode(PlaylistEpisode),
    UploadSong(PlaylistUploadSong),
}

#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
#[non_exhaustive]
pub struct PlaylistVideo {
    pub video_id: VideoID<'static>,
    pub track_no: usize,
    pub duration: String,
    pub title: String,
    // Could be 'ParsedVideoChannel'
    pub channel_name: String,
    pub channel_id: ArtistChannelID<'static>,
    // TODO: Song like feedback tokens.
    pub like_status: LikeStatus,
    pub thumbnails: Vec<Thumbnail>,
    pub is_available: bool,
    /// Id of the playlist that will get created when pressing 'Start Radio'.
    pub playlist_id: PlaylistID<'static>,
}

#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
#[non_exhaustive]
pub struct PlaylistEpisode {
    pub episode_id: EpisodeID<'static>,
    pub track_no: usize,
    pub date: EpisodeDate,
    pub duration: EpisodeDuration,
    pub title: String,
    pub podcast_name: String,
    pub podcast_id: PlaylistID<'static>,
    // TODO: Song like feedback tokens.
    pub like_status: LikeStatus,
    pub thumbnails: Vec<Thumbnail>,
    pub is_available: bool,
}

#[derive(PartialEq, Debug, Clone, Deserialize, Serialize)]
#[non_exhaustive]
pub struct PlaylistUploadSong {
    pub entity_id: UploadEntityID<'static>,
    pub video_id: VideoID<'static>,
    pub track_no: usize,
    pub duration: String,
    // An UploadSong may not have an album
    pub album: Option<ParsedUploadSongAlbum>,
    pub title: String,
    // An UploadSong may not have an album, in that case empty vec returned.
    pub artists: Vec<ParsedUploadArtist>,
    // TODO: Song like feedback tokens.
    pub like_status: LikeStatus,
    pub thumbnails: Vec<Thumbnail>,
}

impl<'a> ParseFrom<RemovePlaylistItemsQuery<'a>> for () {
    fn parse_from(_: ProcessedResult<RemovePlaylistItemsQuery<'a>>) -> crate::Result<Self> {
        Ok(())
    }
}
impl<'a, C: CreatePlaylistType> ParseFrom<CreatePlaylistQuery<'a, C>> for PlaylistID<'static> {
    fn parse_from(p: ProcessedResult<CreatePlaylistQuery<'a, C>>) -> crate::Result<Self> {
        let mut json_crawler: JsonCrawlerOwned = p.into();
        json_crawler
            .take_value_pointer("/playlistId")
            .map_err(Into::into)
    }
}
impl<'a, T: SpecialisedQuery> ParseFrom<AddPlaylistItemsQuery<'a, T>> for Vec<AddPlaylistItem> {
    fn parse_from(p: ProcessedResult<AddPlaylistItemsQuery<'a, T>>) -> crate::Result<Self> {
        let mut json_crawler: JsonCrawlerOwned = p.into();
        let status: ApiOutcome = json_crawler.borrow_pointer("/status")?.take_value()?;
        if let ApiOutcome::Failure = status {
            return Err(Error::status_failed());
        }
        json_crawler
            .navigate_pointer("/playlistEditResults")?
            .try_iter_mut()?
            .map(|r| {
                let mut r = r.navigate_pointer("/playlistEditVideoAddedResultData")?;
                Ok(AddPlaylistItem {
                    video_id: r.take_value_pointer("/videoId")?,
                    set_video_id: r.take_value_pointer("/setVideoId")?,
                })
            })
            .collect()
    }
}
impl<'a> ParseFrom<EditPlaylistQuery<'a>> for ApiOutcome {
    fn parse_from(p: ProcessedResult<EditPlaylistQuery<'a>>) -> crate::Result<Self> {
        let json_crawler: JsonCrawlerOwned = p.into();
        json_crawler
            .navigate_pointer("/status")?
            .take_value()
            .map_err(Into::into)
    }
}
impl<'a> ParseFrom<DeletePlaylistQuery<'a>> for () {
    fn parse_from(_: ProcessedResult<DeletePlaylistQuery<'a>>) -> crate::Result<Self> {
        Ok(())
    }
}

impl<'a> ParseFrom<GetPlaylistDetailsQuery<'a>> for GetPlaylistDetails {
    fn parse_from(p: ProcessedResult<GetPlaylistDetailsQuery<'a>>) -> crate::Result<Self> {
        let requested = p.query.id.get_raw();
        get_playlist_details(p.into(), requested)
    }
}

impl<'a> ParseFromContinuable<GetPlaylistTracksQuery<'a>> for Vec<PlaylistItem> {
    fn parse_from_continuable(
        p: ProcessedResult<GetPlaylistTracksQuery<'a>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let json_crawler: JsonCrawlerOwned = p.into();
        let music_playlist_shelf = json_crawler.navigate_pointer(concatcp!(
            TWO_COLUMN,
            SECONDARY_SECTION_LIST_RENDERER,
            CONTENT,
            MUSIC_PLAYLIST_SHELF,
            "/contents"
        ))?;
        parse_playlist_items(music_playlist_shelf)
    }
    fn parse_continuation(
        p: ProcessedResult<crate::query::GetContinuationsQuery<'_, GetPlaylistTracksQuery<'a>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let json_crawler: JsonCrawlerOwned = p.into();
        let continuation_items = json_crawler.navigate_pointer(APPEND_CONTINUATION_ITEMS)?;
        parse_playlist_items(continuation_items)
    }
}

impl<T: GetWatchPlaylistQueryID> ParseFromContinuable<GetWatchPlaylistQuery<T>>
    for Vec<WatchPlaylistTrack>
{
    fn parse_from_continuable(
        p: ProcessedResult<GetWatchPlaylistQuery<T>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let json_crawler: JsonCrawlerOwned = p.into();
        let mut playlist_panel =
            json_crawler.navigate_pointer(concatcp!(WATCH_NEXT_CONTENT, PPR))?;
        let continuation_params = playlist_panel
            .take_value_pointer(RADIO_CONTINUATION_PARAMS)
            .ok();
        let tracks = playlist_panel
            .navigate_pointer("/contents")?
            .try_into_iter()?
            .map(parse_watch_playlist_track)
            .filter_map(|result| match result {
                Ok(Some(track)) => Some(Ok(track)),
                Ok(None) => None,
                Err(err) => Some(Err(err)),
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((tracks, continuation_params))
    }
    fn parse_continuation(
        p: ProcessedResult<crate::query::GetContinuationsQuery<'_, GetWatchPlaylistQuery<T>>>,
    ) -> crate::Result<(Self, Option<crate::common::ContinuationParams<'static>>)> {
        let json_crawler: JsonCrawlerOwned = p.into();
        let mut playlist_panel = json_crawler.navigate_pointer(PLAYLIST_PANEL_CONTINUATION)?;
        let continuation_params = playlist_panel
            .take_value_pointer(RADIO_CONTINUATION_PARAMS)
            .ok();
        let tracks = playlist_panel
            .navigate_pointer("/contents")?
            .try_into_iter()?
            .map(parse_watch_playlist_track)
            .filter_map(|result| match result {
                Ok(Some(track)) => Some(Ok(track)),
                Ok(None) => None,
                Err(err) => Some(Err(err)),
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((tracks, continuation_params))
    }
}

fn parse_watch_playlist_track(mut item: impl JsonCrawler) -> Result<Option<WatchPlaylistTrack>> {
    let video_renderer_paths = [
        "/playlistPanelVideoRenderer",
        "/playlistPanelVideoWrapperRenderer/primaryRenderer/playlistPanelVideoRenderer",
    ];
    if video_renderer_paths.iter().any(|path| item.path_exists(path)) {
        return Ok(Some(item.apply_function_at_paths(
            &video_renderer_paths,
            parse_watch_playlist_track_from_video_renderer,
        )??));
    }

    if item.path_exists("/automixPreviewVideoRenderer") {
        return Ok(None);
    }

    Err(Error::other_code(
        0,
        "Unsupported watch playlist renderer".to_string(),
    ))
}

fn parse_watch_playlist_track_from_video_renderer<C: JsonCrawler>(
    mut video_renderer: C::BorrowTo<'_>,
) -> Result<WatchPlaylistTrack> {
    let title = video_renderer.take_value_pointer(TITLE_TEXT)?;
    let video_id = video_renderer.take_value_pointer(NAVIGATION_VIDEO_ID)?;
    // Presentation fields can be absent even on playable rows (e.g. live videos).
    let author = video_renderer
        .take_value_pointers(&[concatcp!("/shortBylineText", RUN_TEXT), "/shortBylineText/simpleText"])
        .unwrap_or_default();
    let duration = video_renderer
        .take_value_pointers(&[concatcp!("/lengthText", RUN_TEXT), "/lengthText/simpleText"])
        .unwrap_or_default();
    let thumbnails = video_renderer.take_value_pointer(THUMBNAIL).unwrap_or_default();
    Ok(WatchPlaylistTrack {
        title,
        author,
        duration,
        thumbnails,
        video_id,
    })
}

pub(crate) fn parse_playlist_song(
    track_no: usize,
    mut data: impl JsonCrawler,
) -> Result<PlaylistSong> {
    let columns = super::search::parse_responsive_columns(&mut data);
    let video_id: VideoID = data.take_value_pointer(concatcp!(
        PLAY_BUTTON,
        "/playNavigationEndpoint",
        WATCH_VIDEO_ID
    ))?;
    let library_management =
        parse_library_management_items_from_menu(data.borrow_pointer(MENU_ITEMS)?)?;
    let like_status = data.take_value_pointer(MENU_LIKE_STATUS)?;
    let scoped = super::search::parse_scoped_song_metadata(
        &columns,
        Some(video_id.get_raw()),
        super::search::SongRowSurface::Playlist,
    );
    // Album is mandatory here, so conflicting or missing reference evidence
    // cannot be represented as unknown without changing the public type.
    let album = scoped.album.ok_or_else(|| {
        let reason = if scoped.album_conflict {
            "conflicting album references"
        } else {
            "missing album reference"
        };
        Error::other_code(
            0,
            format!("Playlist song {} has {reason}", video_id.get_raw()),
        )
    })?;
    let duration = data
        .borrow_pointer(fixed_column_item_pointer(0))?
        .take_value_pointers(&["/text/simpleText", "/text/runs/0/text"])?;
    let thumbnails = data.take_value_pointer(THUMBNAILS)?;
    let is_available = data
        .take_value_pointer::<String>("/musicItemRendererDisplayPolicy")
        .map(|m| m != "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT")
        .unwrap_or(true);

    let explicit = if data.path_exists(BADGE_LABEL) {
        Explicit::IsExplicit
    } else {
        Explicit::NotExplicit
    };
    let playlist_id = data.take_value_pointer(concatcp!(
        MENU_ITEMS,
        "/0/menuNavigationItemRenderer",
        NAVIGATION_PLAYLIST_ID
    ))?;
    Ok(PlaylistSong {
        video_id,
        track_no,
        duration,
        library_management,
        title: scoped.title,
        artists: scoped.artists,
        like_status,
        thumbnails,
        explicit,
        album,
        playlist_id,
        is_available,
    })
}
pub(crate) fn parse_playlist_upload_song(
    title: String,
    track_no: usize,
    mut data: impl JsonCrawler,
) -> Result<PlaylistUploadSong> {
    let duration = data
        .borrow_pointer(fixed_column_item_pointer(0))?
        .take_value_pointer(TEXT_RUN_TEXT)?;
    let like_status = data.take_value_pointer(MENU_LIKE_STATUS)?;
    let video_id = data.take_value_pointer(concatcp!(
        PLAY_BUTTON,
        "/playNavigationEndpoint/watchEndpoint/videoId"
    ))?;
    let thumbnails = data.take_value_pointer(THUMBNAILS)?;
    // An uploaded song may not have artists metadata
    let artists = parse_upload_song_artists(data.borrow_mut(), 1).unwrap_or_default();
    // An uploaded song may not have artists metadata
    let album = parse_upload_song_album(data.borrow_mut(), 2).ok();
    let mut menu = data.navigate_pointer(MENU_ITEMS)?;
    let entity_id = menu
        .try_iter_mut()?
        .find_path(DELETION_ENTITY_ID)?
        .take_value()?;
    Ok(PlaylistUploadSong {
        entity_id,
        video_id,
        album,
        duration,
        like_status,
        title,
        artists,
        thumbnails,
        track_no,
    })
}

pub(crate) fn parse_playlist_episode(
    title: String,
    track_no: usize,
    mut data: impl JsonCrawler,
) -> Result<PlaylistEpisode> {
    let video_id = data.take_value_pointer(concatcp!(
        PLAY_BUTTON,
        "/playNavigationEndpoint",
        WATCH_VIDEO_ID
    ))?;
    let like_status = data.take_value_pointer(MENU_LIKE_STATUS)?;
    let is_live = data.path_exists(LIVE_BADGE_LABEL);
    let (duration, date) = match is_live {
        true => (EpisodeDuration::Live, EpisodeDate::Live),
        false => {
            let date = parse_flex_column_item(&mut data, 2, 0)?;
            let duration =
                data.borrow_pointer(fixed_column_item_pointer(0))
                    .and_then(|mut i| {
                        i.take_value_pointer("/text/simpleText")
                            .or_else(|_| i.take_value_pointer("/text/runs/0/text"))
                    })?;
            (
                EpisodeDuration::Recorded { duration },
                EpisodeDate::Recorded { date },
            )
        }
    };
    let podcast_name = parse_flex_column_item(&mut data, 1, 0)?;
    let podcast_id = data
        .borrow_pointer(flex_column_item_pointer(1))?
        .take_value_pointer(concatcp!(TEXT_RUN, NAVIGATION_BROWSE_ID))?;
    let thumbnails = data.take_value_pointer(THUMBNAILS)?;
    let is_available = data
        .take_value_pointer::<String>("/musicItemRendererDisplayPolicy")
        .map(|m| m != "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT")
        .unwrap_or(true);
    Ok(PlaylistEpisode {
        episode_id: video_id,
        duration,
        title,
        like_status,
        thumbnails,
        date,
        podcast_name,
        podcast_id,
        is_available,
        track_no,
    })
}
pub(crate) fn parse_playlist_video(
    title: String,
    track_no: usize,
    mut data: impl JsonCrawler,
) -> Result<PlaylistVideo> {
    let video_id = data.take_value_pointer(concatcp!(
        PLAY_BUTTON,
        "/playNavigationEndpoint",
        WATCH_VIDEO_ID
    ))?;
    let like_status = data.take_value_pointer(MENU_LIKE_STATUS)?;
    let channel_name = parse_flex_column_item(&mut data, 1, 0)?;
    let channel_id = data
        .borrow_pointer(flex_column_item_pointer(1))?
        .take_value_pointer(concatcp!(TEXT_RUN, NAVIGATION_BROWSE_ID))?;
    let duration = data
        .borrow_pointer(fixed_column_item_pointer(0))?
        .take_value_pointers(&["/text/simpleText", "/text/runs/0/text"])?;
    let thumbnails = data.take_value_pointer(THUMBNAILS)?;
    let is_available = data
        .take_value_pointer::<String>("/musicItemRendererDisplayPolicy")
        .map(|m| m != "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT")
        .unwrap_or(true);

    let playlist_id = data.take_value_pointer(concatcp!(
        MENU_ITEMS,
        "/0/menuNavigationItemRenderer",
        NAVIGATION_PLAYLIST_ID
    ))?;
    Ok(PlaylistVideo {
        video_id,
        track_no,
        duration,
        title,
        like_status,
        thumbnails,
        playlist_id,
        is_available,
        channel_name,
        channel_id,
    })
}

/// Note for caller:
///
/// There are multiple ways this could return Ok(None), such as when a playlist
/// item is deleted. Keep this in mind when reading the track_no field of the
/// PlaylistItem, since it was likely assigned without knowing if the track
/// would be invalid.
pub(crate) fn parse_playlist_item(
    track_no: usize,
    mut json: impl JsonCrawler,
) -> Result<Option<PlaylistItem>> {
    let Ok(mut data) = json.borrow_pointer(MRLIR) else {
        return Ok(None);
    };
    // Handle not available case before title/identity requirements, so a
    // titleless unavailable row cannot abort the page.
    if let Ok("MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT") =
        data.take_value_pointer::<String>(DISPLAY_POLICY).as_deref()
    {
        return Ok(None);
    };
    let title = data.borrow_value_pointer::<String>(format!(
        "{}/text/runs/0/text",
        flex_column_item_pointer(0)
    ))?;
    if title == "Song deleted" {
        return Ok(None);
    }
    let video_type_path = concatcp!(
        PLAY_BUTTON,
        "/playNavigationEndpoint",
        NAVIGATION_VIDEO_TYPE
    );
    let video_type: YoutubeMusicVideoType = data.take_value_pointer(video_type_path)?;
    let item = match video_type {
        YoutubeMusicVideoType::Ugc
        | YoutubeMusicVideoType::Omv
        | YoutubeMusicVideoType::Shoulder
        | YoutubeMusicVideoType::OfficialSourceMusic => Some(PlaylistItem::Video(
            parse_playlist_video(title, track_no, data)?,
        )),
        YoutubeMusicVideoType::Atv => {
            Some(PlaylistItem::Song(parse_playlist_song(track_no, data)?))
        }
        YoutubeMusicVideoType::Upload => Some(PlaylistItem::UploadSong(
            parse_playlist_upload_song(title, track_no, data)?,
        )),
        YoutubeMusicVideoType::Episode => Some(PlaylistItem::Episode(parse_playlist_episode(
            title, track_no, data,
        )?)),
    };
    Ok(item)
}
//TODO: Menu entries
pub(crate) fn parse_playlist_items<C>(
    json: C,
) -> Result<(Vec<PlaylistItem>, Option<ContinuationParams<'static>>)>
where
    C: JsonCrawler,
    C::IntoIter: DoubleEndedIterator,
{
    let mut items = json.try_into_iter()?;
    let mut last_item = items.next_back();
    let continuation_params = last_item.as_mut().and_then(|ref mut last_item| {
        last_item
            .take_value_pointer(CONTINUATION_RENDERER_COMMAND)
            .ok()
    });
    let items = items
        .chain(last_item)
        .enumerate()
        .filter_map(|(idx, item)| parse_playlist_item(idx + 1, item).transpose())
        .collect::<Result<_>>()?;
    Ok((items, continuation_params))
}

// NOTE: Similar code to get_album_2024
fn get_playlist_details(json_crawler: JsonCrawlerOwned, requested: &str) -> Result<GetPlaylistDetails> {
    let mut columns = json_crawler.navigate_pointer(TWO_COLUMN)?;
    let header =
        columns.borrow_pointer(concatcp!(TAB_CONTENT, SECTION_LIST_ITEM, RESPONSIVE_HEADER));
    // TODO: Utilise a crawler library function here.
    let mut header = match header {
        Ok(header) => header,
        Err(_) => columns.borrow_pointer(concatcp!(
            TAB_CONTENT,
            SECTION_LIST_ITEM,
            "/musicEditablePlaylistDetailHeaderRenderer/header",
            RESPONSIVE_HEADER
        ))?,
    };
    let title = header.take_value_pointer(TITLE_TEXT)?;
    let author =
        header.take_value_pointers(&[concatcp!("/straplineTextOne", RUN_TEXT), FACEPILE_TEXT])?;
    let thumbnails: Vec<Thumbnail> = header.take_value_pointer(THUMBNAILS)?;
    let author_avatar_url: Option<String> = header.take_value_pointer(FACEPILE_AVATAR_URL).ok();
    let description = header
        .borrow_pointer(DESCRIPTION_SHELF_RUNS)
        .and_then(|d| d.try_into_iter())
        .ok()
        .map(|r| {
            r.map(|mut r| r.take_value_pointer::<String>("/text"))
                .collect::<std::result::Result<String, _>>()
        })
        .transpose()?;
    let mut subtitle = header.borrow_pointer("/subtitle/runs")?;
    let subtitle_len = subtitle.try_iter_mut()?.len();
    let privacy = if subtitle_len == 5 {
        Some(subtitle.take_value_pointer("/2/text")?)
    } else {
        None
    };
    let year = subtitle.take_value_pointer(format!("/{}/text", subtitle_len.saturating_sub(1)))?;
    let mut second_subtitle_runs = header.borrow_pointer(SECOND_SUBTITLE_RUNS)?;
    let duration = second_subtitle_runs
        .try_iter_mut()?
        .try_last()?
        .take_value_pointer("/text")?;
    let track_count_text = second_subtitle_runs.try_expect(
        "second subtitle runs should count at least 3 runs",
        |second_subtitle_runs| {
            second_subtitle_runs
                .try_iter_mut()?
                .rev()
                .nth(2)
                .map(|mut run| run.take_value_pointer("/text"))
                .transpose()
        },
    )?;
    let views = second_subtitle_runs
        .try_iter_mut()?
        .rev()
        .nth(4)
        .map(|mut item| item.take_value_pointer("/text"))
        .transpose()?;
    // Browse IDs carry a VL prefix that watch endpoints omit.
    let id = header
        .navigate_pointer("/buttons")
        .and_then(|buttons| buttons.try_into_iter())
        .and_then(|buttons| buttons.find_path("/musicPlayButtonRenderer"))
        .and_then(|mut button| button.take_value_pointer::<PlaylistID<'static>>(
            "/playNavigationEndpoint/watchEndpoint/playlistId",
        ))
        .ok()
        .filter(|id| !id.get_raw().trim().is_empty())
        .unwrap_or_else(|| PlaylistID::from_raw(requested.strip_prefix("VL").unwrap_or(requested).to_owned()));
    Ok(GetPlaylistDetails {
        id,
        privacy,
        title,
        description,
        author,
        year,
        duration,
        track_count_text,
        thumbnails,
        views,
        author_avatar_url,
    })
}

#[cfg(test)]
mod tests {
    use crate::auth::BrowserToken;
    use crate::common::{ApiOutcome, PlaylistID, VideoID, YoutubeID};
    use crate::parse::PlaylistItem;
    use crate::query::playlist::GetPlaylistDetailsQuery;
    use crate::query::{
        AddPlaylistItemsQuery, EditPlaylistQuery, GetPlaylistTracksQuery, GetWatchPlaylistQuery,
    };
    use crate::{Error, process_json};
    use json_crawler::{JsonCrawler, JsonCrawlerOwned};
    use serde_json::{Value, json};
    use pretty_assertions::assert_eq;
    use std::path::Path;

    #[tokio::test]
    async fn test_add_playlist_items_query_failure() {
        let source_path = Path::new("./test_json/add_playlist_items_failure_20240626.json");
        let source = tokio::fs::read_to_string(source_path)
            .await
            .expect("Expect file read to pass during tests");
        // Blank query has no bearing on function
        let query = AddPlaylistItemsQuery::new_from_playlist(
            PlaylistID::from_raw(""),
            PlaylistID::from_raw(""),
        );
        let output = process_json::<_, BrowserToken>(source, query);
        let err: crate::Result<()> = Err(Error::status_failed());
        assert_eq!(format!("{:?}", err), format!("{:?}", output));
    }
    #[tokio::test]
    async fn test_add_playlist_items_query() {
        parse_test!(
            "./test_json/add_playlist_items_20240626.json",
            "./test_json/add_playlist_items_20240626_output.txt",
            AddPlaylistItemsQuery::new_from_playlist(
                PlaylistID::from_raw(""),
                PlaylistID::from_raw(""),
            ),
            BrowserToken
        );
    }
    #[tokio::test]
    async fn test_edit_playlist_title_query() {
        parse_test_value!(
            "./test_json/edit_playlist_title_20240626.json",
            ApiOutcome::Success,
            EditPlaylistQuery::new_title(PlaylistID::from_raw(""), ""),
            BrowserToken
        );
    }
    #[tokio::test]
    async fn test_get_playlist_details_query_2024() {
        parse_test!(
            "./test_json/get_playlist_20240624.json",
            "./test_json/get_playlist_details_20240624_output.txt",
            GetPlaylistDetailsQuery::new(PlaylistID::from_raw("")),
            BrowserToken
        );
    }
    #[tokio::test]
    // In 2025, playlist channel details were moved from strapline to facepile.
    async fn test_get_playlist_details_query_2025() {
        parse_test!(
            "./test_json/get_playlist_20250604.json",
            "./test_json/get_playlist_details_20250604_output.txt",
            GetPlaylistDetailsQuery::new(PlaylistID::from_raw("")),
            BrowserToken
        );
    }
    #[tokio::test]
    async fn test_get_playlist_details_query_2024_no_channel_thumbnail() {
        parse_test!(
            "./test_json/get_playlist_no_channel_thumbnail_20240818.json",
            "./test_json/get_playlist_details_no_channel_thumbnail_20240818_output.txt",
            GetPlaylistDetailsQuery::new(PlaylistID::from_raw("")),
            BrowserToken
        );
    }
    #[tokio::test]
    async fn test_get_playlist_tracks_query() {
        parse_with_matching_continuation_test!(
            "./test_json/get_playlist_20250604.json",
            "./test_json/get_playlist_continuation_20250604.json",
            "./test_json/get_playlist_tracks_20250604_output.txt",
            GetPlaylistTracksQuery::new(PlaylistID::from_raw("")),
            BrowserToken
        );
    }
    #[tokio::test]
    async fn test_get_watch_playlist_query() {
        parse_with_matching_continuation_test!(
            "./test_json/get_watch_playlist_20250630.json",
            "./test_json/get_watch_playlist_continuation_20250630.json",
            "./test_json/get_watch_playlist_20250630_output.txt",
            GetWatchPlaylistQuery::new_from_video_id(VideoID::from_raw("")),
            BrowserToken
        );
    }

    #[tokio::test]
    async fn test_get_watch_playlist_query_ignores_automix_preview_rows() {
        let source = json!({
            "contents": {
                "singleColumnMusicWatchNextResultsRenderer": {
                    "tabbedRenderer": {
                        "watchNextTabbedResultsRenderer": {
                            "tabs": [{
                                "tabRenderer": {
                                    "content": {
                                        "musicQueueRenderer": {
                                            "content": {
                                                "playlistPanelRenderer": {
                                                    "contents": [
                                                        {
                                                            "playlistPanelVideoRenderer": {
                                                                "title": { "runs": [{ "text": "First song" }] },
                                                                "shortBylineText": { "runs": [{ "text": "Artist one" }] },
                                                                "lengthText": { "runs": [{ "text": "3:11" }] },
                                                                "navigationEndpoint": {
                                                                    "watchEndpoint": { "videoId": "video1" }
                                                                },
                                                                "thumbnail": { "thumbnails": [] }
                                                            }
                                                        },
                                                        {
                                                            "automixPreviewVideoRenderer": {
                                                                "content": { "automixPlaylistVideoRenderer": {} }
                                                            }
                                                        },
                                                        {
                                                            "playlistPanelVideoWrapperRenderer": {
                                                                "primaryRenderer": {
                                                                    "playlistPanelVideoRenderer": {
                                                                        "title": { "runs": [{ "text": "Second song" }] },
                                                                        "shortBylineText": { "runs": [{ "text": "Artist two" }] },
                                                                        "lengthText": { "runs": [{ "text": "4:22" }] },
                                                                        "navigationEndpoint": {
                                                                            "watchEndpoint": { "videoId": "video2" }
                                                                        },
                                                                        "thumbnail": { "thumbnails": [] }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    ]
                                                }
                                            }
                                        }
                                    }
                                }
                            }]
                        }
                    }
                }
            }
        })
        .to_string();

        let tracks = process_json::<_, BrowserToken>(
            source,
            GetWatchPlaylistQuery::new_from_playlist_id(PlaylistID::from_raw("PLtestplaylist")),
        )
        .unwrap();

        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "First song");
        assert_eq!(tracks[0].video_id, VideoID::from_raw("video1"));
        assert_eq!(tracks[1].title, "Second song");
        assert_eq!(tracks[1].video_id, VideoID::from_raw("video2"));
    }

    #[tokio::test]
    async fn test_playlist_song_linked_duration_like_album_is_not_duration() {
    // Synthetic reference-classification regression only; this does not claim
    // that a real captured song has an album titled "4:44".
    let row = playlist_song_row(
        vec![
            flex_column_text("Playlist 4:44"),
            flex_column(vec![browse_run("Artist 444", "UCartist444")]),
            flex_column(vec![browse_run("4:44", "MPalbum444")]),
        ],
        "vid-444",
    );

    let items = parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();

    let PlaylistItem::Song(song) = &items[0] else {
        panic!("expected a playlist song, got {:?}", items[0]);
    };
    assert_eq!(song.album.name, "4:44");
    assert_eq!(song.album.id.get_raw(), "MPalbum444");
}

    #[tokio::test]
    async fn test_playlist_song_album_reference_fallback_and_authoritative_types() {
        let fallback = playlist_song_row(
            vec![
                flex_column_text("MPRE fallback song"),
                flex_column(vec![browse_run("Credit Artist", "UCcredit")]),
                flex_column(vec![browse_run_with_page_type(
                    "Fallback Album",
                    "MPREfallback",
                    None,
                )]),
            ],
            "vid-fallback",
        );
        let scoped = scoped_playlist_metadata(fallback, "vid-fallback");
        assert_eq!(
            scoped.album.as_ref().map(|album| album.id.get_raw()),
            Some("MPREfallback")
        );

        for (id, page_type, label) in [
            (
                "MPSPPpodcast",
                "MUSIC_PAGE_TYPE_PODCAST_SHOW_DETAIL_PAGE",
                "Podcast show",
            ),
            (
                "MPEDtrack-credit",
                "MUSIC_PAGE_TYPE_NON_MUSIC_AUDIO_TRACK_PAGE",
                "Track credit",
            ),
            (
                "MPREconflicting-type",
                "MUSIC_PAGE_TYPE_PODCAST_SHOW_DETAIL_PAGE",
                "Conflicting type",
            ),
        ] {
            let row = playlist_song_row(
                vec![
                    flex_column_text("Non-album reference song"),
                    flex_column(vec![browse_run("Credit Artist", "UCcredit")]),
                    flex_column(vec![browse_run_with_page_type(label, id, Some(page_type))]),
                ],
                "vid-non-album",
            );
            let scoped = scoped_playlist_metadata(row, "vid-non-album");
            assert!(scoped.album.is_none(), "{id} was accepted as an album");
            assert_eq!(
                scoped.artist_display, "Credit Artist",
                "{id} suppressed artist credit"
            );
        }
    }

    #[tokio::test]
    async fn test_playlist_song_numeric_album_id_uses_authoritative_album_page_type() {
        let row = playlist_song_row(
            vec![
                flex_column_text("Numeric album song"),
                flex_column(vec![browse_run("Credit Artist", "UCcredit")]),
                flex_column(vec![browse_run_with_page_type(
                    "Numeric Album",
                    "1",
                    Some("MUSIC_PAGE_TYPE_ALBUM"),
                )]),
            ],
            "vid-numeric-album",
        );
        let items = parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();
        let PlaylistItem::Song(song) = &items[0] else {
            panic!("expected a playlist song, got {:?}", items[0]);
        };
        assert_eq!(song.album.id.get_raw(), "1");
        assert_eq!(song.album.name, "Numeric Album");
    }

#[tokio::test]
async fn test_playlist_song_empty_artist_column_keeps_album() {
    let row = playlist_song_row(
        vec![
            flex_column_text("Playlist Empty Artist"),
            flex_column(vec![]),
            flex_column(vec![browse_run("Album Empty", "MPalbumEmpty")]),
        ],
        "vid-empty",
    );

    let items = parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();

    let PlaylistItem::Song(song) = &items[0] else {
        panic!("expected a playlist song, got {:?}", items[0]);
    };
    assert_eq!(song.album.name, "Album Empty");
    assert_eq!(song.album.id.get_raw(), "MPalbumEmpty");
}

#[tokio::test]
async fn test_playlist_song_preserves_unlinked_guest_artist() {
    let row = playlist_song_row(
        vec![
            flex_column_text("Playlist Guest Song"),
            flex_column(vec![
                browse_run("Leader", "UCleader"),
                text_run(", "),
                text_run("Guest"),
            ]),
            flex_column(vec![browse_run("Album Guest", "MPalbumGuest")]),
        ],
        "vid-guest",
    );

    let items = parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();

    let PlaylistItem::Song(song) = &items[0] else {
        panic!("expected a playlist song, got {:?}", items[0]);
    };
    assert_eq!(song.artists.len(), 2);
    assert_eq!(song.artists[0].name, "Leader");
    assert_eq!(
        song.artists[0].id.as_ref().map(|id| id.get_raw()),
        Some("UCleader")
    );
    assert_eq!(song.artists[1].name, "Guest");
    assert_eq!(song.artists[1].id, None);
    assert_eq!(song.album.id.get_raw(), "MPalbumGuest");
}

#[tokio::test]
async fn test_playlist_song_unlinked_credit_not_overridden_by_album_associated_artist() {
    // The album column's associated artist link must not become the row artist
    // or suppress the mandatory album.
    let row = playlist_song_row(
        vec![
            flex_column_text("Unlinked Credit Song"),
            flex_column_text("Unlinked Credit"),
            flex_column(vec![
                browse_run("Album Associated", "MPalbumAssociated"),
                text_run(" • "),
                browse_run("Associated Artist", "UCassociated"),
            ]),
        ],
        "vid-associated",
    );

    let items = parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();

    let PlaylistItem::Song(song) = &items[0] else {
        panic!("expected a playlist song, got {:?}", items[0]);
    };
    assert_eq!(song.album.name, "Album Associated");
    assert_eq!(song.album.id.get_raw(), "MPalbumAssociated");
    assert_eq!(song.artists.len(), 1);
    assert_eq!(song.artists[0].name, "Unlinked Credit");
    assert_eq!(song.artists[0].id, None);
}

#[tokio::test]
async fn test_playlist_song_single_segment_multiple_albums_conflict() {
    let row = playlist_song_row(
        vec![
            flex_column_text("Playlist Multi Album Segment"),
            flex_column(vec![browse_run("Artist Multi", "UCartistMulti")]),
            flex_column(vec![
                browse_run("Album One", "MPalbumOne"),
                text_run(", "),
                browse_run("Album Two", "MPalbumTwo"),
            ]),
        ],
        "vid-multi",
    );

    let error = parse_playlist_items_for_test(playlist_tracks_source(vec![row]))
        .expect_err("distinct album refs in one segment must conflict");
    let message = format!("{error:?}");
    assert!(
        message.contains("conflicting album references"),
        "unexpected error: {message}"
    );
}

#[tokio::test]
async fn test_playlist_greyed_out_row_without_title_is_skipped() {
    let greyed_out = json!({
        "musicResponsiveListItemRenderer": {
            "musicItemRendererDisplayPolicy": "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT"
        }
    });
    let valid = playlist_song_row(
        vec![
            flex_column_text("Playlist Available"),
            flex_column(vec![browse_run("Artist Available", "UCavailable")]),
            flex_column(vec![browse_run("Album Available", "MPalbumAvailable")]),
        ],
        "vid-available",
    );

    let items =
        parse_playlist_items_for_test(playlist_tracks_source(vec![greyed_out, valid])).unwrap();

    assert_eq!(items.len(), 1);
    let PlaylistItem::Song(song) = &items[0] else {
        panic!("expected a playlist song, got {:?}", items[0]);
    };
    assert_eq!(song.title, "Playlist Available");
}

fn text_run(text: &str) -> Value {
        json!({ "text": text })
    }

    fn browse_run(text: &str, browse_id: &str) -> Value {
        let page_type = browse_id.starts_with("MP").then_some("MUSIC_PAGE_TYPE_ALBUM");
        browse_run_with_page_type(text, browse_id, page_type)
    }

    fn browse_run_with_page_type(
        text: &str,
        browse_id: &str,
        page_type: Option<&str>,
    ) -> Value {
        let mut endpoint = json!({ "browseId": browse_id });
        if let Some(page_type) = page_type {
            endpoint["browseEndpointContextSupportedConfigs"] = json!({
                "browseEndpointContextMusicConfig": { "pageType": page_type }
            });
        }
        json!({ "text": text, "navigationEndpoint": { "browseEndpoint": endpoint } })
    }

    fn scoped_playlist_metadata(
        row: Value,
        video_id: &str,
    ) -> crate::parse::search::ScopedSongMetadata {
        let source = serde_json::to_string(&row).unwrap();
        let crawler = JsonCrawlerOwned::new(source, row);
        let mut renderer = crawler
            .navigate_pointer("/musicResponsiveListItemRenderer")
            .unwrap();
        let columns = crate::parse::search::parse_responsive_columns(&mut renderer);
        crate::parse::search::parse_scoped_song_metadata(
            &columns,
            Some(video_id),
            crate::parse::search::SongRowSurface::Playlist,
        )
    }

    fn video_run(text: &str, video_id: &str) -> Value {
        json!({
            "text": text,
            "navigationEndpoint": { "watchEndpoint": { "videoId": video_id } }
        })
    }

    fn flex_column(runs: Vec<Value>) -> Value {
        json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": runs } }
        })
    }

    fn flex_column_text(text: &str) -> Value {
        flex_column(vec![text_run(text)])
    }

    fn playlist_song_row(flex_columns: Vec<Value>, video_id: &str) -> Value {
        json!({
            "musicResponsiveListItemRenderer": {
                "flexColumns": flex_columns,
                "fixedColumns": [{
                    "musicResponsiveListItemFixedColumnRenderer": {
                        "text": { "simpleText": "3:15" }
                    }
                }],
                "overlay": {
                    "musicItemThumbnailOverlayRenderer": {
                        "content": {
                            "musicPlayButtonRenderer": {
                                "playNavigationEndpoint": {
                                    "watchEndpoint": {
                                        "videoId": video_id,
                                        "watchEndpointMusicSupportedConfigs": {
                                            "watchEndpointMusicConfig": {
                                                "musicVideoType": "MUSIC_VIDEO_TYPE_ATV"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                "menu": {
                    "menuRenderer": {
                        "items": [{
                            "menuNavigationItemRenderer": {
                                "navigationEndpoint": {
                                    "watchEndpoint": { "playlistId": "PLtest" }
                                }
                            }
                        }],
                        "topLevelButtons": [{
                            "likeButtonRenderer": { "likeStatus": "INDIFFERENT" }
                        }]
                    }
                },
                "thumbnail": {
                    "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [] } }
                }
            }
        })
    }

    fn playlist_tracks_source(rows: Vec<Value>) -> String {
        json!({
            "contents": {
                "twoColumnBrowseResultsRenderer": {
                    "secondaryContents": {
                        "sectionListRenderer": {
                            "contents": [{
                                "musicPlaylistShelfRenderer": { "contents": rows }
                            }]
                        }
                    }
                }
            }
        })
        .to_string()
    }

    fn playlist_tracks_continuation(rows: Vec<Value>) -> String {
        json!({
            "onResponseReceivedActions": [{
                "appendContinuationItemsAction": { "continuationItems": rows }
            }]
        })
        .to_string()
    }

    fn parse_playlist_items_for_test(source: String) -> crate::Result<Vec<PlaylistItem>> {
        process_json::<_, BrowserToken>(
            source,
            GetPlaylistTracksQuery::new(PlaylistID::from_raw("PLtest")),
        )
    }

    #[tokio::test]
    async fn test_playlist_song_uses_scoped_columns_with_inserted_plays_and_empty_slot() {
        let row = playlist_song_row(
            vec![
                flex_column_text("Playlist Song"),
                flex_column_text("2.4M plays"),
                flex_column(vec![
                    browse_run("Artist A", "UCartistA"),
                    text_run(", "),
                    browse_run("Artist B", "UCartistB"),
                ]),
                flex_column(vec![]),
                flex_column(vec![browse_run("Album P", "MPalbumP")]),
            ],
            "vid-p1",
        );

        let items =
            parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();

        assert_eq!(items.len(), 1);
        let PlaylistItem::Song(song) = &items[0] else {
            panic!("expected a playlist song, got {:?}", items[0]);
        };
        assert_eq!(song.title, "Playlist Song");
        assert_eq!(song.album.name, "Album P");
        assert_eq!(song.album.id.get_raw(), "MPalbumP");
        assert_eq!(song.artists.len(), 2);
        assert_eq!(song.artists[0].name, "Artist A");
        assert_eq!(
            song.artists[0].id.as_ref().map(|id| id.get_raw()),
            Some("UCartistA")
        );
        assert_eq!(song.artists[1].name, "Artist B");
        assert_eq!(
            song.artists[1].id.as_ref().map(|id| id.get_raw()),
            Some("UCartistB")
        );
    }

    #[tokio::test]
    async fn test_playlist_song_collapses_repeated_artist_ids_but_keeps_same_name_ids() {
        let row = playlist_song_row(
            vec![
                flex_column_text("Repeated Artist Song"),
                flex_column(vec![
                    browse_run("Same Name", "UCsameOne"),
                    text_run(", "),
                    browse_run("Same Name", "UCsameTwo"),
                    text_run(", "),
                    browse_run("Same Name", "UCsameOne"),
                ]),
                flex_column(vec![browse_run("Album R", "MPalbumR")]),
            ],
            "vid-r1",
        );

        let items =
            parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();

        let PlaylistItem::Song(song) = &items[0] else {
            panic!("expected a playlist song, got {:?}", items[0]);
        };
        assert_eq!(song.artists.len(), 2);
        assert_eq!(song.artists[0].name, "Same Name");
        assert_eq!(
            song.artists[0].id.as_ref().map(|id| id.get_raw()),
            Some("UCsameOne")
        );
        assert_eq!(song.artists[1].name, "Same Name");
        assert_eq!(
            song.artists[1].id.as_ref().map(|id| id.get_raw()),
            Some("UCsameTwo")
        );
    }

    #[tokio::test]
    async fn test_playlist_song_conflicting_albums_return_descriptive_error() {
        let row = playlist_song_row(
            vec![
                flex_column_text("Conflicting Album Song"),
                flex_column(vec![browse_run("Artist C", "UCartistC")]),
                flex_column(vec![browse_run("Album One", "MPalbumOne")]),
                flex_column(vec![browse_run("Album Two", "MPalbumTwo")]),
            ],
            "vid-c1",
        );

        let error = parse_playlist_items_for_test(playlist_tracks_source(vec![row]))
            .expect_err("conflicting album references must fail");
        let message = format!("{error:?}");
        assert!(
            message.contains("conflicting album references"),
            "unexpected error: {message}"
        );
    }

    #[tokio::test]
    async fn test_playlist_song_linked_title_column_keeps_suffix_when_reordered() {
        let row = playlist_song_row(
            vec![
                flex_column(vec![browse_run("Artist P4", "UCartistP4")]),
                flex_column_text("1.0M plays"),
                flex_column(vec![
                    video_run("Playlist Main", "vid-p4"),
                    text_run(" (Remix)"),
                ]),
                flex_column(vec![browse_run("Album P4", "MPalbumP4")]),
            ],
            "vid-p4",
        );

        let items =
            parse_playlist_items_for_test(playlist_tracks_source(vec![row])).unwrap();

        let PlaylistItem::Song(song) = &items[0] else {
            panic!("expected a playlist song, got {:?}", items[0]);
        };
        assert_eq!(song.title, "Playlist Main (Remix)");
        assert_eq!(song.album.name, "Album P4");
        assert_eq!(song.artists.len(), 1);
        assert_eq!(song.artists[0].name, "Artist P4");
    }

    #[tokio::test]
    async fn test_playlist_song_continuation_uses_scoped_columns() {
        let row = playlist_song_row(
            vec![
                flex_column_text("Continued Song"),
                flex_column(vec![browse_run("Artist X", "UCartistX")]),
                flex_column(vec![browse_run("Album X", "MPalbumX")]),
            ],
            "vid-x1",
        );
        let query = GetPlaylistTracksQuery::new(PlaylistID::from_raw("PLtest"));
        let continuation_query = crate::query::GetContinuationsQuery::new_mock_unchecked(&query);

        let items = process_json::<_, BrowserToken>(
            playlist_tracks_continuation(vec![row]),
            continuation_query,
        )
        .unwrap();

        assert_eq!(items.len(), 1);
        let PlaylistItem::Song(song) = &items[0] else {
            panic!("expected a playlist song, got {:?}", items[0]);
        };
        assert_eq!(song.title, "Continued Song");
        assert_eq!(song.album.name, "Album X");
        assert_eq!(song.artists.len(), 1);
        assert_eq!(song.artists[0].name, "Artist X");
    }
}
