use crate::auth::BrowserToken;
use crate::common::{AlbumID, ArtistChannelID, PlaylistID, VideoID, YoutubeID};
use crate::parse::SearchResults;
use crate::process_json;
use crate::query::search::{
    AlbumsFilter, ArtistsFilter, CommunityPlaylistsFilter, EpisodesFilter, FeaturedPlaylistsFilter,
    PlaylistsFilter, PodcastsFilter, ProfilesFilter, SearchQuery, SongsFilter, VideosFilter,
};
use pretty_assertions::assert_eq;
use serde_json::{Value, json};
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

#[tokio::test]
async fn test_search_basic_top_result_no_type() {
    // Case where topmost result doesn't contain a type.
    parse_test!(
        "./test_json/search_basic_top_result_no_type_20240720.json",
        "./test_json/search_basic_top_result_no_type_20240720_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_basic_radio() {
    // Case where topmost result is a special 'radio' playlist. Doesn't contain a
    // type and only has a single subtitle. Seems to show up when searching for
    // genres like classical and metal.
    parse_test!(
        "./test_json/search_basic_radio_20240830.json",
        "./test_json/search_basic_radio_20240830_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_basic_top_result_card() {
    // Case where there is only a 'card' top result, with no children.
    parse_test!(
        "./test_json/search_basic_top_result_card_20240721.json",
        "./test_json/search_basic_top_result_card_20240721_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_basic_search_no_results_suggestions() {
    // Case where there are no results, but there are 'Did You Mean' suggestions.
    parse_test_value!(
        "./test_json/search_basic_no_results_suggestions_20240104.json",
        SearchResults::default(),
        SearchQuery::new(""),
        BrowserToken
    );
}

#[tokio::test]
async fn test_search_basic_no_results() {
    // Case where there are no results, and there are not 'Did You Mean'
    // suggestions.
    parse_test!(
        "./test_json/search_basic_no_results_20240721.json",
        "./test_json/search_basic_no_results_20240721_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}

#[tokio::test]
async fn test_search_artists_empty() {
    let source_path = Path::new("./test_json/search_artists_no_results_20231226.json");
    let source = tokio::fs::read_to_string(source_path)
        .await
        .expect("Expect file read to pass during tests");
    // Blank query has no bearing on function
    let query = SearchQuery::new("").with_filter(ArtistsFilter);
    let output = process_json::<_, BrowserToken>(source, query).unwrap();
    assert_eq!(output, Vec::new());
}
#[tokio::test]
// Test results appear for the correct categories.
async fn test_basic_search_has_simple_top_result() {
    let source_path = Path::new("./test_json/search_basic_top_result_20231228.json");
    let source = tokio::fs::read_to_string(source_path)
        .await
        .expect("Expect file read to pass during tests");
    // Blank query has no bearing on function
    let query = SearchQuery::new("");
    let output = process_json::<_, BrowserToken>(source, query).unwrap();
    assert!(!output.top_results.is_empty());
}
#[tokio::test]
// Test results appear for the correct categories.
async fn test_basic_search_has_card_top_result() {
    let source_path = Path::new("./test_json/search_highlighted_top_result_20240107.json");
    let source = tokio::fs::read_to_string(source_path)
        .await
        .expect("Expect file read to pass during tests");
    // Blank query has no bearing on function
    let query = SearchQuery::new("");
    let output = process_json::<_, BrowserToken>(source, query).unwrap();
    assert!(!output.top_results.is_empty());
}
#[tokio::test]
// Test results appear for the correct categories.
async fn test_basic_search_no_top_results_has_results() {
    let source_path = Path::new("./test_json/search_basic_no_top_result_20231228.json");
    let source = tokio::fs::read_to_string(source_path)
        .await
        .expect("Expect file read to pass during tests");
    // Blank query has no bearing on function
    let query = SearchQuery::new("");
    let output = process_json::<_, BrowserToken>(source, query).unwrap();
    assert!(!output.songs.is_empty());
    assert!(!output.featured_playlists.is_empty());
    assert!(!output.videos.is_empty());
    assert!(!output.community_playlists.is_empty());
    assert!(!output.episodes.is_empty());
    assert!(!output.artists.is_empty());
    assert!(!output.podcasts.is_empty());
    assert!(!output.profiles.is_empty());
    assert!(output.top_results.is_empty());
}

#[tokio::test]
async fn test_basic_search_highlighted_top_result() {
    parse_test!(
        "./test_json/search_highlighted_top_result_20240107.json",
        "./test_json/search_highlighted_top_result_20240107_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_basic_search_with_vodcasts_type_not_specified() {
    parse_test!(
        "./test_json/search_basic_with_vodcasts_type_not_specified_20240612.json",
        "./test_json/search_basic_with_vodcasts_type_not_specified_20240612_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_basic_search_with_vodcasts_type_specified() {
    parse_test!(
        "./test_json/search_basic_with_vodcasts_type_specified_20240612.json",
        "./test_json/search_basic_with_vodcasts_type_specified_20240612_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_basic_search_with_about_message() {
    parse_test!(
        "./test_json/search_basic_with_about_message_20240809.json",
        "./test_json/search_basic_with_about_message_20240809_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_basic_search_with_podcast_community_playlists() {
    parse_test!(
        "./test_json/search_basic_with_podcast_community_playlists_20250605.json",
        "./test_json/search_basic_with_podcast_community_playlists_20250605_output.txt",
        SearchQuery::new(""),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_artists() {
    parse_with_matching_continuation_test!(
        "./test_json/search_artists_20231226.json",
        "./test_json/search_artists_continuation_20231226.json",
        "./test_json/search_artists_20231226_output.txt",
        SearchQuery::new("").with_filter(ArtistsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_artists_with_about_message() {
    parse_test!(
        "./test_json/search_artists_with_about_message_20240824.json",
        "./test_json/search_artists_with_about_message_20240824_output.txt",
        SearchQuery::new("").with_filter(ArtistsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_albums() {
    parse_with_matching_continuation_test!(
        "./test_json/search_albums_20231226.json",
        "./test_json/search_albums_continuation_20231226.json",
        "./test_json/search_albums_20231226_output.txt",
        SearchQuery::new("").with_filter(AlbumsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_songs() {
    parse_with_matching_continuation_test!(
        "./test_json/search_songs_20231226.json",
        "./test_json/search_songs_continuation_20231226.json",
        "./test_json/search_songs_20231226_output.txt",
        SearchQuery::new("").with_filter(SongsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_videos() {
    parse_test!(
        "./test_json/search_videos_20231226.json",
        "./test_json/search_videos_20231226_output.txt",
        SearchQuery::new("").with_filter(VideosFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_videos_2024() {
    // Vodcasts were added for this version
    parse_with_matching_continuation_test!(
        "./test_json/search_videos_20240612.json",
        "./test_json/search_videos_continuation_20240612.json",
        "./test_json/search_videos_20240612_output.txt",
        SearchQuery::new("").with_filter(VideosFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_playlists() {
    parse_with_matching_continuation_test!(
        "./test_json/search_playlists_20231228.json",
        "./test_json/search_playlists_continuation_20231228.json",
        "./test_json/search_playlists_20231228_output.txt",
        SearchQuery::new("").with_filter(PlaylistsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_featured_playlists() {
    parse_with_matching_continuation_test!(
        "./test_json/search_featured_playlists_20231226.json",
        "./test_json/search_featured_playlists_continuation_20231226.json",
        "./test_json/search_featured_playlists_20231226_output.txt",
        SearchQuery::new("").with_filter(FeaturedPlaylistsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_community_playlists() {
    parse_with_matching_continuation_test!(
        "./test_json/search_community_playlists_20231226.json",
        "./test_json/search_community_playlists_continuation_20231226.json",
        "./test_json/search_community_playlists_20231226_output.txt",
        SearchQuery::new("").with_filter(CommunityPlaylistsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_episodes() {
    parse_with_matching_continuation_test!(
        "./test_json/search_episodes_20231226.json",
        "./test_json/search_episodes_continuation_20231226.json",
        "./test_json/search_episodes_20231226_output.txt",
        SearchQuery::new("").with_filter(EpisodesFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_podcasts() {
    parse_with_matching_continuation_test!(
        "./test_json/search_podcasts_20231226.json",
        "./test_json/search_podcasts_continuation_20231226.json",
        "./test_json/search_podcasts_20231226_output.txt",
        SearchQuery::new("").with_filter(PodcastsFilter),
        BrowserToken
    );
}
#[tokio::test]
async fn test_search_profiles() {
    parse_with_matching_continuation_test!(
        "./test_json/search_profiles_20231226.json",
        "./test_json/search_profiles_continuation_20231226.json",
        "./test_json/search_profiles_20231226_output.txt",
        SearchQuery::new("").with_filter(ProfilesFilter),
        BrowserToken
    );
}

#[tokio::test]
async fn test_basic_search_artist_browse_id_falls_back_to_title_run() {
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": "Artists" }] },
                                        "contents": [{
                                            "musicResponsiveListItemRenderer": {
                                                "flexColumns": [
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [{
                                                                    "text": "Hoàng Dũng",
                                                                    "navigationEndpoint": {
                                                                        "browseEndpoint": {
                                                                            "browseId": "UC1ZSSNeXsPb5XKNv-WnBcdg"
                                                                        }
                                                                    }
                                                                }]
                                                            }
                                                        }
                                                    },
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [
                                                                    { "text": "Artist" },
                                                                    { "text": " • " },
                                                                    { "text": "4.63M monthly audience" }
                                                                ]
                                                            }
                                                        }
                                                    }
                                                ],
                                                "thumbnail": {
                                                    "musicThumbnailRenderer": {
                                                        "thumbnail": { "thumbnails": [] }
                                                    }
                                                }
                                            }
                                        }]
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.artists.len(), 1);
    assert_eq!(
        output.artists[0].browse_id,
        ArtistChannelID::from_raw("UC1ZSSNeXsPb5XKNv-WnBcdg")
    );
}

#[tokio::test]
async fn test_basic_search_album_browse_id_falls_back_to_title_run() {
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": "Albums" }] },
                                        "contents": [{
                                            "musicResponsiveListItemRenderer": {
                                                "flexColumns": [
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [{
                                                                    "text": "XOAY TRÒN",
                                                                    "navigationEndpoint": {
                                                                        "browseEndpoint": {
                                                                            "browseId": "MPREb_6SZWneqfbpW"
                                                                        }
                                                                    }
                                                                }]
                                                            }
                                                        }
                                                    },
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [
                                                                    { "text": "Album" },
                                                                    { "text": " • " },
                                                                    {
                                                                        "text": "Hoàng Dũng",
                                                                        "navigationEndpoint": {
                                                                            "browseEndpoint": {
                                                                                "browseId": "UC1ZSSNeXsPb5XKNv-WnBcdg"
                                                                            }
                                                                        }
                                                                    },
                                                                    { "text": " • " },
                                                                    { "text": "2025" }
                                                                ]
                                                            }
                                                        }
                                                    }
                                                ],
                                                "thumbnail": {
                                                    "musicThumbnailRenderer": {
                                                        "thumbnail": { "thumbnails": [] }
                                                    }
                                                }
                                            }
                                        }]
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.albums.len(), 1);
    assert_eq!(
        output.albums[0].album_id,
        AlbumID::from_raw("MPREb_6SZWneqfbpW")
    );
}

#[tokio::test]
async fn test_basic_search_featured_playlist_browse_id_falls_back_to_title_run() {
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": "Featured playlists" }] },
                                        "contents": [{
                                            "musicResponsiveListItemRenderer": {
                                                "flexColumns": [
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [{
                                                                    "text": "Yên Concert Setlist",
                                                                    "navigationEndpoint": {
                                                                        "browseEndpoint": {
                                                                            "browseId": "VLPLtestplaylist123"
                                                                        }
                                                                    }
                                                                }]
                                                            }
                                                        }
                                                    },
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [
                                                                    { "text": "Hoàng Dũng" },
                                                                    { "text": " • " },
                                                                    { "text": "12 songs" }
                                                                ]
                                                            }
                                                        }
                                                    }
                                                ],
                                                "thumbnail": {
                                                    "musicThumbnailRenderer": {
                                                        "thumbnail": { "thumbnails": [] }
                                                    }
                                                }
                                            }
                                        }]
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.featured_playlists.len(), 1);
    assert_eq!(
        output.featured_playlists[0].playlist_id,
        PlaylistID::from_raw("VLPLtestplaylist123")
    );
}

#[tokio::test]
async fn test_basic_search_song_metadata_uses_segment_types_not_fixed_positions() {
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": "Songs" }] },
                                        "contents": [{
                                            "musicResponsiveListItemRenderer": {
                                                "flexColumns": [
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": { "runs": [{ "text": "Thói Quen" }] }
                                                        }
                                                    },
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [
                                                                    {
                                                                        "text": "Hoàng Dũng",
                                                                        "navigationEndpoint": {
                                                                            "browseEndpoint": {
                                                                                "browseId": "UC1ZSSNeXsPb5XKNv-WnBcdg"
                                                                            }
                                                                        }
                                                                    },
                                                                    { "text": " • " },
                                                                    {
                                                                        "text": "25",
                                                                        "navigationEndpoint": {
                                                                            "browseEndpoint": {
                                                                                "browseId": "MPREb_YHjDMBCbrSj"
                                                                            }
                                                                        }
                                                                    },
                                                                    { "text": " • " },
                                                                    { "text": "4:31" }
                                                                ]
                                                            }
                                                        }
                                                    },
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": { "runs": [{ "text": "348K plays" }] }
                                                        }
                                                    }
                                                ],
                                                "playlistItemData": { "videoId": "2r8chZA-Tvo" },
                                                "thumbnail": {
                                                    "musicThumbnailRenderer": {
                                                        "thumbnail": { "thumbnails": [] }
                                                    }
                                                }
                                            }
                                        }]
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].artist, "Hoàng Dũng");
    assert_eq!(output.songs[0].duration, "4:31");
    assert_eq!(
        output.songs[0]
            .album
            .as_ref()
            .map(|album| album.name.as_str()),
        Some("25")
    );
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.id.clone()),
        Some(AlbumID::from_raw("MPREb_YHjDMBCbrSj"))
    );
}

#[tokio::test]
async fn test_basic_search_top_result_card_browse_id_falls_back_to_title_run() {
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicCardShelfRenderer": {
                                        "title": {
                                            "runs": [{
                                                "text": "Hoàng Dũng",
                                                "navigationEndpoint": {
                                                    "browseEndpoint": {
                                                        "browseId": "UC1ZSSNeXsPb5XKNv-WnBcdg"
                                                    }
                                                }
                                            }]
                                        },
                                        "subtitle": {
                                            "runs": [
                                                { "text": "Artist" },
                                                { "text": " • " },
                                                { "text": "4.63M monthly audience" }
                                            ]
                                        },
                                        "thumbnail": {
                                            "musicThumbnailRenderer": {
                                                "thumbnail": { "thumbnails": [] }
                                            }
                                        }
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.top_results.len(), 1);
    assert_eq!(
        output.top_results[0].browse_id.as_deref(),
        Some("UC1ZSSNeXsPb5XKNv-WnBcdg")
    );
}

#[tokio::test]
async fn test_basic_search_top_result_card_song_duration_uses_segment_parsing() {
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicCardShelfRenderer": {
                                        "title": {
                                            "runs": [{
                                                "text": "Hoàng Dũng",
                                                "navigationEndpoint": {
                                                    "browseEndpoint": {
                                                        "browseId": "UC1ZSSNeXsPb5XKNv-WnBcdg"
                                                    }
                                                }
                                            }]
                                        },
                                        "subtitle": {
                                            "runs": [
                                                { "text": "Artist" },
                                                { "text": " • " },
                                                { "text": "4.63M monthly audience" }
                                            ]
                                        },
                                        "thumbnail": {
                                            "musicThumbnailRenderer": {
                                                "thumbnail": { "thumbnails": [] }
                                            }
                                        },
                                        "contents": [{
                                            "musicResponsiveListItemRenderer": {
                                                "flexColumns": [
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [{ "text": "Giữ Anh Cho Ngày Hôm Qua" }]
                                                            }
                                                        }
                                                    },
                                                    {
                                                        "musicResponsiveListItemFlexColumnRenderer": {
                                                            "text": {
                                                                "runs": [
                                                                    {
                                                                        "text": "Hoàng Dũng",
                                                                        "navigationEndpoint": {
                                                                            "browseEndpoint": {
                                                                                "browseId": "UC1ZSSNeXsPb5XKNv-WnBcdg"
                                                                            }
                                                                        }
                                                                    },
                                                                    { "text": ", " },
                                                                    {
                                                                        "text": "Rhymastic",
                                                                        "navigationEndpoint": {
                                                                            "browseEndpoint": {
                                                                                "browseId": "UCT1Gfuv8U23VlGl8xmDRUCg"
                                                                            }
                                                                        }
                                                                    },
                                                                    { "text": " & " },
                                                                    {
                                                                        "text": "Lelarec",
                                                                        "navigationEndpoint": {
                                                                            "browseEndpoint": {
                                                                                "browseId": "UC9cH5hT4lBGxQRKaWxyv_og"
                                                                            }
                                                                        }
                                                                    },
                                                                    { "text": " • " },
                                                                    { "text": "4:51" }
                                                                ]
                                                            }
                                                        }
                                                    }
                                                ],
                                                "playlistItemData": { "videoId": "mRXLNtzm9y0" },
                                                "thumbnail": {
                                                    "musicThumbnailRenderer": {
                                                        "thumbnail": { "thumbnails": [] }
                                                    }
                                                }
                                            }
                                        }]
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.top_results.len(), 2);
    assert_eq!(
        output.top_results[1].artist.as_deref(),
        Some("Hoàng Dũng, Rhymastic & Lelarec")
    );
    assert_eq!(output.top_results[1].duration.as_deref(), Some("4:51"));
}

#[tokio::test]
async fn test_basic_search_song_linked_title_column_keeps_suffix_when_reordered() {
    // Title column is not the surface title slot; its unique primary video
    // endpoint identifies it and the unlinked suffix must survive.
    let row = song_row(
        vec![
            flex_column(vec![
                browse_run("Artist One", "UCartist1"),
                text_run(" • "),
                browse_run("Album One", "MPalbum1"),
                text_run(" • "),
                text_run("4:05"),
            ]),
            flex_column(vec![
                video_run("Main Title", "vid-1"),
                text_run(" (Live)"),
            ]),
        ],
        "vid-1",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].title, "Main Title (Live)");
    assert_eq!(output.songs[0].artist, "Artist One");
    assert_eq!(output.songs[0].duration, "4:05");
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.name.as_str()),
        Some("Album One")
    );
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.id.get_raw()),
        Some("MPalbum1")
    );
}

#[tokio::test]
async fn test_basic_search_song_artist_display_keeps_run_punctuation() {
    let row = song_row(
        vec![
            flex_column_text("Punctuated Song"),
            flex_column(vec![
                browse_run("Artist One", "UCpunct1"),
                text_run(", "),
                browse_run("Artist Two", "UCpunct2"),
                text_run(" & "),
                browse_run("Artist Three", "UCpunct3"),
                text_run(" • "),
                browse_run("Album Punct", "MPpunct"),
                text_run(" • "),
                text_run("4:44"),
            ]),
        ],
        "vid-punct",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(
        output.songs[0].artist,
        "Artist One, Artist Two & Artist Three"
    );
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.id.get_raw()),
        Some("MPpunct")
    );
}

#[tokio::test]
async fn test_basic_search_song_all_columns_keep_empty_slots_and_album_beyond_col3() {
    let row = song_row(
        vec![
            flex_column_text("Song B"),
            flex_column(vec![browse_run("Artist B", "UCartist2")]),
            flex_column_text("1.2M plays"),
            flex_column(vec![]),
            flex_column(vec![browse_run("Album B", "MPalbumB")]),
            flex_column_text("3:33"),
        ],
        "vid-b",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    let song = &output.songs[0];
    assert_eq!(song.title, "Song B");
    assert_eq!(song.artist, "Artist B");
    assert_eq!(song.duration, "3:33");
    assert_eq!(
        song.album.as_ref().map(|album| album.name.as_str()),
        Some("Album B")
    );
    assert_eq!(
        song.album.as_ref().map(|album| album.id.get_raw()),
        Some("MPalbumB")
    );
}

#[tokio::test]
async fn test_basic_search_song_conflicting_album_refs_leave_album_unknown() {
    let row = song_row(
        vec![
            flex_column_text("Song C"),
            flex_column(vec![
                browse_run("Artist C", "UCartist3"),
                text_run(" • "),
                browse_run("Album One", "MPalbumC1"),
                text_run(" • "),
                browse_run("Album Two", "MPalbumC2"),
                text_run(" • "),
                text_run("2:22"),
            ]),
        ],
        "vid-c",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].album, None);
}

#[tokio::test]
async fn test_basic_search_song_unlinked_title_falls_back_to_surface_title_slot() {
    let row = song_row(
        vec![
            flex_column(vec![text_run("Part 1"), text_run(" Part 2")]),
            flex_column(vec![
                browse_run("Artist D", "UCartist4"),
                text_run(" • "),
                browse_run("Album D", "MPalbumD"),
            ]),
        ],
        "vid-d",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].title, "Part 1 Part 2");
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.id.get_raw()),
        Some("MPalbumD")
    );
}

#[tokio::test]
async fn test_basic_search_song_album_linked_display_credit_stays_artist() {
    // A contradictory destination: the display credit links to an album
    // endpoint as the first segment of the byline.
    let row = song_row(
        vec![
            flex_column_text("Song E"),
            flex_column(vec![
                browse_run("The Beatles", "MPbeatles"),
                text_run(" • "),
                text_run("6:00"),
            ]),
        ],
        "vid-e",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].artist, "The Beatles");
    assert_eq!(output.songs[0].album, None);
    assert_eq!(output.songs[0].duration, "6:00");
}

#[tokio::test]
async fn test_basic_search_song_ignores_menu_and_root_album_decoys() {
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": "Songs" }] },
                                        "contents": [{
                                            "musicResponsiveListItemRenderer": {
                                                "flexColumns": [
                                                    flex_column_text("Song F"),
                                                    flex_column(vec![
                                                        browse_run("Artist F", "UCartist6")
                                                    ])
                                                ],
                                                "playlistItemData": { "videoId": "vid-f" },
                                                "navigationEndpoint": {
                                                    "browseEndpoint": {
                                                        "browseId": "MProotdecoy"
                                                    }
                                                },
                                                "menu": {
                                                    "menuRenderer": {
                                                        "items": [{
                                                            "menuNavigationItemRenderer": {
                                                                "navigationEndpoint": {
                                                                    "browseEndpoint": {
                                                                        "browseId": "MPmenudecoy"
                                                                    }
                                                                }
                                                            }
                                                        }]
                                                    }
                                                },
                                                "thumbnail": {
                                                    "musicThumbnailRenderer": {
                                                        "thumbnail": { "thumbnails": [] }
                                                    }
                                                }
                                            }
                                        }]
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].artist, "Artist F");
    assert_eq!(output.songs[0].album, None);
}

#[tokio::test]
async fn test_basic_search_song_skips_greyed_out_row_without_identity() {
    let greyed_out = json!({
        "musicResponsiveListItemRenderer": {
            "flexColumns": [flex_column_text("Unavailable song")],
            "musicItemRendererDisplayPolicy": "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT"
        }
    });
    let valid = song_row(
        vec![
            flex_column_text("Available song"),
            flex_column(vec![browse_run("Artist G", "UCartist7")]),
        ],
        "vid-g",
    );

    let output = process_json::<_, BrowserToken>(
        basic_search_songs(vec![greyed_out, valid]),
        SearchQuery::new(""),
    )
    .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].title, "Available song");
    assert_eq!(output.songs[0].video_id, VideoID::from_raw("vid-g"));
}

#[tokio::test]
async fn test_basic_search_top_result_child_skips_greyed_out_row() {
    let greyed_out = json!({
        "musicResponsiveListItemRenderer": {
            "flexColumns": [flex_column_text("Unavailable child")],
            "musicItemRendererDisplayPolicy": "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT"
        }
    });
    let valid = song_row(
        vec![
            flex_column_text("Available child"),
            flex_column(vec![browse_run("Artist H", "UCartist8")]),
        ],
        "vid-h",
    );
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicCardShelfRenderer": {
                                        "title": {
                                            "runs": [{
                                                "text": "Primary",
                                                "navigationEndpoint": {
                                                    "browseEndpoint": {
                                                        "browseId": "UCprimary"
                                                    }
                                                }
                                            }]
                                        },
                                        "subtitle": {
                                            "runs": [
                                                { "text": "Artist" },
                                                { "text": " • " },
                                                { "text": "1M monthly audience" }
                                            ]
                                        },
                                        "contents": [greyed_out, valid],
                                        "thumbnail": {
                                            "musicThumbnailRenderer": {
                                                "thumbnail": { "thumbnails": [] }
                                            }
                                        }
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = process_json::<_, BrowserToken>(source, SearchQuery::new("")).unwrap();

    assert_eq!(output.top_results.len(), 2);
    assert_eq!(output.top_results[0].result_name, "Primary");
    assert_eq!(output.top_results[1].result_name, "Available child");
}

#[tokio::test]
async fn test_filtered_search_songs_use_scoped_metadata_and_continuation() {
    let row = song_row(
        vec![
            flex_column(vec![
                browse_run("Artist I", "UCartist9"),
                text_run(" • "),
                browse_run("Album I", "MPalbumI"),
                text_run(" • "),
                text_run("5:05"),
            ]),
            flex_column(vec![
                video_run("Filtered Title", "vid-i"),
                text_run(" (Acoustic)"),
            ]),
            flex_column_text("900K plays"),
        ],
        "vid-i",
    );
    let query = || SearchQuery::new("").with_filter(SongsFilter);

    let first = process_json::<_, BrowserToken>(
        filtered_search_songs(vec![row.clone()], Some("cont-token")),
        query(),
    )
    .unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].title, "Filtered Title (Acoustic)");
    assert_eq!(first[0].artist, "Artist I");
    assert_eq!(
        first[0].album.as_ref().map(|album| album.id.get_raw()),
        Some("MPalbumI")
    );

    let direct_query = query();
    let direct_source = filtered_search_songs(vec![row.clone()], Some("cont-token"));
    let direct_processed = crate::auth::RawResult::<_, BrowserToken>::from_raw(
        direct_source,
        &direct_query,
    )
    .process()
    .unwrap();
    let direct_section =
        super::FilteredSearchSectionContents::try_from(direct_processed).unwrap();
    let direct_results =
        super::FilteredSearchMusicShelfContents::try_from(direct_section).unwrap();
    assert_eq!(
        direct_results
            .continuation
            .as_ref()
            .map(|token| token.get_raw().to_owned()),
        Some("cont-token".to_owned())
    );

    let continuation_source_query = query();
    let continuation_query =
        crate::query::GetContinuationsQuery::new_mock_unchecked(&continuation_source_query);
    let continued = process_json::<_, BrowserToken>(
        filtered_search_songs_continuation(vec![row]),
        continuation_query,
    )
    .unwrap();
    assert_eq!(continued.len(), 1);
    assert_eq!(continued[0].title, "Filtered Title (Acoustic)");
    assert_eq!(
        continued[0].album.as_ref().map(|album| album.id.get_raw()),
        Some("MPalbumI")
    );
}

#[tokio::test]
async fn test_basic_search_song_linked_duration_like_album_is_not_duration() {
    // A linked album label like "4:44" is not duration evidence, even though
    // its text matches the duration syntax.
    let row = song_row(
        vec![
            flex_column_text("Song 4:44"),
            flex_column(vec![
                browse_run("Artist 444", "UCartist444"),
                text_run(" • "),
                browse_run("4:44", "MPalbum444"),
                text_run(" • "),
                text_run("3:10"),
            ]),
        ],
        "vid-444",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].duration, "3:10");
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.name.as_str()),
        Some("4:44")
    );
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.id.get_raw()),
        Some("MPalbum444")
    );
}

#[tokio::test]
async fn test_basic_search_song_empty_artist_column_keeps_album() {
    // An empty artist slot must not promote the following album column to
    // display credit.
    let row = song_row(
        vec![
            flex_column_text("Empty Artist Song"),
            flex_column(vec![]),
            flex_column(vec![browse_run("Album Empty", "MPalbumEmpty")]),
        ],
        "vid-empty",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].artist, "");
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.name.as_str()),
        Some("Album Empty")
    );
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.id.get_raw()),
        Some("MPalbumEmpty")
    );
}

#[tokio::test]
async fn test_basic_search_song_album_first_reordered_metadata_keeps_album() {
    // Album-first metadata with a separate artist column must keep the album.
    let row = song_row(
        vec![
            flex_column_text("Album First Song"),
            flex_column(vec![browse_run("Album First", "MPalbumFirst")]),
            flex_column(vec![browse_run("Artist First", "UCartistFirst")]),
        ],
        "vid-first",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].artist, "Artist First");
    assert_eq!(
        output.songs[0].album.as_ref().map(|album| album.name.as_str()),
        Some("Album First")
    );
}

#[tokio::test]
async fn test_basic_search_song_preserves_unlinked_guest_in_display() {
    let row = song_row(
        vec![
            flex_column_text("Guest Song"),
            flex_column(vec![
                browse_run("Leader", "UCleader"),
                text_run(", "),
                text_run("Guest"),
                text_run(" • "),
                text_run("4:00"),
            ]),
        ],
        "vid-guest",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].artist, "Leader, Guest");
    assert_eq!(output.songs[0].duration, "4:00");
}

#[tokio::test]
async fn test_basic_search_song_single_segment_multiple_albums_conflict() {
    // Distinct album endpoints inside one bullet segment must conflict, not
    // silently select the first reference.
    let row = song_row(
        vec![
            flex_column_text("Two Albums In One Segment"),
            flex_column(vec![
                browse_run("Artist Multi", "UCartistMulti"),
                text_run(" • "),
                browse_run("Album One", "MPalbumOne"),
                text_run(", "),
                browse_run("Album Two", "MPalbumTwo"),
                text_run(" • "),
                text_run("2:00"),
            ]),
        ],
        "vid-multi",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].album, None);
}

#[tokio::test]
async fn test_basic_search_song_ambiguous_linked_title_columns_use_surface_slot() {
    // More than one column claims the primary video endpoint, so no linked
    // column is safe title proof; retain the conservative surface title.
    let row = song_row(
        vec![
            flex_column_text("Surface Title"),
            flex_column(vec![video_run("Linked A", "vid-ambiguous")]),
            flex_column(vec![video_run("Linked B", "vid-ambiguous")]),
        ],
        "vid-ambiguous",
    );

    let output =
        process_json::<_, BrowserToken>(basic_search_songs(vec![row]), SearchQuery::new(""))
            .unwrap();

    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].title, "Surface Title");
}

fn text_run(text: &str) -> Value {
    json!({ "text": text })
}

fn browse_run(text: &str, browse_id: &str) -> Value {
    let endpoint = if browse_id.starts_with("MP") {
        json!({ "browseId": browse_id, "browseEndpointContextSupportedConfigs": {
            "browseEndpointContextMusicConfig": { "pageType": "MUSIC_PAGE_TYPE_ALBUM" }
        }})
    } else {
        json!({ "browseId": browse_id })
    };
    json!({ "text": text, "navigationEndpoint": { "browseEndpoint": endpoint } })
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

fn song_row(flex_columns: Vec<Value>, video_id: &str) -> Value {
    json!({
        "musicResponsiveListItemRenderer": {
            "flexColumns": flex_columns,
            "playlistItemData": { "videoId": video_id },
            "thumbnail": {
                "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [] } }
            }
        }
    })
}

fn basic_search_songs(rows: Vec<Value>) -> String {
    json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": "Songs" }] },
                                        "contents": rows
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string()
}

fn filtered_search_songs(rows: Vec<Value>, continuation: Option<&str>) -> String {
    let mut shelf = json!({
        "musicShelfRenderer": { "contents": rows }
    });
    if let Some(token) = continuation {
        shelf["musicShelfRenderer"]["continuations"] =
            json!([{ "nextContinuationData": { "continuation": token } }]);
    }
    json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": { "contents": [shelf] }
                        }
                    }
                }]
            }
        }
    })
    .to_string()
}

fn filtered_search_wrapped_shelf(rows: Vec<Value>, continuation: &str) -> String {
    let shelf = filtered_music_shelf(rows, continuation);
    filtered_search_sections(vec![json!({
        "itemSectionRenderer": { "contents": [shelf] }
    })])
}

fn filtered_music_shelf(rows: Vec<Value>, continuation: &str) -> Value {
    json!({
        "musicShelfRenderer": {
            "contents": rows,
            "continuations": [{ "nextContinuationData": { "continuation": continuation } }]
        }
    })
}

fn filtered_search_sections(sections: Vec<Value>) -> String {
    json!({
        "contents": { "tabbedSearchResultsRenderer": { "tabs": [{
            "tabRenderer": { "content": { "sectionListRenderer": { "contents": sections } } }
        }] } }
    })
    .to_string()
}

fn filtered_search_songs_continuation(rows: Vec<Value>) -> String {
    json!({
        "continuationContents": { "musicShelfContinuation": { "contents": rows } }
    })
    .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BenchTopResultsSample {
    primary_browse_id: Option<String>,
    child_rows: Vec<BenchTopResultRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BenchTopResultRow {
    title: String,
    artist: Option<String>,
    duration: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BenchRun {
    text: String,
    browse_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BenchSegment {
    text: String,
    browse_ids: Vec<String>,
}

fn load_tmp_search_json() -> (String, Value) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tmp/search.json");
    let source = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    let value = serde_json::from_str(&source)
        .unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()));
    (source, value)
}

fn top_results_card<'a>(value: &'a Value) -> &'a Value {
    value
        .pointer(
            "/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicCardShelfRenderer",
        )
        .expect("expected tmp/search.json to contain a top-results card")
}

fn is_duration_like(text: &str) -> bool {
    let parts: Vec<_> = text.trim().split(':').collect();
    (2..=3).contains(&parts.len())
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
}

fn run_text(run: &Value) -> Option<&str> {
    run.get("text").and_then(Value::as_str)
}

fn run_browse_id(run: &Value) -> Option<&str> {
    run.pointer("/navigationEndpoint/browseEndpoint/browseId")
        .and_then(Value::as_str)
}

fn extract_top_results_indexed(card: &Value) -> BenchTopResultsSample {
    let primary_browse_id = card
        .pointer("/title/runs/0/navigationEndpoint/browseEndpoint/browseId")
        .and_then(Value::as_str)
        .map(str::to_string);

    let child_rows = card
        .get("contents")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("musicResponsiveListItemRenderer"))
        .map(|row| {
            let title = row
                .pointer(
                    "/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text",
                )
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();

            let runs = row
                .pointer("/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();

            let (artist, duration) = extract_indexed_metadata(&runs);

            BenchTopResultRow {
                title,
                artist,
                duration,
            }
        })
        .collect();

    BenchTopResultsSample {
        primary_browse_id,
        child_rows,
    }
}

fn extract_indexed_metadata(runs: &[Value]) -> (Option<String>, Option<String>) {
    if runs.is_empty() {
        return (None, None);
    }

    let duration = runs
        .last()
        .and_then(run_text)
        .filter(|text| is_duration_like(text))
        .map(str::to_string);

    let artist_end = if duration.is_some()
        && runs.len() >= 2
        && runs.get(runs.len() - 2).and_then(run_text) == Some(" • ")
    {
        runs.len() - 2
    } else {
        runs.len()
    };

    let artist = runs[..artist_end]
        .iter()
        .filter_map(run_text)
        .collect::<String>()
        .trim()
        .to_string();

    let artist = (!artist.is_empty()).then_some(artist);
    (artist, duration)
}

fn extract_top_results_normalized(card: &Value) -> BenchTopResultsSample {
    let title_runs = card
        .pointer("/title/runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let primary_title_runs = normalize_runs(&title_runs);
    let primary_browse_id = primary_title_runs
        .iter()
        .find_map(|run| run.browse_id.clone());

    let child_rows = card
        .get("contents")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("musicResponsiveListItemRenderer"))
        .map(|row| {
            let title_runs = row
                .pointer("/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let metadata_runs = row
                .pointer("/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();

            let title = normalize_runs(&title_runs)
                .into_iter()
                .map(|run| run.text)
                .collect::<String>();
            let metadata_segments = split_bullet_segments(&normalize_runs(&metadata_runs));

            let duration = metadata_segments
                .last()
                .map(|segment| segment.text.trim())
                .filter(|text| is_duration_like(text))
                .map(str::to_string);

            let artist_segment_count = if duration.is_some() && !metadata_segments.is_empty() {
                metadata_segments.len().saturating_sub(1)
            } else {
                metadata_segments.len()
            };
            let artist = metadata_segments[..artist_segment_count]
                .iter()
                .map(|segment| segment.text.trim())
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(" • ");

            BenchTopResultRow {
                title,
                artist: (!artist.is_empty()).then_some(artist),
                duration,
            }
        })
        .collect();

    BenchTopResultsSample {
        primary_browse_id,
        child_rows,
    }
}

fn normalize_runs(runs: &[Value]) -> Vec<BenchRun> {
    runs.iter()
        .filter_map(|run| {
            Some(BenchRun {
                text: run_text(run)?.to_string(),
                browse_id: run_browse_id(run).map(str::to_string),
            })
        })
        .collect()
}

fn split_bullet_segments(runs: &[BenchRun]) -> Vec<BenchSegment> {
    let mut segments = Vec::new();
    let mut current = BenchSegment {
        text: String::new(),
        browse_ids: Vec::new(),
    };

    for run in runs {
        if run.text == " • " {
            if !current.text.trim().is_empty() {
                segments.push(current);
                current = BenchSegment {
                    text: String::new(),
                    browse_ids: Vec::new(),
                };
            }
            continue;
        }

        current.text.push_str(&run.text);
        if let Some(browse_id) = &run.browse_id {
            current.browse_ids.push(browse_id.clone());
        }
    }

    if !current.text.trim().is_empty() {
        segments.push(current);
    }

    segments
}

fn benchmark_iterations<T>(name: &str, iterations: usize, mut f: impl FnMut() -> T) -> f64 {
    for _ in 0..100 {
        black_box(f());
    }

    let started = Instant::now();
    for _ in 0..iterations {
        black_box(f());
    }
    let elapsed = started.elapsed();
    let nanos_per_iter = elapsed.as_nanos() as f64 / iterations as f64;

    eprintln!(
        "{name}: {:?} total over {iterations} iters ({nanos_per_iter:.1} ns/iter)",
        elapsed
    );

    nanos_per_iter
}

#[test]
#[ignore = "microbenchmark against local tmp/search.json"]
fn benchmark_tmp_search_top_results_index_vs_normalized() {
    let (source, value) = load_tmp_search_json();
    let card = top_results_card(&value);

    let indexed = extract_top_results_indexed(card);
    let normalized = extract_top_results_normalized(card);

    assert_eq!(
        indexed, normalized,
        "benchmark strategies diverged on tmp/search.json"
    );

    let indexed_ns = benchmark_iterations("indexed top-results extraction", 50_000, || {
        extract_top_results_indexed(black_box(card))
    });
    let normalized_ns = benchmark_iterations("normalized top-results extraction", 50_000, || {
        extract_top_results_normalized(black_box(card))
    });
    let end_to_end_ns =
        benchmark_iterations("current process_json end-to-end parse", 1_000, || {
            process_json::<_, BrowserToken>(black_box(source.clone()), SearchQuery::new(""))
                .unwrap()
        });

    eprintln!(
        "normalized/indexed ratio: {:.2}x | normalized/end-to-end: {:.2}%",
        normalized_ns / indexed_ns,
        (normalized_ns / end_to_end_ns) * 100.0
    );
}

const CAPTURED_SUGGESTIONS_RESULTS: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"itemSectionRenderer":{"contents":[{"didYouMeanRenderer":{"correctedQuery":{"runs":[{"text":"don't"},{"text":" break my heart"}]},"didYouMean":{"runs":[{"text":"Did you mean:"}]}}}]}},{"musicShelfRenderer":{"title":{"runs":[{"text":"Songs"}]},"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"Mx7UAAcBhuU"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Don't Break My Heart","navigationEndpoint":{"watchEndpoint":{"videoId":"Mx7UAAcBhuU","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Binz","navigationEndpoint":{"browseEndpoint":{"browseId":"UCuVwM-xqo_3H3vjQc-ZwNpA","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Don't Break My Heart","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_8vCHuAq5zAE","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"3:58"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"22M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"Mx7UAAcBhuU","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}},{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"v1WjXOglg40"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Don’t Break My Heart","navigationEndpoint":{"watchEndpoint":{"videoId":"v1WjXOglg40","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"The Weeknd","navigationEndpoint":{"browseEndpoint":{"browseId":"UClYV6hHlupm_S_ObS1W-DYw","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Dawn FM","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_zkvlkWx0ytJ","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"3:26"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"20M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"v1WjXOglg40","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}}]}}]}}}}]}}}"#;

const CAPTURED_Q2_FILTERED: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"musicShelfRenderer":{"title":{"runs":[{"text":"Songs"}]},"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"6Hv80f1-9UQ"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Cảm Ơn Người Đã Thức Cùng Tôi","navigationEndpoint":{"watchEndpoint":{"videoId":"6Hv80f1-9UQ","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Phùng Khánh Linh","navigationEndpoint":{"browseEndpoint":{"browseId":"UCOqqAYJSCqVelSWDaYJjoSg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" & "},{"text":"30 Pictures","navigationEndpoint":{"browseEndpoint":{"browseId":"UCwnygUTpYLG8cyYhkq_8dvw","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Cảm Ơn Người Đã Thức Cùng Tôi","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_kUfu0LLEgHC","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"4:54"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"23M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"6Hv80f1-9UQ","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}},{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"WwXVfzqCNOs"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"CẢM ƠN NGƯỜI ĐÃ THỨC CÙNG TÔI (Special Version)","navigationEndpoint":{"watchEndpoint":{"videoId":"WwXVfzqCNOs","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"HOÀNG THIÊN","navigationEndpoint":{"browseEndpoint":{"browseId":"UCjK8VbEUTnoE4pyjEHyP4lg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"CẢM ƠN NGƯỜI ĐÃ THỨC CÙNG TÔI [Special Version]","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_HUZltr8ynYh","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"4:20"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"127 plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"WwXVfzqCNOs","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}}]}}]}}}}]}}}"#;

const CAPTURED_Q1_BASIC_WRAPPED: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"itemSectionRenderer":{"contents":[{"didYouMeanRenderer":{"correctedQuery":{"runs":[{"text":"don't"},{"text":" break my heart"}]},"didYouMean":{"runs":[{"text":"Did you mean:"}]}}}]}},{"musicCardShelfRenderer":{"title":{"runs":[{"text":"BINZ x TOULIVER - DON'T BREAK MY HEART (OFFICIAL MV)","navigationEndpoint":{"watchEndpoint":{"videoId":"Rrr-5-4wcEs","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_OMV"}}}}}]},"subtitle":{"runs":[{"text":"Binz","navigationEndpoint":{"browseEndpoint":{"browseId":"UCuVwM-xqo_3H3vjQc-ZwNpA","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"19M views"},{"text":" • "},{"text":"4:02"}]},"onTap":{"watchEndpoint":{"videoId":"Rrr-5-4wcEs","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_OMV"}}}},"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"RJQX1Y52BF0"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Please don't break my heart - Maxii De Prophesor ft IZY Queen (Lyrics)","navigationEndpoint":{"watchEndpoint":{"videoId":"RJQX1Y52BF0","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Brice Lyrics Hub","navigationEndpoint":{"browseEndpoint":{"browseId":"UCf3tYzvYsaPq0h7Y4jbsAKg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_USER_CHANNEL"}}}}},{"text":" • "},{"text":"3.6M views"},{"text":" • "},{"text":"3:30"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"RJQX1Y52BF0","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}}}}}},{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"WXmI-qx7bHY"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Dont Break My Heart UB40 ft Mr Tee DJ OHYEAH","navigationEndpoint":{"watchEndpoint":{"videoId":"WXmI-qx7bHY","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"DJ OHYEAH","navigationEndpoint":{"browseEndpoint":{"browseId":"UCnf4BpPJccoEW_oLSuBFrow","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_USER_CHANNEL"}}}}},{"text":" • "},{"text":"310K views"},{"text":" • "},{"text":"3:56"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"WXmI-qx7bHY","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}}}}}},{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"vFf9jphDBYU"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"BINZ - DON’T BREAK MY HEART (TINLE REMIX)","navigationEndpoint":{"watchEndpoint":{"videoId":"vFf9jphDBYU","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_OMV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Binz","navigationEndpoint":{"browseEndpoint":{"browseId":"UCuVwM-xqo_3H3vjQc-ZwNpA","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"310K views"},{"text":" • "},{"text":"3:24"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"vFf9jphDBYU","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_OMV"}}}}}}}}}}]}},{"itemSectionRenderer":{"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"Mx7UAAcBhuU"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Don't Break My Heart","navigationEndpoint":{"watchEndpoint":{"videoId":"Mx7UAAcBhuU","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Binz","navigationEndpoint":{"browseEndpoint":{"browseId":"UCuVwM-xqo_3H3vjQc-ZwNpA","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Don't Break My Heart","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_8vCHuAq5zAE","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"3:58"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"22M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"Mx7UAAcBhuU","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}}]}},{"itemSectionRenderer":{"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"_yakTS-kc7w"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"珍藏视频：日本演唱会现场窦唯打鼓，王菲演唱《Don't Break My Heart》","navigationEndpoint":{"watchEndpoint":{"videoId":"_yakTS-kc7w","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Loong","navigationEndpoint":{"browseEndpoint":{"browseId":"UC51Oja5By1zHs4kdCqWWfiA","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_USER_CHANNEL"}}}}},{"text":" • "},{"text":"61K views"},{"text":" • "},{"text":"4:16"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"_yakTS-kc7w","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}}}}}}]}},{"itemSectionRenderer":{"contents":[{"musicResponsiveListItemRenderer":{"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Toni Braxton"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Artist"},{"text":" • "},{"text":"15.5M monthly audience"}]}}}],"navigationEndpoint":{"browseEndpoint":{"browseId":"UCULfM2Be2qMbNs48S81MUgA","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}}}]}},{"itemSectionRenderer":{"contents":[{"musicResponsiveListItemRenderer":{"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"黑豹"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Album"},{"text":" • "},{"text":"黑豹樂隊","navigationEndpoint":{"browseEndpoint":{"browseId":"UClhd6PctEIlBpBmMy4idZOg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"1992"}]}}}],"navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_yJ9EEOYoHeg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}}}]}},{"itemSectionRenderer":{"contents":[{"musicResponsiveListItemRenderer":{"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Bbi dont break my heart"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Hữu Hậu - TMT335 Phan","navigationEndpoint":{"browseEndpoint":{"browseId":"UC6AP1J8gCIH80NBxUYW7VDw","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_USER_CHANNEL"}}}}},{"text":" • "},{"text":"1.5K views"}]}}}],"navigationEndpoint":{"browseEndpoint":{"browseId":"VLPLMWJHjjiix0wxJTpYtVS6ypimSm-FFEKT","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_PLAYLIST"}}}}}}]}}]}}}}]}}}"#;

const CAPTURED_Q2_BASIC_WRAPPED: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"musicCardShelfRenderer":{"title":{"runs":[{"text":"Cảm Ơn Người Đã Thức Cùng Tôi","navigationEndpoint":{"watchEndpoint":{"videoId":"J3IRYx3PzzM","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_OMV"}}}}}]},"subtitle":{"runs":[{"text":"30 Pictures","navigationEndpoint":{"browseEndpoint":{"browseId":"UCwnygUTpYLG8cyYhkq_8dvw","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" & "},{"text":"Phùng Khánh Linh","navigationEndpoint":{"browseEndpoint":{"browseId":"UCOqqAYJSCqVelSWDaYJjoSg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"8.6M views"},{"text":" • "},{"text":"4:54"}]},"onTap":{"watchEndpoint":{"videoId":"J3IRYx3PzzM","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_OMV"}}}},"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"uU1DmXxWuLA"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"CẢM ƠN NGƯỜI ĐÃ THỨC CÙNG TÔI (from SAO Concert) - Phùng Khánh Linh & Nguyễn Hùng","navigationEndpoint":{"watchEndpoint":{"videoId":"uU1DmXxWuLA","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"ISE Giải Pháp Sự Kiện Quốc Tế ","navigationEndpoint":{"browseEndpoint":{"browseId":"UCkyg65GdpRfj1oMHv__KVPQ","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_USER_CHANNEL"}}}}},{"text":" • "},{"text":"438K views"},{"text":" • "},{"text":"5:15"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"uU1DmXxWuLA","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_UGC"}}}}}}}}}}]}},{"itemSectionRenderer":{"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"6Hv80f1-9UQ"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Cảm Ơn Người Đã Thức Cùng Tôi","navigationEndpoint":{"watchEndpoint":{"videoId":"6Hv80f1-9UQ","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Phùng Khánh Linh","navigationEndpoint":{"browseEndpoint":{"browseId":"UCOqqAYJSCqVelSWDaYJjoSg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" & "},{"text":"30 Pictures","navigationEndpoint":{"browseEndpoint":{"browseId":"UCwnygUTpYLG8cyYhkq_8dvw","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Cảm Ơn Người Đã Thức Cùng Tôi","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_kUfu0LLEgHC","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"4:54"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"23M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"6Hv80f1-9UQ","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}}]}},{"itemSectionRenderer":{"contents":[{"musicResponsiveListItemRenderer":{"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Phùng Khánh Linh"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Artist"},{"text":" • "},{"text":"2.48M monthly audience"}]}}}],"navigationEndpoint":{"browseEndpoint":{"browseId":"UCOqqAYJSCqVelSWDaYJjoSg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}}}]}}]}}}}]}}}"#;

const CAPTURED_NO_RESULTS: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"itemSectionRenderer":{"contents":[{"messageRenderer":{"text":{"runs":[{"text":"No results for "},{"text":"zzzzzz","bold":true},{"text":"."}]},"icon":{"iconType":"SEARCH"},"subtext":{"messageSubtextRenderer":{"text":{"runs":[{"text":"Try different keywords"}]}}}}}]}}]}}}}]}}}"#;

const CAPTURED_SUGGESTIONS_ONLY: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"itemSectionRenderer":{"contents":[{"didYouMeanRenderer":{"correctedQuery":{"runs":[{"italics":true,"text":"asdasdasd"}]},"didYouMean":{"runs":[{"text":"Did you mean:"}]}}},{"messageRenderer":{"text":{"runs":[{"text":"No results for "}]},"subtext":{"messageSubtextRenderer":{"text":{"runs":[{"text":"Try different keywords"}]}}}}}]}}]}}}}]}}}"#;

const CAPTURED_BASIC_DIRECT_SHELF: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"musicShelfRenderer":{"title":{"runs":[{"text":"Songs"}]},"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"6Hv80f1-9UQ"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Cảm Ơn Người Đã Thức Cùng Tôi","navigationEndpoint":{"watchEndpoint":{"videoId":"6Hv80f1-9UQ","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Phùng Khánh Linh","navigationEndpoint":{"browseEndpoint":{"browseId":"UCOqqAYJSCqVelSWDaYJjoSg","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" & "},{"text":"30 Pictures","navigationEndpoint":{"browseEndpoint":{"browseId":"UCwnygUTpYLG8cyYhkq_8dvw","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Cảm Ơn Người Đã Thức Cùng Tôi","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_kUfu0LLEgHC","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"4:54"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"23M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"6Hv80f1-9UQ","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}}]}}]}}}}]}}}"#;

const CAPTURED_CARD_ARTIST_LABEL: &str = r#"{"contents":{"tabbedSearchResultsRenderer":{"tabs":[{"tabRenderer":{"content":{"sectionListRenderer":{"contents":[{"musicCardShelfRenderer":{"title":{"runs":[{"text":"The Beatles","navigationEndpoint":{"browseEndpoint":{"browseId":"UC2XdaAVUannpujzv32jcouQ","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}}]},"subtitle":{"runs":[{"text":"Artist"},{"text":" • "},{"text":"8.06M subscribers"}]},"onTap":{"browseEndpoint":{"browseId":"UC2XdaAVUannpujzv32jcouQ"}},"contents":[{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"fOjuqmZzul4"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Now And Then","navigationEndpoint":{"watchEndpoint":{"videoId":"fOjuqmZzul4","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"The Beatles","navigationEndpoint":{"browseEndpoint":{"browseId":"UC2XdaAVUannpujzv32jcouQ","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Now And Then","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_oloYR7Vz0y8","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"4:09"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"57M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"fOjuqmZzul4","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}},{"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"QDYfEBY9NM4"},"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Let It Be (Remastered 2009)","navigationEndpoint":{"watchEndpoint":{"videoId":"QDYfEBY9NM4","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"The Beatles","navigationEndpoint":{"browseEndpoint":{"browseId":"UC2XdaAVUannpujzv32jcouQ","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"Let It Be","navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_Z7UaZFpBuZe","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}},{"text":" • "},{"text":"4:04"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"220M plays"}]}}}],"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{"musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"QDYfEBY9NM4","watchEndpointMusicSupportedConfigs":{"watchEndpointMusicConfig":{"musicVideoType":"MUSIC_VIDEO_TYPE_ATV"}}}}}}}}}},{"musicResponsiveListItemRenderer":{"flexColumns":[{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Now And Then"}]}}},{"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"Single"},{"text":" • "},{"text":"The Beatles","navigationEndpoint":{"browseEndpoint":{"browseId":"UC2XdaAVUannpujzv32jcouQ","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}},{"text":" • "},{"text":"2023"}]}}}],"navigationEndpoint":{"browseEndpoint":{"browseId":"MPREb_oloYR7Vz0y8","browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{"pageType":"MUSIC_PAGE_TYPE_ALBUM"}}}}}}]}}]}}}}]}}}"#;


// --- Captured live search regressions (2026-11-16, unauthenticated) ---
// Fixtures are pruned copies of actual live renderer JSON. Tracking data,
// thumbnails, menu/button payloads and responseContext were removed.

use crate::parse::{BasicSearchResultCommunityPlaylist, SearchResultSong, TopResultType};

fn parse_basic_captured(source: &str) -> SearchResults {
    process_json::<_, BrowserToken>(source.to_string(), SearchQuery::new("")).unwrap()
}

fn parse_songs_captured(source: &str) -> Vec<SearchResultSong> {
    process_json::<_, BrowserToken>(
        source.to_string(),
        SearchQuery::new("").with_filter(SongsFilter),
    )
    .unwrap()
}

#[test]
fn captured_true_no_results_stays_empty() {
    assert_eq!(
        parse_basic_captured(CAPTURED_NO_RESULTS),
        SearchResults::default()
    );
}

#[test]
fn captured_suggestions_without_results_stays_empty() {
    assert_eq!(
        parse_basic_captured(CAPTURED_SUGGESTIONS_ONLY),
        SearchResults::default()
    );
}

#[test]
fn captured_suggestions_with_songs_does_not_discard_shelf() {
    let songs = parse_songs_captured(CAPTURED_SUGGESTIONS_RESULTS);
    assert_eq!(songs.len(), 2);

    assert_eq!(songs[0].title, "Don't Break My Heart");
    assert_eq!(songs[0].artist, "Binz");
    let album = songs[0].album.as_ref().expect("Binz album");
    assert_eq!(album.name, "Don't Break My Heart");
    assert_eq!(album.id.get_raw(), "MPREb_8vCHuAq5zAE");
    assert_eq!(songs[0].duration, "3:58");
    assert_eq!(songs[0].video_id.get_raw(), "Mx7UAAcBhuU");

    assert_eq!(songs[1].title, "Don’t Break My Heart");
    assert_eq!(songs[1].artist, "The Weeknd");
    let album = songs[1].album.as_ref().expect("Weeknd album");
    assert_eq!(album.name, "Dawn FM");
    assert_eq!(album.id.get_raw(), "MPREb_zkvlkWx0ytJ");
    assert_eq!(songs[1].duration, "3:26");
    assert_eq!(songs[1].video_id.get_raw(), "v1WjXOglg40");
}

#[test]
fn captured_q2_filtered_song_keeps_exact_credits_album_and_id() {
    let songs = parse_songs_captured(CAPTURED_Q2_FILTERED);
    assert_eq!(songs.len(), 2);

    assert_eq!(songs[0].title, "Cảm Ơn Người Đã Thức Cùng Tôi");
    assert_eq!(songs[0].artist, "Phùng Khánh Linh & 30 Pictures");
    let album = songs[0].album.as_ref().expect("q2 album");
    assert_eq!(album.name, "Cảm Ơn Người Đã Thức Cùng Tôi");
    assert_eq!(album.id.get_raw(), "MPREb_kUfu0LLEgHC");
    assert_eq!(songs[0].duration, "4:54");
    assert_eq!(songs[0].plays, "23M plays");
    assert_eq!(songs[0].video_id.get_raw(), "6Hv80f1-9UQ");

    assert_eq!(
        songs[1].title,
        "CẢM ƠN NGƯỜI ĐÃ THỨC CÙNG TÔI (Special Version)"
    );
    assert_eq!(songs[1].artist, "HOÀNG THIÊN");
    assert_eq!(songs[1].duration, "4:20");
    assert_eq!(songs[1].video_id.get_raw(), "WwXVfzqCNOs");
}

#[test]
fn captured_basic_direct_shelf_still_parses() {
    let output = parse_basic_captured(CAPTURED_BASIC_DIRECT_SHELF);
    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.songs[0].video_id.get_raw(), "6Hv80f1-9UQ");
    assert_eq!(output.songs[0].title, "Cảm Ơn Người Đã Thức Cùng Tôi");
    assert!(output.top_results.is_empty());
}

#[test]
fn captured_basic_item_section_rows_are_not_dropped_or_miscategorised() {
    let output = parse_basic_captured(CAPTURED_Q1_BASIC_WRAPPED);

    assert_eq!(output.top_results.len(), 4);
    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.videos.len(), 1);
    assert_eq!(output.artists.len(), 1);
    assert_eq!(output.albums.len(), 1);
    assert_eq!(output.community_playlists.len(), 1);

    let card = &output.top_results[0];
    assert_eq!(
        card.result_name,
        "BINZ x TOULIVER - DON'T BREAK MY HEART (OFFICIAL MV)"
    );
    assert_eq!(card.result_type, None);
    assert_eq!(card.artist.as_deref(), Some("Binz"));
    assert_eq!(card.byline.as_deref(), Some("Binz"));
    assert_eq!(card.duration.as_deref(), Some("4:02"));
    assert_eq!(card.plays.as_deref(), Some("19M views"));
    assert_eq!(card.video_id.as_deref(), Some("Rrr-5-4wcEs"));

    let song = &output.songs[0];
    assert_eq!(song.title, "Don't Break My Heart");
    assert_eq!(song.artist, "Binz");
    assert_eq!(song.album.as_ref().map(|a| a.id.get_raw()), Some("MPREb_8vCHuAq5zAE"));
    assert_eq!(song.duration, "3:58");
    assert_eq!(song.video_id.get_raw(), "Mx7UAAcBhuU");

    let card_video = output
        .top_results
        .iter()
        .find(|result| result.video_id.as_deref() == Some("RJQX1Y52BF0"))
        .expect("card child video retained with metadata");
    assert_eq!(
        card_video.result_name,
        "Please don't break my heart - Maxii De Prophesor ft IZY Queen (Lyrics)"
    );
    assert_eq!(card_video.artist.as_deref(), Some("Brice Lyrics Hub"));
    assert_eq!(card_video.duration.as_deref(), Some("3:30"));
    assert_eq!(card_video.plays.as_deref(), Some("3.6M views"));
    assert_eq!(card_video.result_type, Some(TopResultType::Video));

    assert_eq!(output.artists[0].artist, "Toni Braxton");
    assert_eq!(output.artists[0].browse_id.get_raw(), "UCULfM2Be2qMbNs48S81MUgA");
    assert_eq!(output.albums[0].title, "黑豹");
    assert_eq!(output.albums[0].album_id.get_raw(), "MPREb_yJ9EEOYoHeg");
    match &output.community_playlists[0] {
        BasicSearchResultCommunityPlaylist::Playlist(playlist) => {
            assert_eq!(playlist.title, "Bbi dont break my heart");
            assert_eq!(playlist.author, "Hữu Hậu - TMT335 Phan");
        }
        other => panic!("expected playlist wrapper, got {other:?}"),
    }
}

#[test]
fn captured_q2_basic_card_and_item_section_rows_are_correct() {
    let output = parse_basic_captured(CAPTURED_Q2_BASIC_WRAPPED);

    assert_eq!(output.top_results.len(), 2);
    assert_eq!(output.songs.len(), 1);
    assert_eq!(output.videos.len(), 0);
    assert_eq!(output.artists.len(), 1);

    let card = &output.top_results[0];
    assert_eq!(card.result_name, "Cảm Ơn Người Đã Thức Cùng Tôi");
    assert_eq!(card.result_type, None);
    assert_eq!(
        card.artist.as_deref(),
        Some("30 Pictures & Phùng Khánh Linh")
    );
    assert_eq!(
        card.byline.as_deref(),
        Some("30 Pictures & Phùng Khánh Linh")
    );
    assert_eq!(card.duration.as_deref(), Some("4:54"));
    assert_eq!(card.plays.as_deref(), Some("8.6M views"));
    assert_eq!(card.video_id.as_deref(), Some("J3IRYx3PzzM"));

    let song = &output.songs[0];
    assert_eq!(song.title, "Cảm Ơn Người Đã Thức Cùng Tôi");
    assert_eq!(song.artist, "Phùng Khánh Linh & 30 Pictures");
    assert_eq!(song.album.as_ref().map(|a| a.id.get_raw()), Some("MPREb_kUfu0LLEgHC"));
    assert_eq!(song.duration, "4:54");
    assert_eq!(song.video_id.get_raw(), "6Hv80f1-9UQ");

    let child = &output.top_results[1];
    assert_eq!(
        child.result_name,
        "CẢM ƠN NGƯỜI ĐÃ THỨC CÙNG TÔI (from SAO Concert) - Phùng Khánh Linh & Nguyễn Hùng"
    );
    assert_eq!(
        child.artist.as_deref(),
        Some("ISE Giải Pháp Sự Kiện Quốc Tế")
    );
    assert_eq!(child.video_id.as_deref(), Some("uU1DmXxWuLA"));
    assert_eq!(child.result_type, Some(TopResultType::Video));
    assert_eq!(output.artists[0].artist, "Phùng Khánh Linh");
}

#[test]
fn captured_card_explicit_artist_label_is_not_treated_as_credit() {
    let output = parse_basic_captured(CAPTURED_CARD_ARTIST_LABEL);
    assert_eq!(output.top_results.len(), 4);
    let card = &output.top_results[0];
    assert_eq!(card.result_name, "The Beatles");
    assert_eq!(card.result_type, Some(TopResultType::Artist));
    assert_eq!(card.subscribers.as_deref(), Some("8.06M subscribers"));
    assert_eq!(card.artist, None);
    assert_eq!(card.video_id, None);
    assert_eq!(
        output.top_results[1].artist.as_deref(),
        Some("The Beatles")
    );
}

fn captured_row_runs(source: &str, video_id: &str) -> Vec<Value> {
    let value: Value = serde_json::from_str(source).expect("captured fixture JSON");
    let sections = value
        .pointer("/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .and_then(Value::as_array)
        .expect("section list");
    for section in sections {
        if let Some(shelf) = section.get("musicShelfRenderer") {
            for row in shelf.get("contents").and_then(Value::as_array).into_iter().flatten() {
                let row = row.get("musicResponsiveListItemRenderer").expect("renderer");
                if row.pointer("/playlistItemData/videoId").and_then(Value::as_str)
                    == Some(video_id)
                {
                    return row
                        .get("flexColumns")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .flat_map(|column| {
                            column
                                .pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                        })
                        .cloned()
                        .collect();
                }
            }
        }
    }
    panic!("captured row {video_id} not found");
}

fn wrapped_basic_search(rows: Vec<Value>) -> String {
    let sections = rows
        .into_iter()
        .map(|row| json!({ "itemSectionRenderer": { "contents": [row] } }))
        .collect::<Vec<_>>();
    json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": { "contents": sections }
                        }
                    }
                }]
            }
        }
    })
    .to_string()
}

fn titled_basic_search(title: &str, rows: Vec<Value>) -> String {
    json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [{
                                    "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": title }] },
                                        "contents": rows
                                    }
                                }]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string()
}

fn captured_video_row(
    title: &str,
    channel: &str,
    channel_id: Option<&str>,
    metadata: Vec<Value>,
    video_id: &str,
    music_video_type: &str,
) -> Value {
    let channel_run = if let Some(channel_id) = channel_id {
        browse_run(channel, channel_id)
    } else {
        text_run(channel)
    };
    let mut metadata_runs = vec![channel_run, text_run(" • ")];
    metadata_runs.extend(metadata);
    json!({
        "musicResponsiveListItemRenderer": {
            "playlistItemData": { "videoId": video_id },
            "overlay": {
                "musicItemThumbnailOverlayRenderer": {
                    "content": {
                        "musicPlayButtonRenderer": {
                            "playNavigationEndpoint": {
                                "watchEndpoint": {
                                    "videoId": video_id,
                                    "watchEndpointMusicSupportedConfigs": {
                                        "watchEndpointMusicConfig": {
                                            "musicVideoType": music_video_type
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "flexColumns": [
                flex_column(vec![video_run(title, video_id)]),
                flex_column(metadata_runs)
            ]
        }
    })
}

#[test]
fn captured_q2_target_raw_runs_and_endpoint_ids_are_manual_evidence() {
    let runs = captured_row_runs(CAPTURED_Q2_FILTERED, "6Hv80f1-9UQ");
    let texts = runs
        .iter()
        .filter_map(|run| run.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>();
    assert_eq!(
        texts,
        vec![
            "Cảm Ơn Người Đã Thức Cùng Tôi",
            "Phùng Khánh Linh",
            " & ",
            "30 Pictures",
            " • ",
            "Cảm Ơn Người Đã Thức Cùng Tôi",
            " • ",
            "4:54",
            "23M plays",
        ]
    );
    let browse_ids = runs
        .iter()
        .filter_map(|run| {
            run.pointer("/navigationEndpoint/browseEndpoint/browseId")
                .and_then(Value::as_str)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        browse_ids,
        vec![
            "UCOqqAYJSCqVelSWDaYJjoSg",
            "UCwnygUTpYLG8cyYhkq_8dvw",
            "MPREb_kUfu0LLEgHC",
        ]
    );
    let watch_ids = runs
        .iter()
        .filter_map(|run| {
            run.pointer("/navigationEndpoint/watchEndpoint/videoId")
                .and_then(Value::as_str)
        })
        .collect::<Vec<_>>();
    assert_eq!(watch_ids, vec!["6Hv80f1-9UQ"]);
}

#[test]
fn captured_wrapped_ugc_channels_are_videos_not_episode_dates() {
    let maroon = captured_video_row(
        "Sugar",
        "Maroon 5",
        Some("UCmaroon5"),
        vec![text_run("1.2B views"), text_run(" • "), text_run("4:09")],
        "vid-maroon",
        "MUSIC_VIDEO_TYPE_UGC",
    );
    let john = captured_video_row(
        "Slow Dancing in a Burning Room",
        "John Mayer",
        Some("UCjohnmayer"),
        vec![text_run("4:09")],
        "vid-john",
        "MUSIC_VIDEO_TYPE_UGC",
    );
    let output = parse_basic_captured(&wrapped_basic_search(vec![maroon, john]));

    assert_eq!(output.videos.len(), 2);
    assert!(output.episodes.is_empty());
    for video in &output.videos {
        match video {
            crate::parse::SearchResultVideo::Video {
                channel_name,
                views,
                length,
                ..
            } => {
                assert!(
                    channel_name == "Maroon 5" || channel_name == "John Mayer",
                    "unexpected channel {channel_name:?}"
                );
                assert_eq!(length, "4:09");
                if channel_name == "Maroon 5" {
                    assert_eq!(views, "1.2B views");
                } else {
                    assert_eq!(views, "");
                }
            }
            other => panic!("UGC row became episode: {other:?}"),
        }
    }
}

#[test]
fn captured_unlinked_date_episode_keeps_real_date_and_channel() {
    let episode = captured_video_row(
        "A real episode",
        "Jun 23",
        None,
        vec![text_run(" • "), text_run("Podcast Name")],
        "vid-episode",
        "MUSIC_VIDEO_TYPE_PODCAST_EPISODE",
    );
    let output = parse_basic_captured(&titled_basic_search("Videos", vec![episode]));

    assert_eq!(output.videos.len(), 1);
    match &output.videos[0] {
        crate::parse::SearchResultVideo::VideoEpisode {
            date,
            channel_name,
            episode_id,
            ..
        } => {
            assert_eq!(
                date,
                &crate::parse::EpisodeDate::Recorded {
                    date: "Jun 23".to_string()
                }
            );
            assert_eq!(channel_name, "Podcast Name");
            assert_eq!(episode_id.get_raw(), "vid-episode");
        }
        other => panic!("expected episode, got {other:?}"),
    }
}

#[test]
fn direct_shelf_video_type_routes_episode_from_renderer_relative_path() {
    let episode = captured_video_row(
        "An episode with no date",
        "Podcast Name",
        None,
        vec![text_run("Podcast Name")],
        "vid-direct-episode",
        "MUSIC_VIDEO_TYPE_PODCAST_EPISODE",
    );
    let output = process_json::<_, BrowserToken>(
        titled_basic_search("Videos", vec![episode]),
        SearchQuery::new(""),
    )
    .unwrap();

    assert_eq!(output.videos.len(), 1);
    assert!(matches!(
        output.videos[0],
        crate::parse::SearchResultVideo::VideoEpisode { .. }
    ));
}

#[test]
fn wrapped_filtered_shelf_keeps_rows_and_continuation_token() {
    let row = song_row(
        vec![
            flex_column_text("Wrapped song"),
            flex_column(vec![browse_run("Album", "MPREwrapped-album")]),
        ],
        "wrapped-song-id",
    );
    let source = filtered_search_wrapped_shelf(vec![row], "wrapped-token");
    let result = process_json::<_, BrowserToken>(
        source.clone(),
        SearchQuery::new("").with_filter(SongsFilter),
    )
    .unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].video_id.get_raw(), "wrapped-song-id");

    let query = SearchQuery::new("").with_filter(SongsFilter);
    let processed = crate::auth::RawResult::<_, BrowserToken>::from_raw(source, &query)
        .process()
        .unwrap();
    let section = super::FilteredSearchSectionContents::try_from(processed).unwrap();
    let rows = super::FilteredSearchMusicShelfContents::try_from(section).unwrap();
    assert_eq!(
        rows.continuation
            .as_ref()
            .map(|token| token.get_raw().to_owned()),
        Some("wrapped-token".to_owned())
    );
    let rows: Vec<crate::parse::SearchResultSong> = rows.try_into().unwrap();
    assert_eq!(rows[0].video_id.get_raw(), "wrapped-song-id");
}

#[test]
fn filtered_wrapper_finds_shelf_after_message_and_keeps_its_token() {
    let row = filtered_song_row("later shelf song", "later-shelf-id");
    let shelf = filtered_music_shelf(vec![row], "later-shelf-token");
    let source = filtered_search_sections(vec![json!({
        "itemSectionRenderer": {
            "contents": [{ "messageRenderer": { "text": "info" } }, shelf]
        }
    })]);

    let songs = process_json::<_, BrowserToken>(
        source.clone(),
        SearchQuery::new("").with_filter(SongsFilter),
    )
    .unwrap();
    assert_eq!(songs.len(), 1);
    assert_eq!(songs[0].video_id.get_raw(), "later-shelf-id");

    let query = SearchQuery::new("").with_filter(SongsFilter);
    let processed = crate::auth::RawResult::<_, BrowserToken>::from_raw(source, &query)
        .process()
        .unwrap();
    let selected = super::FilteredSearchMusicShelfContents::try_from(
        super::FilteredSearchSectionContents::try_from(processed).unwrap(),
    )
    .unwrap();
    assert_eq!(
        selected.continuation.as_ref().map(|token| token.get_raw()),
        Some("later-shelf-token")
    );
}

#[test]
fn filtered_wrapper_aggregates_rows_from_later_children_and_containers() {
    let first = filtered_song_row("first wrapped song", "first-wrapped-id");
    let second = filtered_song_row("second wrapped song", "second-wrapped-id");
    let source = filtered_search_sections(vec![
        json!({ "itemSectionRenderer": { "contents": [
            { "messageRenderer": { "text": "before row" } }, first
        ] } }),
        json!({ "itemSectionRenderer": { "contents": [
            { "didYouMeanRenderer": {} }, second
        ] } }),
    ]);

    let songs = process_json::<_, BrowserToken>(
        source,
        SearchQuery::new("").with_filter(SongsFilter),
    )
    .unwrap();
    assert_eq!(
        songs.iter().map(|song| song.video_id.get_raw()).collect::<Vec<_>>(),
        vec!["first-wrapped-id", "second-wrapped-id"]
    );
}

#[test]
fn filtered_search_rejects_multiple_shelf_owners_instead_of_picking_a_token() {
    for second_token in ["same-token", "different-token"] {
        let first = filtered_music_shelf(
            vec![filtered_song_row("first shelf song", "first-shelf-id")],
            "same-token",
        );
        let second = filtered_music_shelf(
            vec![filtered_song_row("second shelf song", "second-shelf-id")],
            second_token,
        );
        let source = filtered_search_sections(vec![first, second]);

        let error = process_json::<_, BrowserToken>(
            source,
            SearchQuery::new("").with_filter(SongsFilter),
        )
        .expect_err("multiple shelf owners must not choose an arbitrary continuation");
        assert!(
            format!("{error:?}").contains("Ambiguous filtered search result containers"),
            "unexpected error: {error:?}"
        );
    }
}

#[test]
fn filtered_rows_do_not_take_continuation_from_an_unrelated_shelf() {
    let wrapped_row = filtered_song_row("wrapped result", "wrapped-result-id");
    let unrelated_shelf = filtered_music_shelf(
        vec![filtered_song_row("other shelf result", "other-shelf-id")],
        "unrelated-token",
    );
    let source = filtered_search_sections(vec![
        json!({ "itemSectionRenderer": { "contents": [
            { "messageRenderer": {} }, wrapped_row
        ] } }),
        unrelated_shelf,
    ]);

    let error = process_json::<_, BrowserToken>(
        source,
        SearchQuery::new("").with_filter(SongsFilter),
    )
    .expect_err("mixed result owners must not borrow the shelf continuation");
    assert!(
        format!("{error:?}").contains("Ambiguous filtered search result containers"),
        "unexpected error: {error:?}"
    );
}

fn filtered_song_row(title: &str, video_id: &str) -> Value {
    song_row(
        vec![
            flex_column_text(title),
            flex_column(vec![browse_run(
                "Album",
                &format!("MPRE-{video_id}"),
            )]),
        ],
        video_id,
    )
}

#[test]
fn captured_wrapped_podcast_episode_routes_to_episodes() {
    let episode = captured_video_row(
        "A wrapped episode",
        "Jun 23",
        None,
        vec![text_run(" • "), text_run("Podcast Name")],
        "vid-wrapped-episode",
        "MUSIC_VIDEO_TYPE_PODCAST_EPISODE",
    );
    let output = parse_basic_captured(&wrapped_basic_search(vec![episode]));

    assert!(output.videos.is_empty());
    assert_eq!(output.episodes.len(), 1);
    assert_eq!(output.episodes[0].title, "A wrapped episode");
    assert_eq!(output.episodes[0].episode_id.get_raw(), "vid-wrapped-episode");
    assert_eq!(
        output.episodes[0].date,
        crate::parse::EpisodeDate::Recorded {
            date: "Jun 23".to_string()
        }
    );
    assert_eq!(output.episodes[0].channel_name, "Podcast Name");
}

#[test]
fn captured_mixed_shelf_and_wrapped_rows_append() {
    let binz = song_row(
        vec![
            flex_column_text("Don't Break My Heart"),
            flex_column(vec![
                browse_run("Binz", "UCbinz"),
                text_run(" • "),
                browse_run("Don't Break My Heart", "MPREb_binz"),
                text_run(" • "),
                text_run("3:58"),
            ]),
        ],
        "Mx7UAAcBhuU",
    );
    let weeknd = song_row(
        vec![
            flex_column_text("Don’t Break My Heart"),
            flex_column(vec![
                browse_run("The Weeknd", "UCweeknd"),
                text_run(" • "),
                browse_run("Dawn FM", "MPREb_dawn"),
                text_run(" • "),
                text_run("3:26"),
            ]),
        ],
        "v1WjXOglg40",
    );
    let source = json!({
        "contents": {
            "tabbedSearchResultsRenderer": {
                "tabs": [{
                    "tabRenderer": {
                        "content": {
                            "sectionListRenderer": {
                                "contents": [
                                    { "musicShelfRenderer": {
                                        "title": { "runs": [{ "text": "Songs" }] },
                                        "contents": [binz]
                                    }},
                                    { "itemSectionRenderer": { "contents": [weeknd] }}
                                ]
                            }
                        }
                    }
                }]
            }
        }
    })
    .to_string();

    let output = parse_basic_captured(&source);
    assert_eq!(output.songs.len(), 2);
    assert_eq!(output.songs[0].video_id.get_raw(), "Mx7UAAcBhuU");
    assert_eq!(output.songs[1].video_id.get_raw(), "v1WjXOglg40");
}

#[test]
fn captured_filtered_wrapped_rows_use_same_container_semantics() {
    let row = song_row(
        vec![
            flex_column_text("Cảm Ơn Người Đã Thức Cùng Tôi"),
            flex_column(vec![
                browse_run("Phùng Khánh Linh", "UCOqqAYJSCqVelSWDaYJjoSg"),
                text_run(" & "),
                browse_run("30 Pictures", "UCwnygUTpYLG8cyYhkq_8dvw"),
                text_run(" • "),
                browse_run("Cảm Ơn Người Đã Thức Cùng Tôi", "MPREb_kUfu0LLEgHC"),
                text_run(" • "),
                text_run("4:54"),
            ]),
        ],
        "6Hv80f1-9UQ",
    );
    let source = wrapped_basic_search(vec![row]);
    let songs = parse_songs_captured(&source);
    assert_eq!(songs.len(), 1);
    assert_eq!(songs[0].video_id.get_raw(), "6Hv80f1-9UQ");
    assert_eq!(songs[0].artist, "Phùng Khánh Linh & 30 Pictures");
    assert_eq!(songs[0].album.as_ref().map(|a| a.id.get_raw()), Some("MPREb_kUfu0LLEgHC"));
}
