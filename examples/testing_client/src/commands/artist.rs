use crate::args::ArtistCommands;
use tidlers::{TidalClient, client::models::artist::ArtistAlbumsFilter};

pub async fn execute(
    tidal: &mut TidalClient,
    artist_id: String,
    command: ArtistCommands,
) -> eyre::Result<()> {
    match command {
        ArtistCommands::Info => {
            let info = tidal.get_artist(artist_id).await?;
            println!("{:#?}", info);
        }

        ArtistCommands::TopTracks => {
            let tracks = tidal.get_artist_tracks(artist_id, Some(1), None).await?;
            println!("{:#?}", tracks);
        }

        ArtistCommands::Bio => {
            let bio = tidal.get_artist_bio(artist_id).await?;
            println!("{:#?}", bio);
        }

        ArtistCommands::Links => {
            let links = tidal.get_artist_links(artist_id).await?;
            println!("{:#?}", links);
        }

        ArtistCommands::Albums => {
            let albums = tidal.get_artist_albums(artist_id, None, None).await?;
            println!("{:#?}", albums);
        }

        ArtistCommands::Mix => {
            let mix = tidal.get_artist_mix(artist_id).await?;
            println!("{:#?}", mix);
        }

        ArtistCommands::Similar => {
            let similar = tidal.get_similar_artists(artist_id, None).await?;
            println!("{:#?}", similar);
        }

        ArtistCommands::Videos => {
            let videos = tidal.get_artist_videos(artist_id, None, None).await?;
            println!("{:#?}", videos);
        }

        ArtistCommands::Radio => {
            let tracks = tidal.get_artist_radio(artist_id, None, None).await?;
            println!("{:#?}", tracks);
        }

        ArtistCommands::FilteredAlbums { filter } => {
            let filter = match filter.to_uppercase().as_str() {
                "ALBUMS" => ArtistAlbumsFilter::Albums,
                "EPSANDSINGLES" => ArtistAlbumsFilter::EpsAndSingles,
                "COMPILATIONS" => ArtistAlbumsFilter::Compilations,
                _ => {
                    return Err(eyre_orig::eyre!(
                        "Invalid filter: {}. Must be one of ALBUMS, EPSANDSINGLES, COMPILATIONS",
                        filter
                    ));
                }
            };

            let albums = tidal
                .get_artist_albums_filtered(artist_id, filter, None, None)
                .await?;
            println!("{:#?}", albums);
        }

        ArtistCommands::Profile => {
            let profile = tidal.get_artist_profile(artist_id).await?;
            println!("{:#?}", profile);
        }

        ArtistCommands::EditableProfile => {
            let profile = tidal.get_editable_artist_profile(artist_id).await?;
            println!("{:#?}", profile);
        }

        ArtistCommands::UpdateProfile { name, handle } => {
            tidal
                .update_artist_profile(artist_id.clone(), name, handle)
                .await?;
            println!("Updated artist profile '{artist_id}'");
        }

        ArtistCommands::UpdateBiography { text } => {
            tidal
                .update_artist_biography(artist_id.clone(), text)
                .await?;
            println!("Updated artist biography '{artist_id}'");
        }

        ArtistCommands::ClearArt { relationship } => {
            tidal
                .clear_artist_art(artist_id.clone(), &relationship)
                .await?;
            println!("Cleared artist {relationship} for '{artist_id}'");
        }
    }

    Ok(())
}
