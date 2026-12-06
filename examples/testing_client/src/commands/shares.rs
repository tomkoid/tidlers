use crate::args::ShareCommands;
use tidlers::TidalClient;

pub async fn execute(tidal: &mut TidalClient, command: ShareCommands) -> eyre::Result<()> {
    match command {
        ShareCommands::CreateInvite { playlist_id } => {
            let invite = tidal.create_playlist_invite(playlist_id).await?;
            println!("{:#?}", invite);
        }
        ShareCommands::Delete { share_id } => {
            tidal.delete_share(share_id.clone()).await?;
            println!("Deleted share '{share_id}'");
        }
        ShareCommands::Members { playlist_id } => {
            let members = tidal.get_playlist_members(playlist_id).await?;
            println!("{:#?}", members);
        }
    }

    Ok(())
}
