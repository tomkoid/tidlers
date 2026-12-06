use tidlers::TidalClient;

use crate::args::PageCommands;

/// Runs the page-related CLI subcommand.
pub async fn execute(tidal: &mut TidalClient, command: PageCommands) -> eyre::Result<()> {
    match command {
        PageCommands::Custom { slug } => {
            let page = tidal.get_page(slug.clone()).await?;
            println!("page '{slug}':\n{:?}", page);
        }
        PageCommands::Explore => {
            let page = tidal.get_page("explore").await?;
            println!("page 'explore':\n{:?}", page);
        }
        PageCommands::IndieRock => {
            let page = tidal.get_page("genre_indierock").await?;
            println!("page 'genre_indierock':\n{:?}", page);
        }
        PageCommands::ForYou => {
            println!("{:#?}", tidal.get_for_you_page().await?);
        }
        PageCommands::MyMixes => {
            println!("{:#?}", tidal.get_my_mixes_page().await?);
        }
        PageCommands::Artist { artist_id } => {
            println!("{:#?}", tidal.get_artist_page(artist_id).await?);
        }
        PageCommands::Mix { mix_id } => {
            let page = tidal.get_mix_page(mix_id).await?;
            println!("{:#?}", page);
        }
        PageCommands::MixInfo { mix_id } => {
            let info = tidal.get_mix_info(mix_id).await?;
            println!("{:#?}", info);
        }
    }

    Ok(())
}
