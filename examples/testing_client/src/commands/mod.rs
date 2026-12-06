mod activity;
mod album;
mod artist;
mod folder;
mod mix;
mod page;
mod playlist;
mod save_for_later;
mod search;
mod shares;
mod track;
mod video;

use crate::{args::Commands, save::remove_session_data};
use tidlers::{TidalClient, client::models::track::config::UserUploadsIncludeOptions};

/// Executes the selected CLI command with the provided Tidal client.
pub async fn execute_command(mut tidal: TidalClient, command: Commands) -> eyre::Result<()> {
    match command {
        Commands::UserInfo => {
            println!("{:#?}", tidal.user_info);
        }

        Commands::User { user_id } => {
            let user_v1 = tidal.get_user_v1(user_id.clone()).await?;
            println!("v1: {:#?}", user_v1);

            let user_v2 = tidal.get_user_v2(user_id).await?;
            println!("v2: {:#?}", user_v2);
        }

        Commands::MyProfile => {
            println!("{:#?}", tidal.get_my_profile().await?);
        }

        Commands::UserPublicPlaylists {
            user_id,
            limit,
            offset,
        } => {
            let playlists = tidal
                .get_user_public_playlists(user_id, Some(limit), Some(offset))
                .await?;
            println!("{:#?}", playlists);
        }

        Commands::Purchases { limit, offset } => {
            println!(
                "{:#?}",
                tidal.get_purchases(Some(limit), Some(offset)).await?
            );
        }

        Commands::Shares { command } => {
            shares::execute(&mut tidal, command).await?;
        }

        Commands::Playlists => {
            let playlists = tidal.list_playlists().await?;
            println!("{:#?}", playlists);
        }

        Commands::Collection { command } => {
            execute_collection_command(&mut tidal, command).await?;
        }

        Commands::Activity { year, month } => {
            activity::execute(&mut tidal, year, month).await?;
        }

        Commands::Artist { artist_id, command } => {
            artist::execute(&mut tidal, artist_id, command).await?;
        }

        Commands::Subscription => {
            let subscription = tidal.subscription().await?;
            println!("{:#?}", subscription);
        }

        Commands::Mix { command } => {
            mix::execute(&tidal, command).await?;
        }

        Commands::Uploads => {
            let uploads = tidal
                .get_user_uploads(UserUploadsIncludeOptions::default(), None)
                .await?;
            println!("{:#?}", uploads);
        }

        Commands::Track { track_id, command } => {
            track::execute(&mut tidal, track_id, command).await?;
        }

        Commands::Video {
            track_id: video_id,
            command,
        } => {
            video::execute(&mut tidal, video_id, command).await?;
        }

        Commands::Album { command, album_id } => {
            album::execute(&mut tidal, album_id, command).await?;
        }

        Commands::Logout => {
            if tidal.logout().await.is_ok() {
                remove_session_data();
                println!("Successfully logged out");
            } else {
                println!("Failed to logout");
            }
        }

        Commands::Home => {
            let home_feed = tidal.get_home_feed(20).await;
            println!("{:#?}", home_feed);
        }

        Commands::ActivityFeed { mark_seen } => {
            let activity_feed = tidal.get_activity_feed().await;
            println!("{:#?}", activity_feed);
            if mark_seen {
                tidal.mark_activity_feed_seen().await?;
                println!("Marked activity feed as seen");
            }
        }

        Commands::Search { command, query } => {
            search::execute(&mut tidal, query, command).await?;
        }

        Commands::Page { command } => {
            page::execute(&mut tidal, command).await?;
        }
    }

    Ok(())
}

async fn execute_collection_command(
    tidal: &mut TidalClient,
    command: crate::args::CollectionCommands,
) -> eyre::Result<()> {
    use crate::args;

    match command {
        args::CollectionCommands::Artists => {
            let mut cursor = None;
            loop {
                let page = tidal.get_collection_artists(50, cursor).await?;
                println!("{:#?}", page.items);
                cursor = page.cursor;
                if cursor.is_none() {
                    break;
                }
            }
        }

        args::CollectionCommands::Tracks { limit, offset } => {
            let favorites = tidal
                .get_collection_track_favorites(Some(limit), Some(offset))
                .await?;
            println!("{:#?}", favorites);
        }

        args::CollectionCommands::Albums { limit, offset } => {
            let favorites = tidal
                .get_collection_album_favorites(Some(limit), Some(offset))
                .await?;
            println!("{:#?}", favorites);
        }

        args::CollectionCommands::Playlist { command } => {
            playlist::execute(tidal, command).await?;
        }

        args::CollectionCommands::Favorite {
            resource_type,
            id,
            remove,
        } => {
            match remove {
                true => {
                    tidal
                        .remove_from_favorites(resource_type.to_resource_type(), id)
                        .await?;
                    println!("Removed from favorites");
                }
                false => {
                    // continue to add to favorites
                    tidal
                        .add_to_favorites(resource_type.to_resource_type(), id)
                        .await?;
                    println!("Added to favorites");
                }
            }

            return Ok(());
        }

        args::CollectionCommands::FavoritePlaylistIds => {
            println!("{:#?}", tidal.get_favorite_playlist_ids(None, None).await?);
        }

        args::CollectionCommands::FavoriteVideoIds => {
            println!("{:#?}", tidal.get_favorite_video_ids(None, None).await?);
        }

        args::CollectionCommands::FavoriteArtists { limit, offset } => {
            println!(
                "{:#?}",
                tidal
                    .get_favorite_artists(Some(limit), Some(offset))
                    .await?
            );
        }

        args::CollectionCommands::FavoriteMixes { limit, offset } => {
            println!(
                "{:#?}",
                tidal.get_favorite_mixes(Some(limit), Some(offset)).await?
            );
        }

        args::CollectionCommands::Folder { command } => {
            folder::execute(tidal, command).await?;
        }

        args::CollectionCommands::SaveForLater { command } => {
            save_for_later::execute(tidal, command).await?;
        }
    }

    Ok(())
}
